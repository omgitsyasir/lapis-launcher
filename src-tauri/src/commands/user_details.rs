//! The player's own details of a game, and its media folder.

use lapis_engine::{EngineError, GameEntity, UserDetailsInput};
use tauri::State;
use uuid::Uuid;

use super::editing::shown;
use crate::engine::EngineState;
use crate::library_edit::error;
use crate::open_path;

#[tauri::command]
pub async fn set_user_details(
    state: State<'_, EngineState>,
    game_id: Uuid,
    input: UserDetailsInput,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.set_user_details(game_id, input).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn set_title(
    state: State<'_, EngineState>,
    game_id: Uuid,
    title: String,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.set_title(game_id, title).await?;
    Ok(shown(&state, game))
}

/// Opens the game's folder under the engine's media folder, made if it is not there yet.
#[tauri::command]
pub async fn open_media_folder(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<(), EngineError> {
    state.engine()?;
    let root = state
        .media_root()
        .ok_or_else(|| error("internal", "The engine's media folder is not known."))?;
    let folder = root.join(game_id.to_string());
    std::fs::create_dir_all(&folder)
        .map_err(|_| error("path.openFailed", "The folder could not be made."))?;
    open_path::open_dir(&folder)
}
