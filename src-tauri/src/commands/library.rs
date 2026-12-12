//! Games, and starting and stopping them.

use lapis_engine::{EngineError, GameEntity, LaunchRequestDto, LaunchResult};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

#[tauri::command]
pub async fn list_games(state: State<'_, EngineState>) -> Result<Vec<GameEntity>, EngineError> {
    state.engine()?.games().await
}

#[tauri::command]
pub async fn get_game(
    state: State<'_, EngineState>,
    id: Uuid,
) -> Result<Option<GameEntity>, EngineError> {
    state.engine()?.game(id).await
}

#[tauri::command]
pub async fn launch_game(
    state: State<'_, EngineState>,
    request: LaunchRequestDto,
) -> Result<LaunchResult, EngineError> {
    state.engine()?.launch(request).await
}

#[tauri::command]
pub async fn stop_game(state: State<'_, EngineState>, game_id: Uuid) -> Result<(), EngineError> {
    state.engine()?.stop(game_id).await
}
