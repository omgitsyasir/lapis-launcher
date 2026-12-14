//! The installed version, update checks, pre-update snapshots and DLC switches.

use lapis_engine::{
    EngineError, GameEntity, InstalledVersionInput, PreUpdateSnapshot, VersionCheck,
};
use tauri::State;
use uuid::Uuid;

use super::editing::shown;
use crate::engine::EngineState;

#[tauri::command]
pub async fn set_installed_version(
    state: State<'_, EngineState>,
    game_id: Uuid,
    version: Option<InstalledVersionInput>,
) -> Result<GameEntity, EngineError> {
    let game = state
        .engine()?
        .set_installed_version(game_id, version)
        .await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn check_latest_version(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<VersionCheck, EngineError> {
    state.engine()?.check_latest_version(game_id).await
}

#[tauri::command]
pub async fn snapshot_before_update(
    state: State<'_, EngineState>,
    game_id: Uuid,
    reason: String,
) -> Result<PreUpdateSnapshot, EngineError> {
    state
        .engine()?
        .snapshot_before_update(game_id, &reason)
        .await
}

#[tauri::command]
pub async fn set_dlc_active(
    state: State<'_, EngineState>,
    game_id: Uuid,
    dlc_id: String,
    active: Option<bool>,
) -> Result<GameEntity, EngineError> {
    let game = state
        .engine()?
        .set_dlc_active(game_id, &dlc_id, active)
        .await?;
    Ok(shown(&state, game))
}
