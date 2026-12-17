//! The real clock, daemon starter and launcher side effects behind the supervisor's traits.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::checks::{
    check_capabilities, check_manifest, socket_home, verify_daemon_file, DaemonFile, Target,
};
use super::connection_host::ConnectionRuntime;
use super::connection_start::{plan_start, start_with_retry, Attempt, ProdCli};
use super::host::Paths;
use super::process::{run_cli, spawn_daemon, Exited, Guarded};
use super::rpc::{RpcClient, RpcError};
use super::supervisor_types::*;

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
    runtime: Arc<ConnectionRuntime>,
    file: StdMutex<Option<DaemonFile>>,
}

impl ProdSpawner {
    pub fn new(paths: Paths, runtime: Arc<ConnectionRuntime>) -> Self {
        Self {
            paths,
            runtime,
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

/// Spawns the daemon once and waits for `daemon.started`.
fn attempt(
    bin: PathBuf,
    cwd: PathBuf,
    args: Vec<String>,
) -> Fut<'static, Result<Started, Attempt>> {
    Box::pin(async move {
        let mut guard = spawn_daemon(&bin, &cwd, &args).map_err(|e| {
            Attempt::Failed(StartError::Other(format!(
                "could not start the daemon: {e}"
            )))
        })?;
        match guard.wait_started().await {
            Ok(info) => Ok(Started {
                info,
                process: Box::new(GuardedProcess(guard)),
            }),
            Err(Exited::Code(code)) => {
                tokio::time::sleep(Duration::from_millis(100)).await;
                let said = guard.last_stderr().unwrap_or_default();
                Err(Attempt::Exited { code, said })
            }
        }
    })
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
            let cli = ProdCli::new(file.path.clone(), self.paths.home.clone(), home.clone());
            let plan = plan_start(&cli, &self.paths, &self.runtime).await;
            let args = Self::args(&home, &["daemon", "--init"]);
            let (bin, cwd) = (file.path, self.paths.home.clone());
            start_with_retry(&cli, &plan, &self.runtime, || {
                attempt(bin.clone(), cwd.clone(), args.clone())
            })
            .await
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

pub use super::prod_hooks::ProdHooks;

#[cfg(test)]
#[path = "prod_tests.rs"]
mod tests;
