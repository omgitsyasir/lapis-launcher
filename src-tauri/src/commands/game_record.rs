//! A game's record: adding a catalogue game, its id, and its install folder.

use std::path::PathBuf;

use lapis_engine::{EngineError, GameEntity};
use tauri::State;
use uuid::Uuid;

use super::editing::shown;
use crate::engine::EngineState;

#[tauri::command]
pub async fn add_catalog_game(
    state: State<'_, EngineState>,
    canonical_id: String,
    title: String,
) -> Result<GameEntity, EngineError> {
    let game = state
        .engine()?
        .add_catalog_game(canonical_id, title)
        .await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn relink_game(
    state: State<'_, EngineState>,
    game_id: Uuid,
    canonical_id: String,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.relink_game(game_id, canonical_id).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn set_install_dir(
    state: State<'_, EngineState>,
    game_id: Uuid,
    path: Option<PathBuf>,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.set_install_dir(game_id, path).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn recalculate_install_size(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<u64, EngineError> {
    state.engine()?.recalculate_install_size(game_id).await
}
