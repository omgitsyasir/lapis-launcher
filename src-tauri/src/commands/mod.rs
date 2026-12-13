//! Thin async wrappers over the engine, returning its own DTOs and errors.

pub mod details;
pub mod editing;
pub mod emulator;
pub mod extensions;
pub mod identity;
pub mod installs;
pub mod library;
pub mod metadata;
pub mod p2p;
pub mod p2p_offers;
pub mod play;
pub mod providers;
pub mod saves;
pub mod transfers;
pub mod uninstall;
pub mod updates;

use lapis_engine::{EngineError, StartupReport};
use serde::Serialize;
use tauri::State;

use crate::engine::EngineState;

#[derive(Serialize)]
pub struct EngineStatus {
    connected: bool,
    error: Option<EngineError>,
    report: Option<StartupReport>,
}

#[tauri::command]
pub async fn get_engine_status(state: State<'_, EngineState>) -> Result<EngineStatus, EngineError> {
    Ok(EngineStatus {
        connected: state.engine().is_ok(),
        error: state.error(),
        report: state.report(),
    })
}
