//! One start attempt: checks, spawn, connect, capability check, subscribe, baseline, publish.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use super::checks::{check_capabilities, Target};
use super::supervisor_types::*;

#[derive(Clone)]
pub(super) struct Env {
    pub clock: Arc<dyn Clock>,
    pub spawner: Arc<dyn Spawner>,
    pub hooks: Arc<dyn Hooks>,
}

pub(super) struct Running {
    pub process: Box<dyn Process>,
    pub link: Arc<dyn Link>,
    pub since: Duration,
    pub next_health: Duration,
    pub health_failures: u32,
}

pub(super) struct Ready {
    pub running: Running,
    pub status: Status,
}

pub(super) async fn attempt(env: Env, target: Target) -> Result<Ready, StartError> {
    env.spawner.prepare(&target).await?;
    let mut started = start_process(&env, &target).await?;
    match finish(&env, &mut started).await {
        Ok(done) => Ok(done),
        Err(error) => {
            started.process.kill().await;
            Err(error)
        }
    }
}

/// Starts the daemon within 20 s; an orphan holding the profile is shut down once.
async fn start_process(env: &Env, target: &Target) -> Result<Started, StartError> {
    for round in 0..2 {
        let limit = env.clock.sleep(START_TIMEOUT);
        let started = tokio::select! {
            result = env.spawner.start(target) => result,
            () = limit => Err(StartError::Other("the daemon did not start in time".to_owned())),
        };
        match started {
            Err(StartError::AlreadyRunning) if round == 0 => {
                shut_down_orphan(env, target).await?;
                env.clock.sleep(ORPHAN_WAIT).await;
            }
            other => return other,
        }
    }
    Err(StartError::AlreadyRunning)
}

async fn shut_down_orphan(env: &Env, target: &Target) -> Result<(), StartError> {
    let other = |m: String| StartError::Failed(format!("a daemon is already running: {m}"));
    let address = env.spawner.orphan_address(target).await.map_err(other)?;
    let connected = env.hooks.connect(&address).await.map_err(other)?;
    let _ = connected
        .link
        .call("v1.daemon.shutdown", json!({}), HEALTH_TIMEOUT)
        .await;
    Ok(())
}

async fn finish(env: &Env, started: &mut Started) -> Result<Ready, StartError> {
    let other = |e: super::rpc::RpcError| StartError::Other(e.message);
    let timeout = super::rpc::CALL_TIMEOUT;
    let Connected { link, events } = env
        .hooks
        .connect(&started.info.control_address)
        .await
        .map_err(StartError::Other)?;
    let report = link
        .call("v1.capabilities", json!({}), timeout)
        .await
        .map_err(other)?;
    check_capabilities(&report).map_err(|e| StartError::Incompatible(e.0))?;
    let types = json!({"types": ["daemon.*", "peer.*", "pair.*", "transfer.*", "nat.*"]});
    link.call("v1.events.subscribe", types, timeout)
        .await
        .map_err(other)?;
    let status = link
        .call("v1.status", json!({}), timeout)
        .await
        .map_err(other)?;
    for (path, value) in env.hooks.baseline() {
        let params = json!({"path": path, "value": value});
        link.call("v1.config.set", params, timeout)
            .await
            .map_err(other)?;
    }
    let pid = started.process.pid();
    env.hooks
        .write_daemon_file(&started.info, pid)
        .await
        .map_err(StartError::Other)?;
    env.hooks.set_available(true).await;
    env.hooks.ready(Arc::clone(&link), events);
    let now = env.clock.now();
    let name = status
        .get("deviceName")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let process = std::mem::replace(&mut started.process, Box::new(Gone));
    Ok(Ready {
        running: Running {
            process,
            link,
            since: now,
            next_health: now + HEALTH_EVERY,
            health_failures: 0,
        },
        status: Status {
            state: State::Running,
            detail: None,
            device_id: Some(started.info.device_id.clone()),
            device_name: name,
            version: Some(started.info.version.clone()),
        },
    })
}

/// Stands in for a process that has been handed over.
struct Gone;

impl Process for Gone {
    fn exited(&mut self) -> Fut<'_, Option<i32>> {
        Box::pin(async { None })
    }
    fn kill(&mut self) -> Fut<'_, ()> {
        Box::pin(async {})
    }
    fn last_stderr(&self) -> Option<String> {
        None
    }
    fn pid(&self) -> Option<u32> {
        None
    }
}

pub(super) enum Mode {
    Idle,
    /// Waiting to start again.
    Backoff(Duration),
    /// Incompatible or failed: waits for a new target or Retry.
    Stuck,
    Running(Box<Running>),
}
