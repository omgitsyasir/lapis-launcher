//! The control client: NDJSON JSON-RPC 2.0 over any pair of async byte streams. One client
//! per daemon carries both requests and `v1.event` notifications.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot, Mutex};

/// The longest line read from the daemon, in bytes without the newline.
pub const MAX_LINE: usize = 1 << 20;
/// Events waiting for the consumer before new ones are dropped.
pub const EVENT_QUEUE: usize = 1024;
/// The default time one call may take.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(10);

pub use super::rpc_error::RpcError;
pub use super::rpc_line::{discard_line, read_line, Line};

type Reply = oneshot::Sender<Result<Value, RpcError>>;

#[derive(Default)]
struct Table {
    pending: HashMap<u64, Reply>,
    closed: Option<RpcError>,
}

struct Shared {
    writer: Mutex<Box<dyn AsyncWrite + Send + Unpin>>,
    table: StdMutex<Table>,
    next_id: AtomicU64,
    dropped: AtomicBool,
}

impl Shared {
    fn table(&self) -> std::sync::MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Fails every pending call at once and refuses new ones.
    fn close(&self, error: RpcError) {
        let pending: Vec<Reply> = {
            let mut table = self.table();
            table.closed.get_or_insert(error.clone());
            table.pending.drain().map(|(_, reply)| reply).collect()
        };
        for reply in pending {
            let _ = reply.send(Err(error.clone()));
        }
    }
}

/// A connection to the daemon's control address.
#[derive(Clone)]
pub struct RpcClient {
    shared: Arc<Shared>,
    _reader: Arc<StopReader>,
}

/// Ends the reader task, and so closes the connection, when the last client is dropped.
struct StopReader(tokio::task::AbortHandle);

impl Drop for StopReader {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl RpcClient {
    /// Starts the reader task. The receiver yields each `v1.event` payload; it ends when the
    /// connection does.
    pub fn new<R, W>(reader: R, writer: W) -> (Self, mpsc::Receiver<Value>)
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        let shared = Arc::new(Shared {
            writer: Mutex::new(Box::new(writer)),
            table: StdMutex::new(Table::default()),
            next_id: AtomicU64::new(1),
            dropped: AtomicBool::new(false),
        });
        let (events, receiver) = mpsc::channel(EVENT_QUEUE);
        let task = tokio::spawn(read_loop(Arc::clone(&shared), reader, events));
        let client = Self {
            shared,
            _reader: Arc::new(StopReader(task.abort_handle())),
        };
        (client, receiver)
    }

    /// Whether an event was dropped since the last call; the consumer then reads state again.
    pub fn take_dropped(&self) -> bool {
        self.shared.dropped.swap(false, Ordering::SeqCst)
    }

    pub fn is_closed(&self) -> bool {
        self.shared.table().closed.is_some()
    }

    pub async fn call(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, RpcError> {
        let id = self.shared.next_id.fetch_add(1, Ordering::SeqCst);
        let (reply, answer) = oneshot::channel();
        {
            let mut table = self.shared.table();
            if let Some(error) = &table.closed {
                return Err(error.clone());
            }
            table.pending.insert(id, reply);
        }
        let mut text =
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        text.push('\n');
        let exchange = async {
            let mut writer = self.shared.writer.lock().await;
            let sent = writer.write_all(text.as_bytes()).await;
            let sent = match sent {
                Ok(()) => writer.flush().await,
                Err(e) => Err(e),
            };
            drop(writer);
            if let Err(e) = sent {
                self.shared.close(RpcError::unavailable(e.to_string()));
            }
            answer.await
        };
        match tokio::time::timeout(timeout, exchange).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(RpcError::unavailable("the control connection closed")),
            Err(_) => {
                self.shared.table().pending.remove(&id);
                Err(RpcError::timeout(method))
            }
        }
    }
}

fn route(shared: &Shared, events: &mpsc::Sender<Value>, message: Value) {
    let id = message.get("id").and_then(Value::as_u64);
    match (id, message.get("method").and_then(Value::as_str)) {
        (Some(id), None) => {
            let reply = shared.table().pending.remove(&id);
            let Some(reply) = reply else { return };
            let result = match message.get("error") {
                Some(error) => Err(RpcError::daemon(
                    error.get("code").and_then(Value::as_i64).unwrap_or(0),
                    error
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown error"),
                )),
                None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
            };
            let _ = reply.send(result);
        }
        (_, Some("v1.event")) => {
            let params = message.get("params").cloned().unwrap_or(Value::Null);
            if events.try_send(params).is_err() {
                shared.dropped.store(true, Ordering::SeqCst);
            }
        }
        _ => {}
    }
}

async fn read_loop<R: AsyncRead + Unpin>(
    shared: Arc<Shared>,
    reader: R,
    events: mpsc::Sender<Value>,
) {
    let mut reader = BufReader::new(reader);
    loop {
        match read_line(&mut reader, MAX_LINE).await {
            Ok(Line::Complete(bytes)) => {
                if bytes.iter().all(u8::is_ascii_whitespace) {
                    continue;
                }
                match serde_json::from_slice::<Value>(&bytes) {
                    Ok(message) => route(&shared, &events, message),
                    Err(e) => {
                        let message = format!("the daemon sent invalid JSON: {e}");
                        shared.close(RpcError {
                            code: "p2p.rpc-error",
                            message,
                            rpc_code: None,
                        });
                        return;
                    }
                }
            }
            Ok(Line::TooLong) => {
                shared.close(RpcError {
                    code: "p2p.rpc-error",
                    message: "reply too large".to_owned(),
                    rpc_code: None,
                });
                return;
            }
            Ok(Line::Eof) => {
                shared.close(RpcError::unavailable("the control connection closed"));
                return;
            }
            Err(e) => {
                shared.close(RpcError::unavailable(e.to_string()));
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "rpc_tests.rs"]
mod tests;
