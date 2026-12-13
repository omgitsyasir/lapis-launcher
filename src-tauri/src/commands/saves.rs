//! Save snapshots and their history.

use lapis_engine::{
    EngineError, LaunchRequestDto, RestoreResult, SaveLineageEntry, SnapshotResult,
};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

#[tauri::command]
pub async fn snapshot_saves(
    state: State<'_, EngineState>,
    request: LaunchRequestDto,
) -> Result<SnapshotResult, EngineError> {
    state.engine()?.snapshot_saves(request).await
}

#[tauri::command]
pub async fn restore_saves(
    state: State<'_, EngineState>,
    request: LaunchRequestDto,
    save_id: String,
) -> Result<RestoreResult, EngineError> {
    state.engine()?.restore_saves(request, &save_id).await
}

#[tauri::command]
pub async fn save_history(
    state: State<'_, EngineState>,
    game_id: Uuid,
    limit: u32,
) -> Result<Vec<SaveLineageEntry>, EngineError> {
    state.engine()?.save_history(game_id, limit).await
}

/// The newest entries of every game, most recently recorded first.
#[tauri::command]
pub async fn list_saves(
    state: State<'_, EngineState>,
    limit_per_game: u32,
) -> Result<Vec<SaveLineageEntry>, EngineError> {
    let engine = state.engine()?;
    let mut entries = Vec::new();
    for game in engine.games().await? {
        entries.extend(engine.save_history(game.id, limit_per_game).await?);
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.recorded_at));
    Ok(entries)
}
