//! The real clock, daemon starter and launcher side effects behind the supervisor's traits.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex, Weak};
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::mpsc;

use super::baseline::{config_calls, device_name, settings_path};
use super::checks::{
    check_capabilities, check_manifest, socket_home, verify_daemon_file, DaemonFile, Target,
};
use super::host::{Inner, P2pHost, Paths};
use super::process::{run_cli, spawn_daemon, Exited, Guarded, StartedInfo};
use super::rpc::{RpcClient, RpcError};
use super::supervisor_types::*;
use super::{daemon_file, transport};

pub struct SystemClock(Instant);

impl SystemClock {
    pub fn new() -> Self {
        Self(Instant::now())
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn sleep(&self, duration: Duration) -> Fut<'static, ()> {
        Box::pin(tokio::time::sleep(duration))
    }
}

impl Link for RpcClient {
    fn call<'a>(
        &'a self,
        method: &'a str,
        params: Value,
        timeout: Duration,
    ) -> Fut<'a, Result<Value, RpcError>> {
        Box::pin(RpcClient::call(self, method, params, timeout))
    }

    fn take_dropped(&self) -> bool {
        RpcClient::take_dropped(self)
    }
}

struct GuardedProcess(Guarded);

impl Process for GuardedProcess {
    fn exited(&mut self) -> Fut<'_, Option<i32>> {
        Box::pin(self.0.exited())
    }

    fn kill(&mut self) -> Fut<'_, ()> {
        Box::pin(self.0.kill())
    }

    fn last_stderr(&self) -> Option<String> {
        self.0.last_stderr()
    }

    fn pid(&self) -> Option<u32> {
        self.0.pid()
    }
}

pub struct ProdSpawner {
    paths: Paths,
    file: StdMutex<Option<DaemonFile>>,
}

impl ProdSpawner {
    pub fn new(paths: Paths) -> Self {
        Self {
            paths,
            file: StdMutex::new(None),
        }
    }

    /// The manifest's daemon entry, read again before every use. Every path that can run the
    /// file passes `hash = true`: size and BLAKE3 are checked before anything is executed.
    async fn daemon(&self, target: &Target, hash: bool) -> Result<DaemonFile, StartError> {
        let folder = target.folder.clone();
        let checked = tokio::task::spawn_blocking(move || {
            let file = check_manifest(&folder)?;
            if hash {
                verify_daemon_file(&file)?;
            }
            Ok::<_, super::checks::CheckError>(file)
        })
        .await;
        match checked {
            Ok(Ok(file)) => Ok(file),
            Ok(Err(e)) => Err(StartError::Incompatible(e.0)),
            Err(e) => Err(StartError::Other(e.to_string())),
        }
    }

    fn effective_home(&self) -> Result<PathBuf, StartError> {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        socket_home(&self.paths.home, runtime.as_deref()).map_err(|e| StartError::Failed(e.0))
    }

    fn args(home: &Path, tail: &[&str]) -> Vec<String> {
        let mut args = vec!["--home".to_owned(), home.to_string_lossy().into_owned()];
        args.extend(["--profile", "lapis", "--json"].map(str::to_owned));
        args.extend(tail.iter().map(|a| (*a).to_owned()));
        args
    }
}

impl Spawner for ProdSpawner {
    fn prepare<'a>(&'a self, target: &'a Target) -> Fut<'a, Result<(), StartError>> {
        Box::pin(async move {
            let file = self.daemon(target, true).await?;
            let args = vec!["capabilities".to_owned(), "--json".to_owned()];
            let (code, out) = run_cli(&file.path, &target.folder, &args, Duration::from_secs(10))
                .await
                .map_err(|e| StartError::Other(format!("could not run the daemon: {e}")))?;
            let report: Value = serde_json::from_str(&out).map_err(|_| {
                StartError::Incompatible(format!("capabilities gave no report (exit {code:?})"))
            })?;
            check_capabilities(&report).map_err(|e| StartError::Incompatible(e.0))?;
            if let Ok(mut slot) = self.file.lock() {
                *slot = Some(file);
            }
            Ok(())
        })
    }

    fn start<'a>(&'a self, target: &'a Target) -> Fut<'a, Result<Started, StartError>> {
        Box::pin(async move {
            let file = self.daemon(target, true).await?;
            let home = self.effective_home()?;
            std::fs::create_dir_all(&self.paths.home)
                .map_err(|e| StartError::Other(e.to_string()))?;
            let args = Self::args(&home, &["daemon", "--init"]);
            let mut guard = spawn_daemon(&file.path, &self.paths.home, &args)
                .map_err(|e| StartError::Other(format!("could not start the daemon: {e}")))?;
            match guard.wait_started().await {
                Ok(info) => Ok(Started {
                    info,
                    process: Box::new(GuardedProcess(guard)),
                }),
                Err(Exited::Code(code)) => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    let said = guard.last_stderr().unwrap_or_default();
                    Err(match code {
                        Some(7) => StartError::AlreadyRunning,
                        Some(6 | 8) => StartError::Failed(format!(
                            "the daemon stopped (exit {code:?}): {said}"
                        )),
                        _ => {
                            StartError::Other(format!("the daemon stopped (exit {code:?}): {said}"))
                        }
                    })
                }
            }
        })
    }

    fn orphan_address<'a>(&'a self, target: &'a Target) -> Fut<'a, Result<String, String>> {
        Box::pin(async move {
            let file = self
                .daemon(target, true)
                .await
                .map_err(|e| format!("{e:?}"))?;
            let home = self.effective_home().map_err(|e| format!("{e:?}"))?;
            let args = Self::args(&home, &["status"]);
            let (_, out) = run_cli(&file.path, &self.paths.home, &args, Duration::from_secs(10))
                .await
                .map_err(|e| e.to_string())?;
            let status: Value = serde_json::from_str(&out).map_err(|e| e.to_string())?;
            status
                .get("controlAddress")
                .or_else(|| status.pointer("/status/controlAddress"))
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| "status gave no control address".to_owned())
        })
    }
}

/// The launcher's side effects around the daemon, reaching the host through a weak link so a
/// dropped host ends them.
pub struct ProdHooks {
    host: Weak<Inner>,
}

impl ProdHooks {
    pub fn new(host: Weak<Inner>) -> Self {
        Self { host }
    }

    fn host(&self) -> Option<P2pHost> {
        self.host.upgrade().map(P2pHost)
    }
}

impl Hooks for ProdHooks {
    fn pause_jobs(&self) -> Fut<'_, ()> {
        Box::pin(async move {
            let Some(host) = self.host() else { return };
            let jobs = host.engine.jobs(200).await.unwrap_or_default();
            for job in jobs.into_iter().filter(|j| j.driver_key == "p2p") {
                if matches!(
                    job.state,
                    lapis_engine::TransferState::Running | lapis_engine::TransferState::Queued
                ) {
                    if let Err(e) = host.engine.pause(job.id).await {
                        eprintln!("[p2p] could not pause {}: {e}", job.id);
                    }
                }
            }
        })
    }

    fn connect<'a>(&'a self, address: &'a str) -> Fut<'a, Result<Connected, String>> {
        Box::pin(async move {
            let (reader, writer) = transport::connect(address)
                .await
                .map_err(|e| e.to_string())?;
            let (client, events) = RpcClient::new(reader, writer);
            Ok(Connected {
                link: Arc::new(client),
                events,
            })
        })
    }

    fn baseline(&self) -> Vec<(String, Value)> {
        let Some(host) = self.host() else {
            return Vec::new();
        };
        let name = device_name(&settings_path(&host.paths.data_dir));
        let sync_inbox = host.paths.sync_inbox();
        if let Err(e) = std::fs::create_dir_all(&sync_inbox) {
            eprintln!("[p2p] could not create the sync inbox: {e}");
        }
        config_calls(&sync_inbox, &name, &host.options.extra_config)
    }

    fn write_daemon_file<'a>(
        &'a self,
        info: &'a StartedInfo,
        pid: Option<u32>,
    ) -> Fut<'a, Result<(), String>> {
        let dirs = self
            .host()
            .map(|h| (h.paths.ext_data.clone(), h.paths.sync_inbox()));
        Box::pin(async move {
            let (dir, sync_inbox) = dirs.ok_or("the launcher is closing")?;
            daemon_file::write(&dir, info, pid, &sync_inbox)
        })
    }

    fn delete_daemon_file(&self) -> Fut<'_, ()> {
        Box::pin(async move {
            if let Some(host) = self.host() {
                daemon_file::delete(&host.paths.ext_data);
            }
        })
    }

    fn set_available(&self, available: bool) -> Fut<'_, ()> {
        Box::pin(async move {
            if let Some(host) = self.host() {
                if let Err(e) = host.engine.set_p2p_available(available).await {
                    eprintln!("[p2p] set_p2p_available({available}) failed: {e}");
                }
            }
        })
    }

    fn ready(&self, link: Arc<dyn Link>, events: mpsc::Receiver<Value>) {
        if let Some(host) = self.host() {
            host.start_daemon_loop(link, events);
        }
    }

    fn gone(&self) {
        if let Some(host) = self.host() {
            host.stop_daemon_loop();
        }
    }
}

#[cfg(test)]
#[path = "prod_tests.rs"]
mod tests;
