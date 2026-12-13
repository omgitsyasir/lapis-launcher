//! Asking a metadata provider about one game.

use lapis_engine::{EngineError, RefreshResult};
use tauri::State;
use uuid::Uuid;

use crate::artwork_paths::absolutize;
use crate::engine::EngineState;
use crate::library_edit;

#[tauri::command]
pub async fn refresh_metadata(
    state: State<'_, EngineState>,
    game_id: Uuid,
    replace: bool,
) -> Result<RefreshResult, EngineError> {
    let mut result = library_edit::refresh(state.engine()?, game_id, replace).await?;
    if let Some(root) = state.media_root() {
        absolutize(&mut result.game, &root);
    }
    Ok(result)
}

#[tauri::command]
pub async fn cancel_metadata_refresh(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<bool, EngineError> {
    library_edit::cancel_refresh(state.engine()?, game_id).await
}
