//! What the supervisor needs from its surroundings, as traits so tests can supply fakes: a
//! clock, a way to start the daemon, and the launcher side effects around it.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tokio::sync::mpsc;

use super::checks::Target;
use super::process::StartedInfo;
use super::rpc::RpcError;

pub type Fut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait Clock: Send + Sync {
    /// Monotonic time since some fixed start.
    fn now(&self) -> Duration;
    fn sleep(&self, duration: Duration) -> Fut<'static, ()>;
}

/// A control connection.
pub trait Link: Send + Sync {
    fn call<'a>(
        &'a self,
        method: &'a str,
        params: Value,
        timeout: Duration,
    ) -> Fut<'a, Result<Value, RpcError>>;

    /// Whether events were dropped since the last time; the caller then reads state again.
    fn take_dropped(&self) -> bool {
        false
    }
}

/// A started daemon process.
pub trait Process: Send {
    /// Resolves when the process ends, with its exit code.
    fn exited(&mut self) -> Fut<'_, Option<i32>>;
    /// Kills the process and everything it started.
    fn kill(&mut self) -> Fut<'_, ()>;
    fn last_stderr(&self) -> Option<String>;
    fn pid(&self) -> Option<u32>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    /// A check failed: shown as incompatible, never retried.
    Incompatible(String),
    /// Exit code 7: another daemon holds the profile.
    AlreadyRunning,
    /// Exit code 6 or 8: shown as failed, never retried by itself.
    Failed(String),
    /// Anything else: retried with the backoff.
    Other(String),
}

pub struct Started {
    pub info: StartedInfo,
    pub process: Box<dyn Process>,
}

pub trait Spawner: Send + Sync {
    /// Manifest, file hash and `capabilities --json`, before anything runs.
    fn prepare<'a>(&'a self, target: &'a Target) -> Fut<'a, Result<(), StartError>>;
    /// Spawns the daemon and waits for `daemon.started`.
    fn start<'a>(&'a self, target: &'a Target) -> Fut<'a, Result<Started, StartError>>;
    /// The control address of a daemon already holding the profile (`status --json`).
    fn orphan_address<'a>(&'a self, target: &'a Target) -> Fut<'a, Result<String, String>>;
}

pub struct Connected {
    pub link: Arc<dyn Link>,
    pub events: mpsc::Receiver<Value>,
}

pub trait Hooks: Send + Sync {
    /// Pauses every active job whose driver key is `p2p`.
    fn pause_jobs(&self) -> Fut<'_, ()>;
    fn connect<'a>(&'a self, address: &'a str) -> Fut<'a, Result<Connected, String>>;
    /// `v1.config.set` calls to make on every start: path and value.
    fn baseline(&self) -> Vec<(String, Value)>;
    fn write_daemon_file<'a>(
        &'a self,
        info: &'a StartedInfo,
        pid: Option<u32>,
    ) -> Fut<'a, Result<(), String>>;
    fn delete_daemon_file(&self) -> Fut<'_, ()>;
    fn set_available(&self, available: bool) -> Fut<'_, ()>;
    /// The daemon is running; the receiver carries its events until it goes.
    fn ready(&self, link: Arc<dyn Link>, events: mpsc::Receiver<Value>);
    fn gone(&self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Unavailable,
    Starting,
    Running,
    Incompatible,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub state: State,
    pub detail: Option<String>,
    pub device_id: Option<String>,
    pub device_name: Option<String>,
    pub version: Option<String>,
}

impl Status {
    pub fn new(state: State, detail: Option<String>) -> Self {
        Self {
            state,
            detail,
            device_id: None,
            device_name: None,
            version: None,
        }
    }
}

pub const START_TIMEOUT: Duration = Duration::from_secs(20);
pub const ORPHAN_WAIT: Duration = Duration::from_secs(5);
pub const STOP_WAIT: Duration = Duration::from_secs(5);
pub const HEALTH_EVERY: Duration = Duration::from_secs(30);
pub const HEALTH_TIMEOUT: Duration = Duration::from_secs(5);
pub const STABLE_AFTER: Duration = Duration::from_secs(600);
pub const RESTART_DELAYS: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(5),
    Duration::from_secs(30),
];
