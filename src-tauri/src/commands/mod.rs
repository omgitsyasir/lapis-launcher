//! Thin async wrappers over the engine, returning its own DTOs and errors.

pub mod achievement_sources;
pub mod compat;
pub mod config_paths;
pub mod details;
pub mod discord_status;
pub mod editing;
pub mod emulator;
pub mod emulator_saves;
pub mod extension_config;
pub mod extensions;
pub mod friends;
pub mod game_extension_settings;
pub mod game_record;
pub mod host_settings;
pub mod identity;
pub mod installs;
pub mod library;
pub mod metadata;
pub mod p2p;
pub mod p2p_connection;
pub mod p2p_devices;
pub mod p2p_offers;
pub mod play;
pub mod playtime;
pub mod presence_text;
pub mod processor;
pub mod run_attributes;
pub mod saves;
pub mod scripts;
pub mod search;
pub mod storage;
pub mod sync;
pub mod sync_remotes;
pub mod transfers;
pub mod uninstall;
pub mod updates;
pub mod user_details;
pub mod user_documents;
pub mod user_identity;
pub mod versions;

#[cfg(test)]
#[path = "wire_tests.rs"]
mod wire_tests;

#[cfg(test)]
#[path = "registry_wire_tests.rs"]
mod registry_wire_tests;

use lapis_engine::{EngineError, StartupReport};
use serde::Serialize;
use tauri::State;

use crate::engine::EngineState;

#[derive(Serialize)]
pub struct EngineStatus {
    connected: bool,
    error: Option<EngineError>,
    report: Option<StartupReport>,
    /// Things worth telling the player once at startup (a setting that could not be moved).
    notices: Vec<String>,
}

#[tauri::command]
pub async fn get_engine_status(state: State<'_, EngineState>) -> Result<EngineStatus, EngineError> {
    Ok(EngineStatus {
        connected: state.engine().is_ok(),
        error: state.error(),
        report: state.report(),
        notices: state.notices(),
    })
}

/// What the pinned lapis-core build can do beyond the baseline; the window hides the
/// wizard steps and editor tabs for anything reported `false`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineFeatures {
    /// `true`: the pinned core has `AchievementSource` rules, formats and the dry run.
    achievement_sources: bool,
    /// `true`: the pinned core has `ConfigPathRule`, `set_config_paths` and the dry run.
    config_paths: bool,
}

#[tauri::command]
pub async fn engine_features() -> EngineFeatures {
    EngineFeatures {
        achievement_sources: true,
        config_paths: true,
    }
}
