//! The host's side of the connection settings: the runtime shared with the spawner, saving
//! settings (live while the daemon runs), the status read and the restart.

use std::net::Ipv6Addr;
use std::path::Path;
use std::sync::Mutex;

use lapis_engine::EngineError;
use serde::Serialize;
use serde_json::{json, Value};

use super::baseline::config_calls;
use super::connection_edit::{edit_config, live_calls, reconcile_friend_grants, start_time_edits};
use super::connection_ipv6::{listen_addresses, route_only, Ipv6Unavailable, StdOps};
use super::connection_settings::{connection_path, load, save, ConnectionSettings};
use super::connection_start::{port_of, StartPlan, StartSignature};
use super::connection_status::{map_status, ConnectionStatus};
use super::connection_validate::validate;
use super::host::{P2pEvent, P2pHost};
use super::rpc::CALL_TIMEOUT;
use super::supervisor_types::Link;
use crate::library_edit::error;

/// What IPv6 detection found for the daemon that runs (or ran last).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ipv6Runtime {
    #[default]
    Off,
    Probed(Ipv6Addr),
    Unavailable(Ipv6Unavailable),
}

/// Written by the spawner while it starts the daemon, read by the host.
#[derive(Default)]
pub struct ConnectionRuntime {
    applied: Mutex<Option<StartSignature>>,
    ipv6: Mutex<Ipv6Runtime>,
}

impl ConnectionRuntime {
    pub fn record(&self, plan: &StartPlan) {
        if let Ok(mut slot) = self.applied.lock() {
            *slot = Some(plan.signature.clone());
        }
        self.set_ipv6(plan.ipv6);
    }

    pub fn applied(&self) -> Option<StartSignature> {
        self.applied.lock().ok().and_then(|slot| slot.clone())
    }

    pub fn ipv6(&self) -> Ipv6Runtime {
        self.ipv6.lock().map(|slot| *slot).unwrap_or_default()
    }

    pub fn set_ipv6(&self, state: Ipv6Runtime) {
        if let Ok(mut slot) = self.ipv6.lock() {
            *slot = state;
        }
    }

    /// The daemon refused the IPv6 listeners and was started without them.
    pub fn refused_ipv6(&self) {
        self.set_ipv6(Ipv6Runtime::Unavailable(Ipv6Unavailable::DaemonRefused));
        if let Ok(mut slot) = self.applied.lock() {
            if let Some(applied) = slot.as_mut() {
                applied.listen.retain(|a| !a.contains("[::]"));
            }
        }
    }
}

/// The saved settings, or the defaults when the file is missing or no longer valid.
pub fn start_settings(data_dir: &Path) -> ConnectionSettings {
    let saved = load(&connection_path(data_dir));
    validate(&saved).unwrap_or_else(|_| ConnectionSettings::defaults())
}

/// The live keys as a baseline extra, so they are asserted on every start.
pub fn connection_extras(settings: &ConnectionSettings) -> Vec<(String, Value)> {
    live_calls(settings)
}

/// `config_calls` for a host: its own extras, then the connection ones.
pub fn baseline_calls(
    transfer_dir: &Path,
    name: &str,
    extra: &[(String, Value)],
    settings: &ConnectionSettings,
) -> Vec<(String, Value)> {
    let mut all = extra.to_vec();
    all.extend(connection_extras(settings));
    config_calls(transfer_dir, name, &all)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettingsView {
    pub settings: ConnectionSettings,
    pub defaults: ConnectionSettings,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    pub settings: ConnectionSettings,
    pub restart_needed: bool,
}

impl P2pHost {
    pub fn connection_settings(&self) -> SettingsView {
        SettingsView {
            settings: start_settings(&self.paths.data_dir),
            defaults: ConnectionSettings::defaults(),
        }
    }

    /// Validates and saves; while the daemon runs the live keys and friend grants apply at
    /// once and the start-time keys are written for the next start.
    pub async fn set_connection_settings(
        &self,
        settings: ConnectionSettings,
    ) -> Result<SaveResult, EngineError> {
        let clean = validate(&settings)?;
        let path = connection_path(&self.paths.data_dir);
        save(&path, &clean).map_err(|e| error("p2p.rpc-error", &e))?;
        let applied = match self.link() {
            Ok(link) => apply_live(&*link, &clean).await,
            Err(_) => Ok(()),
        };
        self.emit(P2pEvent::ConnectionChanged);
        applied?;
        let running = !self.is_stopped();
        let restart_needed =
            running && self.connection.applied().is_some_and(|a| a.differs(&clean));
        Ok(SaveResult {
            settings: clean,
            restart_needed,
        })
    }

    /// Reads `v1.status`; a daemon that is not running or does not answer is `running: false`.
    pub async fn connection_status(&self) -> ConnectionStatus {
        let settings = start_settings(&self.paths.data_dir);
        let status = match self.link() {
            Ok(link) => link.call("v1.status", json!({}), CALL_TIMEOUT).await.ok(),
            Err(_) => None,
        };
        let applied = self.connection.applied();
        map_status(
            status.as_ref(),
            &settings,
            self.connection.ipv6(),
            applied.as_ref(),
        )
    }

    pub fn restart_connection(&self) {
        self.supervisor().restart();
    }

    /// Makes friends match the saved toggles (on start and when a friend pairs).
    pub async fn reconcile_grants(&self, link: &dyn Link) {
        let settings = start_settings(&self.paths.data_dir);
        if let Err(e) = reconcile_friend_grants(link, &settings).await {
            eprintln!("[p2p] could not update friend grants: {}", e.message);
        }
    }
}

/// Edits a running daemon: the live keys, the start-time keys for the next start, then grants.
async fn apply_live(link: &dyn Link, settings: &ConnectionSettings) -> Result<(), EngineError> {
    let mut edits = live_calls(settings);
    let current = link
        .call(
            "v1.config.get",
            json!({"path": "listen.addresses"}),
            CALL_TIMEOUT,
        )
        .await?;
    let listen: Vec<String> = current
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let all = match port_of(&listen) {
        Some(port) => {
            let v6 = settings.ipv6 && route_only(&StdOps).is_ok();
            start_time_edits(settings, &listen_addresses(port, v6))
        }
        None => start_time_edits(settings, &listen).split_off(1),
    };
    edits.extend(all);
    edit_config(link, &edits).await?;
    reconcile_friend_grants(link, settings).await
}

#[cfg(test)]
#[path = "connection_host_tests.rs"]
mod tests;
