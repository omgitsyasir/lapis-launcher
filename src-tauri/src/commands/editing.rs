//! Adding a local game and editing its launch actions and save rules.

use lapis_engine::{EngineError, GameEntity, LaunchAction, SavePathRule};
use tauri::State;
use uuid::Uuid;

use crate::artwork_paths::absolutize;
use crate::engine::EngineState;
use crate::library_edit::{self, AddGameInput};

pub(crate) fn shown(state: &EngineState, mut game: GameEntity) -> GameEntity {
    if let Some(root) = state.media_root() {
        absolutize(&mut game, &root);
    }
    game
}

#[tauri::command]
pub async fn add_local_game(
    state: State<'_, EngineState>,
    input: AddGameInput,
) -> Result<GameEntity, EngineError> {
    let game = library_edit::add_local(state.engine()?, input).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn set_game_actions(
    state: State<'_, EngineState>,
    game_id: Uuid,
    actions: Vec<LaunchAction>,
) -> Result<GameEntity, EngineError> {
    let game = library_edit::set_actions(state.engine()?, game_id, actions).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn set_game_save_paths(
    state: State<'_, EngineState>,
    game_id: Uuid,
    rules: Vec<SavePathRule>,
) -> Result<GameEntity, EngineError> {
    let game = library_edit::set_save_paths(state.engine()?, game_id, rules).await?;
    Ok(shown(&state, game))
}
