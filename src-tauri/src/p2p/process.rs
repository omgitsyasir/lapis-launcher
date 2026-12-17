//! Starting the daemon so that it can never outlive the launcher: a Windows job object that
//! kills its tree when closed (see `process_windows`), or a Unix process group that is killed
//! with the guard (see `process_unix`), plus a Linux parent-death signal.

use std::io;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::oneshot;

use super::rpc::{discard_line, read_line, Line, MAX_LINE};

/// What the first `daemon.started` event says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedInfo {
    pub control_address: String,
    pub device_id: String,
    pub version: String,
}

/// Why a daemon did not reach `daemon.started`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exited {
    Code(Option<i32>),
}

#[cfg(unix)]
use super::process_unix::{contain, Group as Guard};
#[cfg(windows)]
use super::process_windows::{contain, Job as Guard};

fn command(bin: &Path, home: &Path, args: &[String]) -> Command {
    let mut command = Command::new(bin);
    command
        .args(args)
        .current_dir(home)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    super::process_windows::prepare(&mut command);
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(target_os = "linux")]
    super::process_linux::set_parent_death_signal(&mut command);
    command
}

/// A running daemon. Dropping it kills the whole process tree.
pub struct Guarded {
    child: Child,
    _guard: Guard,
    started: Option<oneshot::Receiver<StartedInfo>>,
    stderr_last: Arc<StdMutex<Option<String>>>,
}

fn start(mut command: Command) -> io::Result<Child> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    command.spawn()
}

fn spawn(command: Command) -> io::Result<(Child, Guard)> {
    let mut child = start(command)?;
    let guard = contain(&mut child)?;
    Ok((child, guard))
}

/// Starts `bin args` in `home` with the daemon's guards and begins draining its output.
pub fn spawn_daemon(bin: &Path, home: &Path, args: &[String]) -> io::Result<Guarded> {
    let (child, guard) = spawn(command(bin, home, args))?;
    Ok(adopt(child, guard))
}

/// `spawn_daemon`, running `gap` right after the process is created: the child gets a head
/// start before it is contained.
#[cfg(test)]
fn spawn_daemon_after(
    bin: &Path,
    home: &Path,
    args: &[String],
    gap: impl FnOnce(),
) -> io::Result<Guarded> {
    let mut child = start(command(bin, home, args))?;
    gap();
    let guard = contain(&mut child)?;
    Ok(adopt(child, guard))
}

fn adopt(mut child: Child, guard: Guard) -> Guarded {
    let (tx, rx) = oneshot::channel();
    let stderr_last = Arc::new(StdMutex::new(None));
    if let Some(stdout) = child.stdout.take() {
        tokio::spawn(drain_stdout(stdout, tx));
    }
    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(drain_stderr(stderr, Arc::clone(&stderr_last)));
    }
    Guarded {
        child,
        _guard: guard,
        started: Some(rx),
        stderr_last,
    }
}

fn started_info(event: &Value) -> Option<StartedInfo> {
    if event.get("type").and_then(Value::as_str) != Some("daemon.started") {
        return None;
    }
    let data = event.get("data")?;
    let text = |key: &str| data.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(StartedInfo {
        control_address: text("controlAddress")?,
        device_id: text("deviceId")?,
        version: text("version").unwrap_or_default(),
    })
}

/// Reads NDJSON forever so the pipe never fills; lines over the cap are skipped.
async fn drain_stdout(stdout: tokio::process::ChildStdout, started: oneshot::Sender<StartedInfo>) {
    let mut reader = BufReader::new(stdout);
    let mut started = Some(started);
    loop {
        match read_line(&mut reader, MAX_LINE).await {
            Ok(Line::Complete(bytes)) => {
                let Ok(event) = serde_json::from_slice::<Value>(&bytes) else {
                    continue;
                };
                match (started.take(), started_info(&event)) {
                    (Some(tx), Some(info)) => {
                        let _ = tx.send(info);
                    }
                    (tx, _) => started = tx,
                }
            }
            Ok(Line::TooLong) => {
                if discard_line(&mut reader).await.is_err() {
                    return;
                }
            }
            Ok(Line::Eof) | Err(_) => return,
        }
    }
}

async fn drain_stderr(stderr: tokio::process::ChildStderr, last: Arc<StdMutex<Option<String>>>) {
    let mut lines = BufReader::new(stderr).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if line.trim().is_empty() {
            continue;
        }
        eprintln!("[lapis-p2p] {line}");
        if let Ok(mut slot) = last.lock() {
            *slot = Some(line);
        }
    }
}

impl Guarded {
    pub fn pid(&self) -> Option<u32> {
        self.child.id()
    }

    /// The last line the daemon wrote to stderr.
    pub fn last_stderr(&self) -> Option<String> {
        self.stderr_last.lock().ok().and_then(|slot| slot.clone())
    }

    /// Waits for `daemon.started`, or for the process to end first.
    pub async fn wait_started(&mut self) -> Result<StartedInfo, Exited> {
        let Some(started) = self.started.take() else {
            return Err(Exited::Code(None));
        };
        let status = tokio::select! {
            info = started => match info {
                Ok(info) => return Ok(info),
                // The output ended: the process is ending, so report how.
                Err(_) => self.child.wait().await,
            },
            status = self.child.wait() => status,
        };
        self._guard.reaped();
        Err(Exited::Code(status.ok().and_then(|s| s.code())))
    }

    /// Resolves with the exit code when the process ends.
    pub async fn exited(&mut self) -> Option<i32> {
        let status = self.child.wait().await;
        self._guard.reaped();
        status.ok().and_then(|s| s.code())
    }

    /// Kills the process and its whole tree (the job on Windows, the group on Unix), then
    /// reaps it.
    pub async fn kill(&mut self) {
        #[cfg(unix)]
        self._guard.kill();
        let _ = self.child.start_kill();
        let _ = self.child.wait().await;
    }
}

/// Runs a short CLI command with the same flags and returns its exit code and stdout. A
/// command that takes longer than `limit` is killed.
pub async fn run_cli(
    bin: &Path,
    home: &Path,
    args: &[String],
    limit: Duration,
) -> io::Result<(Option<i32>, String)> {
    let (mut child, mut guard) = spawn(command(bin, home, args))?;
    let mut stdout = child.stdout.take();
    // Stderr is drained so a chatty command can never block on a full pipe.
    if let Some(mut err) = child.stderr.take() {
        tokio::spawn(async move {
            let _ = tokio::io::copy(&mut err, &mut tokio::io::sink()).await;
        });
    }
    let run = async {
        let mut text = Vec::new();
        if let Some(out) = stdout.as_mut() {
            out.take(MAX_LINE as u64 * 4).read_to_end(&mut text).await?;
        }
        let status = child.wait().await?;
        guard.reaped();
        Ok::<_, io::Error>((status.code(), String::from_utf8_lossy(&text).into_owned()))
    };
    match tokio::time::timeout(limit, run).await {
        Ok(result) => result,
        Err(_) => {
            let _ = child.start_kill();
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the command timed out",
            ))
        }
    }
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
