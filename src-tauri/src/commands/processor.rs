//! The executable processor: its tools, per-game settings and cache.

use lapis_engine::{
    EngineError, GameEntity, GameProcessorConfig, ProcessorRecord, ProcessorSettings,
    ProcessorStatus,
};
use tauri::State;
use uuid::Uuid;

use super::editing::shown;
use crate::engine::EngineState;

#[tauri::command]
pub async fn processor_settings(
    state: State<'_, EngineState>,
) -> Result<ProcessorSettings, EngineError> {
    state.engine()?.processor_settings().await
}

#[tauri::command]
pub async fn set_processor_settings(
    state: State<'_, EngineState>,
    settings: ProcessorSettings,
) -> Result<(), EngineError> {
    state.engine()?.set_processor_settings(settings).await
}

#[tauri::command]
pub async fn set_game_processor(
    state: State<'_, EngineState>,
    game_id: Uuid,
    config: GameProcessorConfig,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.set_game_processor(game_id, config).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn rerun_processor(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<ProcessorRecord, EngineError> {
    state.engine()?.rerun_processor(game_id).await
}

#[tauri::command]
pub async fn clear_processor_cache(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.clear_processor_cache(game_id).await?;
    Ok(shown(&state, game))
}

/// The processor's status for a game; `None` for an unknown game.
#[tauri::command]
pub async fn processor_status(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<Option<ProcessorStatus>, EngineError> {
    Ok(state
        .engine()?
        .game(game_id)
        .await?
        .map(|game| game.processor.status))
}
