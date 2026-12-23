//! Staying connected to the engine for as long as the run lasts.

use std::io;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, ReadHalf, WriteHalf, split};
use tokio::time::{Instant, MissedTickBehavior, interval, sleep, timeout};

use super::lines::Lines;
use super::wire::{self, Incoming};
use super::{Config, Event};

/// The shipped HUD's own times (`lapis-hud-ipc`).
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// For the answer to `hello`.
    pub hello: Duration,
    /// How long the first connection may take in all.
    pub give_up: Duration,
    /// How long a lost connection is tried again: the engine closes it when the run is over.
    pub reconnect: Duration,
    /// Between two `sessionInfo`.
    pub ask_every: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            hello: Duration::from_secs(5),
            give_up: Duration::from_secs(30),
            reconnect: Duration::from_millis(1500),
            ask_every: Duration::from_secs(10),
        }
    }
}

/// Why there is no point in another try.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    RunOver,
    Rejected,
    Unreachable,
    UnsupportedProtocol,
}

/// Why an attempt got no further than the handshake.
enum Failure {
    /// Closed or refused: the token or its run is no good.
    Rejected,
    /// Worth another try.
    Transient,
    Final(Stopped),
}

struct Session<S> {
    lines: Lines<BufReader<ReadHalf<S>>>,
    writer: WriteHalf<S>,
}

/// Tells `tell` what the engine says until the run is over.
pub async fn run(config: Config, timing: Timing, tell: impl Fn(Event)) -> Stopped {
    let mut connected = false;
    let mut deadline = Instant::now() + timing.give_up;
    let mut pause = Duration::from_millis(250);
    let mut refusals = 0;
    loop {
        let attempt = async {
            let stream = connect(&config.endpoint).map_err(|_| Failure::Transient)?;
            timeout(timing.hello, greet(stream, &config.token, &tell))
                .await
                .unwrap_or(Err(Failure::Transient))
        };
        match attempt.await {
            Ok(session) => {
                let since = Instant::now();
                // How it ended doesn't matter: the next try says whether the run goes on.
                listen(session, timing.ask_every, &tell).await.ok();
                // One that broke at once isn't tried at once again.
                let lasted = since.elapsed() >= timing.hello;
                pause = Duration::from_millis(if lasted { 0 } else { 100 });
                deadline = Instant::now() + timing.reconnect;
                connected = true;
                refusals = 0;
            }
            Err(Failure::Final(stopped)) => return stopped,
            Err(Failure::Rejected) => refusals += 1,
            Err(Failure::Transient) => {}
        }
        if refusals >= if connected { 2 } else { 3 } {
            return if connected {
                Stopped::RunOver
            } else {
                Stopped::Rejected
            };
        }
        if Instant::now() + pause >= deadline {
            // The engine closes a run's connections when it is over, without a word.
            return if connected {
                Stopped::RunOver
            } else {
                Stopped::Unreachable
            };
        }
        sleep(pause).await;
        let longest = Duration::from_millis(if connected { 400 } else { 10_000 });
        pause = (pause * 2).clamp(Duration::from_millis(100), longest);
    }
}

#[cfg(windows)]
fn connect(endpoint: &str) -> io::Result<tokio::net::windows::named_pipe::NamedPipeClient> {
    // By default the server may identify us but not act as us, as the protocol asks.
    tokio::net::windows::named_pipe::ClientOptions::new().open(endpoint)
}

#[cfg(unix)]
fn connect(endpoint: &str) -> io::Result<tokio::net::UnixStream> {
    let stream = std::os::unix::net::UnixStream::connect(endpoint)?;
    stream.set_nonblocking(true)?;
    tokio::net::UnixStream::from_std(stream)
}

async fn greet<S: AsyncRead + AsyncWrite>(
    stream: S,
    token: &str,
    tell: &impl Fn(Event),
) -> Result<Session<S>, Failure> {
    let (reader, mut writer) = split(stream);
    let mut lines = Lines::new(BufReader::new(reader));
    let sent = writer.write_all(&wire::hello(token)).await;
    sent.map_err(|_| Failure::Rejected)?;
    let mut suspended = None;
    loop {
        let Ok(Some(line)) = lines.next().await else {
            return Err(Failure::Rejected);
        };
        match wire::decode(&line) {
            Incoming::Result {
                id: wire::HELLO,
                result,
            } => {
                let version = result.get("protocolVersion").and_then(Value::as_u64);
                let game_id = result.get("gameId").and_then(Value::as_str);
                let (Some(version), Some(game_id)) = (version, game_id) else {
                    continue;
                };
                if version != wire::VERSION {
                    return Err(Failure::Final(Stopped::UnsupportedProtocol));
                }
                tell(Event::Connected {
                    game_id: game_id.to_owned(),
                });
                // Told ahead of the answer; a new connection starts out running.
                tell(Event::Suspended(suspended.unwrap_or(false)));
                return Ok(Session { lines, writer });
            }
            Incoming::Error {
                id: wire::HELLO,
                code,
                ..
            } => {
                return Err(match code.as_deref() {
                    Some("ipc.tooManyConnections") => Failure::Transient,
                    Some("ipc.runOver" | "engine.shuttingDown") => Failure::Final(Stopped::RunOver),
                    _ => Failure::Rejected,
                });
            }
            Incoming::Suspended(on) => suspended = Some(on),
            _ => {}
        }
    }
}

/// Until the connection ends.
async fn listen<S: AsyncRead + AsyncWrite>(
    mut session: Session<S>,
    ask_every: Duration,
    tell: &impl Fn(Event),
) -> io::Result<()> {
    let mut asked = wire::HELLO;
    let mut supported = true;
    let mut due = interval(ask_every);
    due.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            line = session.lines.next() => {
                let Some(line) = line? else { return Ok(()) };
                match wire::decode(&line) {
                    // An answer that is late says nothing that the next one won't.
                    Incoming::Result { id, result } if id == asked => {
                        if let Some(info) = wire::read_session(&result) {
                            tell(Event::Session(info));
                        }
                    }
                    // An engine before IPC 1.1: the HUD keeps its own count.
                    Incoming::Error { unknown_method: true, .. } => supported = false,
                    Incoming::Suspended(on) => tell(Event::Suspended(on)),
                    _ => {}
                }
            }
            _ = due.tick(), if supported => {
                asked += 1;
                session.writer.write_all(&wire::session_info(asked)).await?;
            }
        }
    }
}
