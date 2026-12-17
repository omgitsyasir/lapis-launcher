//! The offline step before the daemon is spawned. p2p v0.1.0 reads `listen`, `discovery`,
//! `nat` and `relays` at start only, so those keys are written into its config with the CLI
//! (`config get` and `config set` edit config.json while no daemon runs; `init` runs first
//! when the profile does not exist, exit code 6). A failed write is a warning, never a failed
//! start. Live keys go through `connection_edit`. The IPv6 retry goes away at the v0.2.0 pin.

use std::net::Ipv6Addr;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{json, Value};

use super::baseline::{device_name, settings_path};
use super::connection_edit::start_time_edits;
use super::connection_host::{start_settings, ConnectionRuntime, Ipv6Runtime};
use super::connection_ipv6::{listen_addresses, probe, Ipv6Unavailable, StdOps};
use super::connection_settings::ConnectionSettings;
use super::connection_validate::masked;
use super::host::Paths;
use super::process::run_cli;
use super::supervisor_types::{Fut, StartError, Started};

const LISTEN: &str = "listen.addresses";

/// Runs the daemon binary's CLI (stdout text and exit code); tests supply a fake.
pub trait Cli: Send + Sync {
    fn run<'a>(&'a self, args: &'a [String]) -> Fut<'a, Result<(Option<i32>, String), String>>;
}

pub struct ProdCli {
    bin: PathBuf,
    cwd: PathBuf,
    home: PathBuf,
}

impl ProdCli {
    pub fn new(bin: PathBuf, cwd: PathBuf, home: PathBuf) -> Self {
        Self { bin, cwd, home }
    }
}

impl Cli for ProdCli {
    fn run<'a>(&'a self, tail: &'a [String]) -> Fut<'a, Result<(Option<i32>, String), String>> {
        let mut args = vec![
            "--home".to_owned(),
            self.home.to_string_lossy().into_owned(),
        ];
        args.extend(["--profile", "lapis", "--json"].map(str::to_owned));
        args.extend(tail.iter().cloned());
        Box::pin(async move {
            run_cli(&self.bin, &self.cwd, &args, Duration::from_secs(10))
                .await
                .map_err(|e| e.to_string())
        })
    }
}

/// The start-time values in force for one run, and the setting they came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartSignature {
    pub listen: Vec<String>,
    pub stun: Vec<String>,
    pub discovery: Vec<String>,
    pub relays: Vec<String>,
    pub ipv6: bool,
}

impl StartSignature {
    pub fn from_settings(settings: &ConnectionSettings, listen: Vec<String>) -> Self {
        Self {
            listen,
            stun: settings.stun_servers.clone(),
            discovery: settings.discovery_servers.clone(),
            relays: settings.relays.clone(),
            ipv6: settings.ipv6,
        }
    }

    /// Whether `settings` would write something else at the next start.
    pub fn differs(&self, settings: &ConnectionSettings) -> bool {
        self.stun != settings.stun_servers
            || self.discovery != settings.discovery_servers
            || self.relays != settings.relays
            || self.ipv6 != settings.ipv6
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartPlan {
    pub ipv6_listeners: bool,
    pub port: Option<u16>,
    pub signature: StartSignature,
    pub warnings: Vec<String>,
    pub ipv6: Ipv6Runtime,
}

/// The port of the first IPv4 `quic://` or `tcp://` listener.
pub fn port_of(listen: &[String]) -> Option<u16> {
    listen.iter().find_map(|entry| {
        let rest = entry
            .strip_prefix("quic://0.0.0.0:")
            .or_else(|| entry.strip_prefix("tcp://0.0.0.0:"))?;
        rest.parse::<u16>().ok().filter(|p| *p > 0)
    })
}

/// What the daemon said, token masked.
fn said(out: &str) -> String {
    let parsed: Option<Value> = serde_json::from_str(out).ok();
    let message = parsed
        .as_ref()
        .and_then(|v| v.pointer("/error/message"))
        .and_then(Value::as_str)
        .map_or_else(|| out.trim().chars().take(200).collect(), str::to_owned);
    masked(&message)
}

/// `config get <path>`: the value, or the exit code and message.
async fn config_get(cli: &dyn Cli, path: &str) -> Result<Value, (Option<i32>, String)> {
    let args = ["config", "get", path].map(str::to_owned);
    match cli.run(&args).await {
        Ok((Some(0), out)) => {
            serde_json::from_str(out.trim()).map_err(|e| (Some(0), e.to_string()))
        }
        Ok((code, out)) => Err((code, said(&out))),
        Err(e) => Err((None, e)),
    }
}

async fn config_set(cli: &dyn Cli, path: &str, value: &Value) -> Result<(), String> {
    let args = ["config", "set", path, &value.to_string()].map(str::to_owned);
    match cli.run(&args).await {
        Ok((Some(0), _)) => Ok(()),
        Ok((code, out)) => Err(format!("exit {code:?}: {}", said(&out))),
        Err(e) => Err(e),
    }
}

fn strings(value: &Value) -> Vec<String> {
    let all = value.as_array().map(|a| a.iter().filter_map(Value::as_str));
    all.map(|a| a.map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The current listen list; a profile that does not exist yet is created first.
async fn read_listen(cli: &dyn Cli, name: &str, warnings: &mut Vec<String>) -> Option<Vec<String>> {
    let mut read = config_get(cli, LISTEN).await;
    if matches!(read, Err((Some(6), _))) {
        let init = ["init", "--name", name].map(str::to_owned);
        match cli.run(&init).await {
            Ok((Some(0), _)) => read = config_get(cli, LISTEN).await,
            other => warnings.push(format!("could not create the profile: {other:?}")),
        }
    }
    match read {
        Ok(value) => Some(strings(&value)),
        Err((code, why)) => {
            warnings.push(format!("could not read {LISTEN} (exit {code:?}): {why}"));
            None
        }
    }
}

/// Writes the start-time keys that differ from the config and reports what is in force.
pub async fn prepare(
    cli: &dyn Cli,
    settings: &ConnectionSettings,
    name: &str,
    probe: impl Fn(u16) -> Result<Ipv6Addr, Ipv6Unavailable>,
) -> StartPlan {
    let mut warnings = Vec::new();
    let current = read_listen(cli, name, &mut warnings).await;
    let port = current.as_deref().and_then(port_of);
    if port.is_none() && current.is_some() {
        warnings.push("no IPv4 listener port found; the listen list is left alone".to_owned());
    }
    let probed = port.filter(|_| settings.ipv6).map(&probe);
    let (ipv6, want_v6) = match probed {
        Some(Ok(addr)) => (Ipv6Runtime::Probed(addr), true),
        Some(Err(why)) => (Ipv6Runtime::Unavailable(why), false),
        None => (Ipv6Runtime::Off, false),
    };
    let listen = port
        .map(|p| listen_addresses(p, want_v6))
        .unwrap_or_default();
    let mut force = StartSignature::from_settings(settings, current.clone().unwrap_or_default());
    for (path, value) in start_time_edits(settings, &listen) {
        let is_listen = path == LISTEN;
        if is_listen && port.is_none() {
            continue;
        }
        let have = match (is_listen, &current) {
            (true, Some(list)) => Ok(json!(list)),
            _ => config_get(cli, &path).await.map_err(|(_, why)| why),
        };
        if have.as_ref().is_ok_and(|v| *v == value) {
            continue;
        }
        let kept = have.unwrap_or(Value::Null);
        match config_set(cli, &path, &value).await {
            Ok(()) => {}
            Err(why) => {
                warnings.push(format!("could not set {path}: {why}"));
                force.keep(&path, &kept);
                continue;
            }
        }
        if is_listen {
            force.listen = listen.clone();
        }
    }
    StartPlan {
        ipv6_listeners: want_v6,
        port,
        signature: force,
        warnings,
        ipv6,
    }
}

impl StartSignature {
    fn keep(&mut self, path: &str, old: &Value) {
        match path {
            "nat.stunServers" => self.stun = strings(old),
            "discovery.global" => self.discovery = strings(old),
            "relays" => self.relays = strings(old),
            _ => {}
        }
    }
}

/// Writes the IPv4-only listen list after a daemon refused the IPv6 listeners.
pub async fn retry_without_ipv6(cli: &dyn Cli, port: u16) -> Result<(), String> {
    config_set(cli, LISTEN, &json!(listen_addresses(port, false))).await
}

/// Reads the settings, prepares the config and records the result in the runtime.
pub async fn plan_start(cli: &dyn Cli, paths: &Paths, runtime: &ConnectionRuntime) -> StartPlan {
    let settings = start_settings(&paths.data_dir);
    let name = device_name(&settings_path(&paths.data_dir));
    let plan = prepare(cli, &settings, &name, |port| probe(&StdOps, port)).await;
    for warning in &plan.warnings {
        eprintln!("[p2p] {warning}");
    }
    runtime.record(&plan);
    plan
}

pub enum Attempt {
    /// The process ended before `daemon.started`.
    Exited {
        code: Option<i32>,
        said: String,
    },
    Failed(StartError),
}

pub fn exit_error(code: Option<i32>, said: &str) -> StartError {
    let text = format!("the daemon stopped (exit {code:?}): {said}");
    match code {
        Some(7) => StartError::AlreadyRunning,
        Some(6 | 8) => StartError::Failed(text),
        _ => StartError::Other(text),
    }
}

/// Starts through `spawn`. When the plan had IPv6 listeners and the daemon exits before
/// `daemon.started` (any code but 7), the listen list is rewritten IPv4-only and it starts
/// once more; the runtime then says IPv6 was refused. Never a third start.
pub async fn start_with_retry(
    cli: &dyn Cli,
    plan: &StartPlan,
    runtime: &ConnectionRuntime,
    mut spawn: impl FnMut() -> Fut<'static, Result<Started, Attempt>>,
) -> Result<Started, StartError> {
    let mut retried = false;
    loop {
        match spawn().await {
            Ok(started) => return Ok(started),
            Err(Attempt::Failed(error)) => return Err(error),
            Err(Attempt::Exited { code, said }) => {
                let port = plan.port.filter(|_| plan.ipv6_listeners && !retried);
                let Some(port) = port.filter(|_| code != Some(7)) else {
                    return Err(exit_error(code, &said));
                };
                retried = true;
                if let Err(why) = retry_without_ipv6(cli, port).await {
                    eprintln!("[p2p] could not rewrite the listen list: {why}");
                    return Err(exit_error(code, &said));
                }
                runtime.refused_ipv6();
            }
        }
    }
}

#[cfg(test)]
#[path = "connection_start_tests.rs"]
mod tests;
