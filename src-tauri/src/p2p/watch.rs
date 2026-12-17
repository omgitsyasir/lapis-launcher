//! The event loops: the engine's events decide whether the daemon runs and keep shares honest;
//! the daemon's events feed pairing, the inbox and the outgoing list.

use std::sync::Arc;
use std::time::{Duration, Instant};

use lapis_engine::EngineEvent;
use serde_json::Value;
use tokio::sync::{broadcast::error::RecvError, mpsc};

use super::host::{P2pEvent, P2pHost};
use super::supervisor_types::Link;

const SWEEP_EVERY: Duration = Duration::from_secs(3600);
const PROGRESS_EVERY: Duration = Duration::from_secs(1);

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

impl P2pHost {
    pub fn spawn_loops(&self) {
        let engine = tokio::spawn(engine_loop(self.clone()));
        let status = tokio::spawn(status_loop(self.clone()));
        if let Ok(mut tasks) = self.tasks.lock() {
            tasks.extend([engine, status]);
        }
    }

    /// Follows the daemon's events until it goes.
    pub fn start_daemon_loop(&self, link: Arc<dyn Link>, events: mpsc::Receiver<Value>) {
        let task = tokio::spawn(daemon_loop(self.clone(), link, events));
        if let Ok(mut slot) = self.daemon_task.lock() {
            if let Some(old) = slot.replace(task) {
                old.abort();
            }
        }
    }

    pub fn stop_daemon_loop(&self) {
        if let Ok(mut slot) = self.daemon_task.lock() {
            if let Some(task) = slot.take() {
                task.abort();
            }
        }
        self.emit(P2pEvent::FriendsChanged);
    }

    /// Everything the window shows, read again.
    async fn resync(&self, link: &dyn Link) {
        self.resync_incoming(link).await;
        self.emit(P2pEvent::FriendsChanged);
        self.emit(P2pEvent::IncomingChanged);
        self.emit(P2pEvent::OutgoingChanged);
    }

    async fn on_engine_event(&self, event: EngineEvent) {
        match event {
            EngineEvent::ExtensionsChanged | EngineEvent::Resync => {
                self.reconcile().await;
                self.ensure_friends_config().await;
            }
            EngineEvent::GameStarted { game_id, .. }
            | EngineEvent::GameExited { game_id, .. }
            | EngineEvent::GameChanged { game_id }
            | EngineEvent::GameStateChanged { game_id, .. } => self.game_changed(game_id).await,
            EngineEvent::TransferChanged { job } => self.job_changed(&job).await,
            _ => {}
        }
    }

    async fn on_daemon_event(&self, link: &dyn Link, event: Value, last_progress: &mut Instant) {
        let data = event.get("data").cloned().unwrap_or(Value::Null);
        let incoming = text(&data, "direction") == "in";
        match text(&event, "type") {
            "transfer.offered" => self.on_offered(link, &data).await,
            "transfer.completed" if incoming => self.on_card_arrived(text(&data, "id")).await,
            "transfer.completed" => {
                self.upload_done(&data).await;
                self.emit(P2pEvent::OutgoingChanged);
            }
            "transfer.failed" if incoming => {
                self.on_card_failed(text(&data, "id"), text(&data, "reason"))
                    .await
            }
            "transfer.failed" => self.emit(P2pEvent::OutgoingChanged),
            "transfer.accepted" | "transfer.progress" if !incoming => {
                if last_progress.elapsed() >= PROGRESS_EVERY {
                    *last_progress = Instant::now();
                    self.emit(P2pEvent::OutgoingChanged);
                }
            }
            "pair.succeeded" => {
                let name = text(&data, "name");
                let paired = if name.is_empty() {
                    "Paired.".to_owned()
                } else {
                    format!("Paired with {name}.")
                };
                // Only a session started as a device pair is ever promoted.
                let device = self.on_device_paired(link, &data).await;
                if device.is_none() {
                    // A new friend gets the helping grants at once.
                    self.reconcile_grants(link).await;
                }
                let message = device.unwrap_or(paired);
                self.emit(P2pEvent::Pairing { ok: true, message });
                self.emit(P2pEvent::FriendsChanged);
            }
            "pair.failed" => {
                self.on_device_pair_failed(&data);
                self.emit(P2pEvent::Pairing {
                    ok: false,
                    message: text(&data, "reason").to_owned(),
                });
            }
            "peer.connected" | "peer.disconnected" | "peer.introduced" | "peer.unintroduced" => {
                self.emit(P2pEvent::FriendsChanged);
            }
            "nat.changed" => self.emit(P2pEvent::ConnectionChanged),
            "events.dropped" => self.resync(link).await,
            _ => {}
        }
    }
}

async fn engine_loop(host: P2pHost) {
    let mut events = host.engine.subscribe();
    host.reconcile().await;
    let mut sweep = tokio::time::interval(SWEEP_EVERY);
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Ok(EngineEvent::ShutDown) | Err(RecvError::Closed) => return,
                Ok(event) => host.on_engine_event(event).await,
                Err(RecvError::Lagged(_)) => host.reconcile().await,
            },
            _ = sweep.tick() => host.sweep().await,
        }
    }
}

async fn status_loop(host: P2pHost) {
    let mut changes = host.supervisor().subscribe();
    while changes.changed().await.is_ok() {
        let status = host.status().await;
        host.emit(P2pEvent::StatusChanged { status });
    }
}

async fn daemon_loop(host: P2pHost, link: Arc<dyn Link>, mut events: mpsc::Receiver<Value>) {
    host.resync(&*link).await;
    host.reconcile_grants(&*link).await;
    host.ensure_sync_config().await;
    host.ensure_friends_config().await;
    host.sweep().await;
    let mut last_progress = Instant::now();
    while let Some(event) = events.recv().await {
        if link.take_dropped() {
            host.resync(&*link).await;
        }
        host.on_daemon_event(&*link, event, &mut last_progress)
            .await;
    }
}
