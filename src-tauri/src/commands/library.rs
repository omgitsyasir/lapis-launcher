//! Games, and starting and stopping them.

use lapis_engine::{EngineError, GameEntity, LaunchRequestDto, LaunchResult};
use tauri::State;
use uuid::Uuid;

use super::run_attributes::launch_attributes;
use crate::artwork_paths::absolutize;
use crate::emulator_build;
use crate::engine::EngineState;

#[tauri::command]
pub async fn list_games(state: State<'_, EngineState>) -> Result<Vec<GameEntity>, EngineError> {
    let mut games = state.engine()?.games().await?;
    if let Some(root) = state.media_root() {
        games.iter_mut().for_each(|game| absolutize(game, &root));
    }
    Ok(games)
}

#[tauri::command]
pub async fn get_game(
    state: State<'_, EngineState>,
    id: Uuid,
) -> Result<Option<GameEntity>, EngineError> {
    let mut game = state.engine()?.game(id).await?;
    if let (Some(game), Some(root)) = (game.as_mut(), state.media_root()) {
        absolutize(game, &root);
    }
    Ok(game)
}

#[tauri::command]
pub async fn launch_game(
    state: State<'_, EngineState>,
    mut request: LaunchRequestDto,
) -> Result<LaunchResult, EngineError> {
    request.attributes = launch_attributes(request.attributes);
    let engine = state.engine()?;
    // Only to drop a prepare pack's stale files once, or to refuse a bound pack too old to
    // prepare its own settings (`emulator.packageTooOld`).
    emulator_build::refresh(engine, request.game_id).await?;
    engine.launch(request).await
}

#[tauri::command]
pub async fn stop_game(state: State<'_, EngineState>, game_id: Uuid) -> Result<(), EngineError> {
    state.engine()?.stop(game_id).await
}
