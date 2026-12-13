//! Starting the daemon so that it can never outlive the launcher: a Windows job object that
//! kills its tree when closed, or a Linux process group with a parent-death signal.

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

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn command(bin: &Path, home: &Path, args: &[String]) -> Command {
    let mut command = Command::new(bin);
    command
        .args(args)
        .current_dir(home)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(target_os = "linux")]
    super::process_linux::set_parent_death_signal(&mut command);
    command
}

/// A job whose handle closing kills everything in it.
#[cfg(windows)]
struct Job(#[allow(dead_code)] win32job::Job);

#[cfg(windows)]
fn contain(child: &Child) -> io::Result<Job> {
    let other = |e: win32job::JobError| io::Error::other(e.to_string());
    let job = win32job::Job::create().map_err(other)?;
    let mut limits = job.query_extended_limit_info().map_err(other)?;
    limits.limit_kill_on_job_close();
    job.set_extended_limit_info(&limits).map_err(other)?;
    let handle = child
        .raw_handle()
        .ok_or_else(|| io::Error::other("the process has no handle"))?;
    job.assign_process(handle as isize).map_err(other)?;
    Ok(Job(job))
}

/// A running daemon. Dropping it kills the whole process tree.
pub struct Guarded {
    child: Child,
    #[cfg(windows)]
    _job: Job,
    started: Option<oneshot::Receiver<StartedInfo>>,
    stderr_last: Arc<StdMutex<Option<String>>>,
}

fn spawn(mut command: Command) -> io::Result<(Child, Guard)> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let child = command.spawn()?;
    #[cfg(windows)]
    let guard = {
        let mut child = child;
        match contain(&child) {
            Ok(job) => (child, job),
            Err(e) => {
                let _ = child.start_kill();
                return Err(e);
            }
        }
    };
    #[cfg(not(windows))]
    let guard = (child, ());
    Ok(guard)
}

#[cfg(windows)]
type Guard = Job;
#[cfg(not(windows))]
type Guard = ();

/// Starts `bin args` in `home` with the daemon's guards and begins draining its output.
pub fn spawn_daemon(bin: &Path, home: &Path, args: &[String]) -> io::Result<Guarded> {
    let (mut child, _guard) = spawn(command(bin, home, args))?;
    let (tx, rx) = oneshot::channel();
    let stderr_last = Arc::new(StdMutex::new(None));
    if let Some(stdout) = child.stdout.take() {
        tokio::spawn(drain_stdout(stdout, tx));
    }
    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(drain_stderr(stderr, Arc::clone(&stderr_last)));
    }
    Ok(Guarded {
        child,
        #[cfg(windows)]
        _job: _guard,
        started: Some(rx),
        stderr_last,
    })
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
        tokio::select! {
            info = started => match info {
                Ok(info) => Ok(info),
                // The output ended: the process is ending, so report how.
                Err(_) => Err(Exited::Code(self.child.wait().await.ok().and_then(|s| s.code()))),
            },
            status = self.child.wait() => Err(Exited::Code(status.ok().and_then(|s| s.code()))),
        }
    }

    /// Resolves with the exit code when the process ends.
    pub async fn exited(&mut self) -> Option<i32> {
        self.child.wait().await.ok().and_then(|s| s.code())
    }

    /// Kills the process (and on Windows its tree, through the job) and reaps it.
    pub async fn kill(&mut self) {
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
    let (mut child, _guard) = spawn(command(bin, home, args))?;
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
