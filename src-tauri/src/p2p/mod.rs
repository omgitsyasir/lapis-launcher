//! The launcher's side of the lapis-p2p extension: it supervises the extension's daemon, pairs
//! with friends, and sends and receives offers. Every path comes from the engine's data folder.

mod baseline;
pub mod checks;
pub mod connection_edit;
pub mod connection_host;
pub mod connection_ipv6;
pub mod connection_settings;
pub mod connection_start;
pub mod connection_status;
pub mod connection_validate;
pub mod daemon_config;
pub mod daemon_file;
mod device_code;
pub mod device_pairing;
pub mod device_pairing_store;
mod device_peers;
pub mod device_sync;
mod diskspace;
pub mod host;
pub mod inbox;
mod incoming;
mod incoming_install;
pub mod mirror;
mod offer_deliver;
pub mod offer_extension;
pub mod offer_game;
mod offers_store;
pub mod outgoing;
mod outgoing_list;
mod outgoing_upkeep;
pub mod pairing;
mod process;
#[cfg(target_os = "linux")]
mod process_linux;
#[cfg(unix)]
mod process_unix;
#[cfg(windows)]
mod process_windows;
mod prod;
mod prod_hooks;
mod receive;
pub mod rpc;
mod rpc_error;
mod rpc_line;
pub mod shares;
pub mod supervisor;
mod supervisor_handle;
mod supervisor_start;
pub mod supervisor_types;
pub mod transport;
mod watch;

#[cfg(test)]
mod device_pairing_fakes;
#[cfg(test)]
mod offer_deliver_tests;
#[cfg(test)]
mod offer_tests;
#[cfg(test)]
mod role_guard_tests;
#[cfg(test)]
mod supervisor_fakes;
#[cfg(test)]
mod supervisor_restart_tests;

use std::sync::Mutex;
use std::time::Duration;

use lapis_engine::{EngineError, LapisEngine};
use tauri::{AppHandle, Emitter, Manager, Runtime};

pub use host::{Options, P2pEvent, P2pHost, P2pStatus};

use crate::library_edit::error;

/// The name the window listens on.
pub const EVENT_NAME: &str = "p2p-event";

/// The most the launcher waits for the daemon to stop when it exits.
const EXIT_LIMIT: Duration = Duration::from_secs(8);

/// Managed by Tauri from the start; the host is set once the engine has opened.
#[derive(Default)]
pub struct P2pState {
    host: Mutex<Option<P2pHost>>,
}

impl P2pState {
    pub fn host(&self) -> Result<P2pHost, EngineError> {
        let slot = self
            .host
            .lock()
            .map_err(|_| error("p2p.daemon-unavailable", "Peer-to-peer is not available."))?;
        slot.clone()
            .ok_or_else(|| error("p2p.daemon-unavailable", "Peer-to-peer is not available."))
    }

    pub fn set(&self, host: P2pHost) {
        if let Ok(mut slot) = self.host.lock() {
            *slot = Some(host);
        }
    }

    pub fn take(&self) -> Option<P2pHost> {
        self.host.lock().ok().and_then(|mut slot| slot.take())
    }
}

/// Call from Tauri's setup, before the engine opens.
pub fn manage<R: Runtime>(app: &AppHandle<R>) {
    app.manage(P2pState::default());
}

/// Call after the engine opened `data_dir`.
pub fn start<R: Runtime>(app: &AppHandle<R>, engine: LapisEngine, data_dir: std::path::PathBuf) {
    let handle = app.clone();
    let emit = std::sync::Arc::new(move |event: P2pEvent| {
        if let Err(e) = handle.emit(EVENT_NAME, event) {
            eprintln!("could not emit a p2p event: {e}");
        }
    });
    let host = P2pHost::start(engine, data_dir, Options::default(), emit);
    if let Some(state) = app.try_state::<P2pState>() {
        state.set(host);
    }
}

/// Blocks on `fut` for at most `limit`. The timeout is built inside the runtime: creating it
/// outside needs a reactor and panics on a plain thread.
fn block_on_with_timeout<F>(
    limit: Duration,
    fut: F,
) -> Result<F::Output, tokio::time::error::Elapsed>
where
    F: std::future::Future,
{
    tauri::async_runtime::block_on(async move { tokio::time::timeout(limit, fut).await })
}

/// Call once on exit, before the engine stops, so p2p jobs are paused while it is alive.
pub fn shutdown_blocking<R: Runtime>(app: &AppHandle<R>) {
    let Some(host) = app.try_state::<P2pState>().and_then(|s| s.take()) else {
        return;
    };
    let stopped = block_on_with_timeout(EXIT_LIMIT, host.shutdown());
    if stopped.is_err() {
        eprintln!("the lapis-p2p daemon did not stop in time; the job object will end it");
    }
}

#[cfg(test)]
pub(crate) struct Scratch(pub std::path::PathBuf);

#[cfg(test)]
impl Scratch {
    pub fn new() -> Result<Self, std::io::Error> {
        let dir = std::env::temp_dir().join(format!("lapis-p2p-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }
}

#[cfg(test)]
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod block_tests {
    use super::*;

    #[test]
    fn blocking_timeout_works_from_a_plain_thread() {
        let done =
            std::thread::spawn(|| block_on_with_timeout(Duration::from_secs(5), async { 7 }))
                .join();
        assert!(matches!(done, Ok(Ok(7))));
        let late = std::thread::spawn(|| {
            block_on_with_timeout(Duration::from_millis(20), std::future::pending::<()>())
        })
        .join();
        assert!(matches!(late, Ok(Err(_))));
    }
}
