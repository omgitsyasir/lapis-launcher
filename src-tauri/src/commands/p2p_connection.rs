//! Peer-to-peer reachability: the launcher's connection settings, the status read and the
//! restart that applies the start-time keys. No command takes a role, an override name or a
//! config path from the window; those are constants in `p2p::connection_edit`.

use lapis_engine::EngineError;
use tauri::State;

use crate::p2p::connection_host::{SaveResult, SettingsView};
use crate::p2p::connection_settings::ConnectionSettings;
use crate::p2p::connection_status::ConnectionStatus;
use crate::p2p::P2pState;

#[tauri::command]
pub async fn p2p_connection_settings(
    state: State<'_, P2pState>,
) -> Result<SettingsView, EngineError> {
    Ok(state.host()?.connection_settings())
}

#[tauri::command]
pub async fn p2p_connection_set_settings(
    state: State<'_, P2pState>,
    settings: ConnectionSettings,
) -> Result<SaveResult, EngineError> {
    state.host()?.set_connection_settings(settings).await
}

/// A daemon that is stopped or does not answer is `running: false`, never an error.
#[tauri::command]
pub async fn p2p_connection_status(
    state: State<'_, P2pState>,
) -> Result<ConnectionStatus, EngineError> {
    Ok(state.host()?.connection_status().await)
}

#[tauri::command]
pub async fn p2p_connection_restart(state: State<'_, P2pState>) -> Result<(), EngineError> {
    state.host()?.restart_connection();
    Ok(())
}
