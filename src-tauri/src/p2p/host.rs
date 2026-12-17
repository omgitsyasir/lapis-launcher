//! The host: one value holding the engine, the paths, the supervisor and the offers, shared by
//! the commands and the background tasks. Everything is derived from the engine's data folder.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};

use lapis_engine::{EngineError, LapisEngine};
use serde::Serialize;
use serde_json::Value;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use uuid::Uuid;

use super::checks::{eligible, EXTENSION_ID};
use super::connection_host::ConnectionRuntime;
use super::inbox::IncomingOffer;
use super::offers_store::OfferStore;
use super::prod::{ProdHooks, ProdSpawner, SystemClock};
use super::supervisor::Supervisor;
use super::supervisor_types::{Link, State, Status};
use crate::library_edit::error;

/// Sends events to the window; tests collect them instead.
pub type Emit = Arc<dyn Fn(P2pEvent) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P2pStatus {
    #[serde(flatten)]
    pub status: Status,
    pub installed: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum P2pEvent {
    StatusChanged {
        status: P2pStatus,
    },
    FriendsChanged,
    Pairing {
        ok: bool,
        message: String,
    },
    IncomingChanged,
    OutgoingChanged,
    ConnectionChanged,
    ExtensionProgress {
        offer_id: String,
        bytes_done: u64,
        bytes_total: u64,
    },
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// `v1.config.set` calls applied after the baseline (the loopback test sets listen addresses).
    pub extra_config: Vec<(String, Value)>,
}

/// Every folder the host uses.
#[derive(Debug, Clone)]
pub struct Paths {
    pub data_dir: PathBuf,
    /// `<data_dir>/extension-data/lapis-p2p`: the sidecar's data folder, holding `daemon.json`.
    pub ext_data: PathBuf,
    /// `<ext_data>/p2p`: the daemon's own home.
    pub home: PathBuf,
}

impl Paths {
    pub fn new(data_dir: PathBuf) -> Self {
        let ext_data = data_dir.join("extension-data").join(EXTENSION_ID);
        let home = ext_data.join("p2p");
        Self {
            data_dir,
            ext_data,
            home,
        }
    }

    fn profile(&self) -> PathBuf {
        self.home.join("lapis")
    }

    pub fn inbox(&self) -> PathBuf {
        self.profile().join("inbox")
    }

    pub fn outbox(&self) -> PathBuf {
        self.profile().join("outbox")
    }

    /// Where game mirrors live; nothing outside it is ever deleted as a mirror.
    pub fn mirrors(&self) -> PathBuf {
        self.outbox().join("mirrors")
    }

    pub fn tmp(&self) -> PathBuf {
        self.profile().join("tmp")
    }

    /// The daemon's `transfer.directory`, scanned by the lapis-p2p sidecar for `lapis-sync-*`
    /// hints. Launcher-owned; friend cards never land here.
    pub fn sync_inbox(&self) -> PathBuf {
        self.data_dir.join("launcher").join("p2p").join("inbox")
    }
}

pub struct Inner {
    pub engine: LapisEngine,
    pub paths: Paths,
    pub options: Options,
    pub emit: Emit,
    pub supervisor: Supervisor,
    pub connection: Arc<ConnectionRuntime>,
    pub store: OfferStore,
    /// The host is the only writer of the daemon's `shares`; edits take turns.
    pub shares: Mutex<()>,
    pub incoming: Mutex<Vec<IncomingOffer>>,
    /// Parsed cards by offer id, for offers that are ready to install.
    pub cards: StdMutex<HashMap<String, Value>>,
    /// Engine job id to the offer it installs.
    pub installing: StdMutex<HashMap<Uuid, String>>,
    pub tasks: StdMutex<Vec<JoinHandle<()>>>,
    pub daemon_task: StdMutex<Option<JoinHandle<()>>>,
}

#[derive(Clone)]
pub struct P2pHost(pub Arc<Inner>);

impl std::ops::Deref for P2pHost {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl P2pHost {
    /// Starts supervising for the engine that opened `data_dir`. Needs a Tokio runtime.
    pub fn start(engine: LapisEngine, data_dir: PathBuf, options: Options, emit: Emit) -> Self {
        let paths = Paths::new(data_dir);
        let store = OfferStore::new(&paths.data_dir);
        let connection = Arc::new(ConnectionRuntime::default());
        let spawner = Arc::new(ProdSpawner::new(paths.clone(), Arc::clone(&connection)));
        let inner = Arc::new_cyclic(|weak| Inner {
            supervisor: Supervisor::spawn(
                Arc::new(SystemClock::new()),
                spawner,
                Arc::new(ProdHooks::new(weak.clone())),
            ),
            connection,
            engine,
            store,
            paths,
            options,
            emit,
            shares: Mutex::new(()),
            incoming: Mutex::new(Vec::new()),
            cards: StdMutex::new(HashMap::new()),
            installing: StdMutex::new(HashMap::new()),
            tasks: StdMutex::new(Vec::new()),
            daemon_task: StdMutex::new(None),
        });
        let host = Self(inner);
        host.load_received();
        host.spawn_loops();
        host
    }

    pub fn supervisor(&self) -> &Supervisor {
        &self.supervisor
    }

    /// The control connection while the daemon runs.
    pub fn link(&self) -> Result<Arc<dyn Link>, EngineError> {
        self.supervisor().link().ok_or_else(unavailable)
    }

    pub fn emit(&self, event: P2pEvent) {
        (self.emit)(event);
    }

    /// The supervisor's status plus what the extension list says.
    pub async fn status(&self) -> P2pStatus {
        let record = self
            .engine
            .extensions()
            .await
            .ok()
            .and_then(|o| o.extensions.into_iter().find(|e| e.id == EXTENSION_ID));
        P2pStatus {
            status: self.supervisor().status(),
            installed: record.is_some(),
            enabled: record.is_some_and(|r| r.enabled),
        }
    }

    /// Starts, stops or moves the daemon to match the installed extension.
    pub async fn reconcile(&self) {
        let (overview, registry) = tokio::join!(self.engine.extensions(), self.engine.registry());
        let target = match (overview, registry) {
            (Ok(o), Ok(r)) => eligible(&o, &r),
            _ => None,
        };
        self.supervisor().reconcile(target);
    }

    /// Stops the daemon (orderly) and the background tasks.
    pub async fn shutdown(&self) {
        self.supervisor().shutdown().await;
        if let Ok(mut tasks) = self.tasks.lock() {
            tasks.drain(..).for_each(|t| t.abort());
        }
        if let Ok(mut task) = self.daemon_task.lock() {
            if let Some(task) = task.take() {
                task.abort();
            }
        }
    }

    /// Whether the daemon is neither running nor starting.
    pub fn is_stopped(&self) -> bool {
        !matches!(
            self.supervisor().status().state,
            State::Running | State::Starting
        )
    }
}

pub fn unavailable() -> EngineError {
    error("p2p.daemon-unavailable", "Peer-to-peer is not running.")
}

impl P2pHost {
    /// Renames this device: remembered here and told to the daemon when it runs.
    pub async fn set_device_name(&self, name: &str) -> Result<(), EngineError> {
        let name = super::pairing::clean_name(name)?;
        let path = super::baseline::settings_path(&self.paths.data_dir);
        super::baseline::save_device_name(&path, &name).map_err(|e| error("p2p.rpc-error", &e))?;
        if let Ok(link) = self.link() {
            let params = serde_json::json!({"path": "device.name", "value": name});
            link.call("v1.config.set", params, super::rpc::CALL_TIMEOUT)
                .await?;
        }
        self.supervisor().set_device_name(name);
        Ok(())
    }

    /// Deletes this device's identity and friends. Only while the daemon is stopped.
    pub fn forget_device(&self) -> Result<(), EngineError> {
        if !self.is_stopped() {
            return Err(error(
                "p2p.running",
                "Turn peer-to-peer off before forgetting this device.",
            ));
        }
        for dir in [self.paths.home.clone(), self.paths.sync_inbox()] {
            match std::fs::remove_dir_all(&dir) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(error(
                        "p2p.rpc-error",
                        &format!("Could not forget this device: {e}"),
                    ))
                }
            }
        }
        self.clear_offers();
        self.emit(P2pEvent::FriendsChanged);
        Ok(())
    }
}
