//! Sync status and passes, conflicts, devices, save nodes and pending actions. Thin wrappers
//! on the engine: its DTOs pass through as core serializes them, errors stay `EngineError`.

use lapis_engine::{
    ConflictChoice, DeviceDto, EngineError, GameEntity, PendingActionDto, ResolveResult,
    SaveNodeDto, SyncConflictDto, SyncPassReport, SyncStatusDto,
};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

/// The game-level calls (`split_alias` and the pending-action trio) are documented for core
/// v0.1.0-beta.9 but their module is not compiled into that tag. Until the pin moves to a tag
/// that has them, they answer `lapis.needsCore`, as the other not-yet-available calls do.
fn needs_core() -> EngineError {
    EngineError {
        code: "lapis.needsCore",
        message: "Needs a newer Lapis core.".to_owned(),
        notices: Vec::new(),
        data: None,
    }
}

#[tauri::command]
pub async fn sync_status(state: State<'_, EngineState>) -> Result<SyncStatusDto, EngineError> {
    state.engine()?.sync_status().await
}

/// A pass for the named instance, or for every one; returns when each has ended.
#[tauri::command]
pub async fn sync_now(
    state: State<'_, EngineState>,
    remote_id: Option<String>,
) -> Result<SyncPassReport, EngineError> {
    state.engine()?.sync_now(remote_id.as_deref()).await
}

#[tauri::command]
pub async fn list_conflicts(
    state: State<'_, EngineState>,
    game_id: Option<Uuid>,
) -> Result<Vec<SyncConflictDto>, EngineError> {
    state.engine()?.list_conflicts(game_id).await
}

#[tauri::command]
pub async fn resolve_conflict(
    state: State<'_, EngineState>,
    conflict_id: String,
    choice: ConflictChoice,
) -> Result<ResolveResult, EngineError> {
    state.engine()?.resolve_conflict(&conflict_id, choice).await
}

#[tauri::command]
pub async fn devices(state: State<'_, EngineState>) -> Result<Vec<DeviceDto>, EngineError> {
    state.engine()?.devices().await
}

#[tauri::command]
pub async fn set_device_name(
    state: State<'_, EngineState>,
    name: String,
) -> Result<(), EngineError> {
    state.engine()?.set_device_name(&name).await
}

#[tauri::command]
pub async fn forget_device(
    state: State<'_, EngineState>,
    device_id: String,
) -> Result<(), EngineError> {
    state.engine()?.forget_device(&device_id).await
}

#[tauri::command]
pub async fn save_nodes(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<Vec<SaveNodeDto>, EngineError> {
    state.engine()?.save_nodes(game_id).await
}

#[tauri::command]
pub async fn fetch_save(
    state: State<'_, EngineState>,
    game_id: Uuid,
    save_id: String,
) -> Result<(), EngineError> {
    state.engine()?.fetch_save(game_id, &save_id).await
}

#[tauri::command]
pub async fn split_alias(
    state: State<'_, EngineState>,
    alias_id: Uuid,
) -> Result<GameEntity, EngineError> {
    let _ = (state, alias_id);
    Err(needs_core())
}

#[tauri::command]
pub async fn pending_actions(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<Vec<PendingActionDto>, EngineError> {
    let _ = (state, game_id);
    Err(needs_core())
}

#[tauri::command]
pub async fn accept_actions(
    state: State<'_, EngineState>,
    game_id: Uuid,
    ids: Vec<String>,
) -> Result<(), EngineError> {
    let _ = (state, game_id, ids);
    Err(needs_core())
}

#[tauri::command]
pub async fn reject_actions(
    state: State<'_, EngineState>,
    game_id: Uuid,
    ids: Vec<String>,
) -> Result<(), EngineError> {
    let _ = (state, game_id, ids);
    Err(needs_core())
}
