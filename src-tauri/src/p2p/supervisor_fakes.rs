//! Fakes for the supervisor's traits: a clock that moves when told to, scripted starts and a
//! log of everything that was done.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::{mpsc, oneshot};

use super::checks::Target;
use super::process::StartedInfo;
use super::rpc::RpcError;
use super::supervisor_types::*;

#[derive(Clone, Default)]
pub struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    pub fn push(&self, line: impl Into<String>) {
        if let Ok(mut all) = self.0.lock() {
            all.push(line.into());
        }
    }

    pub fn all(&self) -> Vec<String> {
        self.0.lock().map(|all| all.clone()).unwrap_or_default()
    }

    pub fn count(&self, line: &str) -> usize {
        self.all().iter().filter(|l| l.as_str() == line).count()
    }
}

#[derive(Default)]
struct ClockState {
    now: Duration,
    sleepers: Vec<(Duration, oneshot::Sender<()>)>,
}

#[derive(Clone, Default)]
pub struct FakeClock(Arc<Mutex<ClockState>>);

impl FakeClock {
    pub fn advance(&self, by: Duration) {
        let Ok(mut state) = self.0.lock() else { return };
        state.now += by;
        let now = state.now;
        let (due, later): (Vec<_>, Vec<_>) =
            state.sleepers.drain(..).partition(|(at, _)| *at <= now);
        state.sleepers = later;
        for (_, wake) in due {
            let _ = wake.send(());
        }
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Duration {
        self.0.lock().map(|s| s.now).unwrap_or_default()
    }

    fn sleep(&self, duration: Duration) -> Fut<'static, ()> {
        let (wake, wait) = oneshot::channel();
        if let Ok(mut state) = self.0.lock() {
            let at = state.now + duration;
            state.sleepers.push((at, wake));
        }
        Box::pin(async move {
            let _ = wait.await;
        })
    }
}

/// The test's hold on a started process.
pub struct ProcCtl {
    pub exit: Option<oneshot::Sender<Option<i32>>>,
    pub killed: Arc<AtomicBool>,
}

impl ProcCtl {
    pub fn end(&mut self, code: i32) {
        if let Some(exit) = self.exit.take() {
            let _ = exit.send(Some(code));
        }
    }
}

pub type Procs = Arc<Mutex<Vec<ProcCtl>>>;

pub struct FakeProcess {
    exit: oneshot::Receiver<Option<i32>>,
    killed: Arc<AtomicBool>,
    log: Log,
}

impl Process for FakeProcess {
    fn exited(&mut self) -> Fut<'_, Option<i32>> {
        Box::pin(async move { (&mut self.exit).await.unwrap_or(None) })
    }

    fn kill(&mut self) -> Fut<'_, ()> {
        self.killed.store(true, Ordering::SeqCst);
        self.log.push("kill");
        Box::pin(async {})
    }

    fn last_stderr(&self) -> Option<String> {
        Some("boom".to_owned())
    }

    fn pid(&self) -> Option<u32> {
        Some(4242)
    }
}

pub struct FakeSpawner {
    pub log: Log,
    pub prepare: Mutex<Option<StartError>>,
    pub starts: Mutex<VecDeque<StartError>>,
    pub procs: Procs,
}

impl FakeSpawner {
    pub fn new(log: &Log) -> Self {
        Self {
            log: log.clone(),
            prepare: Mutex::new(None),
            starts: Mutex::new(VecDeque::new()),
            procs: Procs::default(),
        }
    }
}

impl Spawner for FakeSpawner {
    fn prepare<'a>(&'a self, _: &'a Target) -> Fut<'a, Result<(), StartError>> {
        self.log.push("capabilities");
        let error = self.prepare.lock().ok().and_then(|mut p| p.take());
        Box::pin(async move { error.map_or(Ok(()), Err) })
    }

    fn start<'a>(&'a self, target: &'a Target) -> Fut<'a, Result<Started, StartError>> {
        self.log
            .push(format!("started {}", target.folder.display()));
        let scripted = self.starts.lock().ok().and_then(|mut s| s.pop_front());
        if let Some(error) = scripted {
            return Box::pin(async move { Err(error) });
        }
        let (exit, rx) = oneshot::channel();
        let killed = Arc::new(AtomicBool::new(false));
        if let Ok(mut all) = self.procs.lock() {
            all.push(ProcCtl {
                exit: Some(exit),
                killed: Arc::clone(&killed),
            });
        }
        let process = FakeProcess {
            exit: rx,
            killed,
            log: self.log.clone(),
        };
        let info = StartedInfo {
            control_address: "pipe".to_owned(),
            device_id: "DEV-1".to_owned(),
            version: "v0.1.0".to_owned(),
        };
        Box::pin(async move {
            Ok(Started {
                info,
                process: Box::new(process),
            })
        })
    }

    fn orphan_address<'a>(&'a self, _: &'a Target) -> Fut<'a, Result<String, String>> {
        self.log.push("orphan_address");
        Box::pin(async { Ok("orphan".to_owned()) })
    }
}

/// A control connection that logs calls and can be told to misbehave.
pub struct FakeLink {
    pub log: Log,
    pub procs: Procs,
    pub obey_shutdown: Arc<AtomicBool>,
    pub failing_status: Arc<AtomicU32>,
}

impl Link for FakeLink {
    fn call<'a>(
        &'a self,
        method: &'a str,
        params: Value,
        _: Duration,
    ) -> Fut<'a, Result<Value, RpcError>> {
        let detail = params.get("path").and_then(Value::as_str).unwrap_or("");
        self.log
            .push(format!("call {method} {detail}").trim_end().to_owned());
        let result = match method {
            "v1.capabilities" => {
                let names = ["transfer", "transfer.multisource", "pairing", "roles"];
                let features: Vec<Value> = names.iter().map(|n| json!({"name": n})).collect();
                Ok(json!({"version": "v0.1.0", "tier": "standard",
                    "protocols": {"controlApi": "v1"}, "features": features}))
            }
            "v1.status" if self.failing_status.load(Ordering::SeqCst) > 0 => {
                self.failing_status.fetch_sub(1, Ordering::SeqCst);
                Err(RpcError {
                    code: "p2p.timeout",
                    message: "late".to_owned(),
                    rpc_code: None,
                })
            }
            "v1.daemon.shutdown" => {
                if self.obey_shutdown.load(Ordering::SeqCst) {
                    if let Ok(mut all) = self.procs.lock() {
                        all.iter_mut().for_each(|p| p.end(0));
                    }
                }
                Ok(json!({"ok": true}))
            }
            _ => Ok(json!({"deviceName": "Test PC"})),
        };
        Box::pin(async move { result })
    }
}

pub struct FakeHooks {
    pub log: Log,
    pub link: Arc<FakeLink>,
}

impl FakeHooks {
    pub fn new(log: &Log, procs: &Procs) -> Self {
        let link = FakeLink {
            log: log.clone(),
            procs: Arc::clone(procs),
            obey_shutdown: Arc::new(AtomicBool::new(true)),
            failing_status: Arc::new(AtomicU32::new(0)),
        };
        Self {
            log: log.clone(),
            link: Arc::new(link),
        }
    }
}

impl Hooks for FakeHooks {
    fn pause_jobs(&self) -> Fut<'_, ()> {
        self.log.push("pause jobs");
        Box::pin(async {})
    }

    fn connect<'a>(&'a self, address: &'a str) -> Fut<'a, Result<Connected, String>> {
        self.log.push(format!("connect {address}"));
        let (_keep, events) = mpsc::channel(1);
        let link: Arc<dyn Link> = self.link.clone();
        Box::pin(async move { Ok(Connected { link, events }) })
    }

    fn baseline(&self) -> Vec<(String, Value)> {
        vec![("transfer.directory".to_owned(), json!("inbox"))]
    }

    fn write_daemon_file<'a>(
        &'a self,
        _: &'a StartedInfo,
        _: Option<u32>,
    ) -> Fut<'a, Result<(), String>> {
        self.log.push("daemon.json written");
        Box::pin(async { Ok(()) })
    }

    fn delete_daemon_file(&self) -> Fut<'_, ()> {
        self.log.push("daemon.json deleted");
        Box::pin(async {})
    }

    fn set_available(&self, available: bool) -> Fut<'_, ()> {
        self.log.push(format!("available {available}"));
        Box::pin(async {})
    }

    fn ready(&self, _: Arc<dyn Link>, _: mpsc::Receiver<Value>) {
        self.log.push("ready");
    }

    fn gone(&self) {
        self.log.push("gone");
    }
}
