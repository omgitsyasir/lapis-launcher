//! The launcher's side effects around the daemon, reaching the host through a weak link so a
//! dropped host ends them.

use std::sync::{Arc, Weak};

use serde_json::Value;
use tokio::sync::mpsc;

use super::baseline::{device_name, settings_path};
use super::connection_host::{baseline_calls, start_settings};
use super::host::{Inner, P2pHost};
use super::process::StartedInfo;
use super::rpc::RpcClient;
use super::supervisor_types::*;
use super::{daemon_file, transport};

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
        let settings = start_settings(&host.paths.data_dir);
        baseline_calls(&sync_inbox, &name, &host.options.extra_config, &settings)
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
