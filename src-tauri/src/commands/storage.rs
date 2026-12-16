//! Data & storage: how much space Lapis uses, and the three clean-up actions.

use lapis_engine::{EngineError, StorageUsage};
use tauri::State;

use crate::engine::EngineState;

/// Sizes per category; `refresh` walks again instead of answering from the last walk.
#[tauri::command]
pub async fn storage_usage(
    state: State<'_, EngineState>,
    refresh: bool,
) -> Result<StorageUsage, EngineError> {
    state.engine()?.storage_usage(refresh).await
}

/// Empties the image and web cache; resolves to the bytes freed.
#[tauri::command]
pub async fn clear_media_cache(state: State<'_, EngineState>) -> Result<u64, EngineError> {
    state.engine()?.clear_media_cache().await
}

/// Deletes snapshot data no save needs any more (nothing from the last 24 hours); resolves to
/// the bytes freed.
#[tauri::command]
pub async fn prune_snapshots(state: State<'_, EngineState>) -> Result<u64, EngineError> {
    state.engine()?.prune_snapshots().await
}

/// Removes the finished, failed and cancelled transfers; resolves to how many went.
#[tauri::command]
pub async fn remove_finished_transfers(state: State<'_, EngineState>) -> Result<u32, EngineError> {
    state.engine()?.remove_finished_transfers().await
}
