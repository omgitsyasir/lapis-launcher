//! Per-game settings of an extension (Edit Game > Discord): the keys a game sets itself.

use lapis_engine::EngineError;
use serde_json::{Map, Value};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

/// The keys the game sets itself; any other key inherits the extension's own config.
#[tauri::command]
pub async fn game_extension_settings(
    state: State<'_, EngineState>,
    game_id: Uuid,
    extension_id: String,
) -> Result<Map<String, Value>, EngineError> {
    state
        .engine()?
        .game_extension_settings(game_id, &extension_id)
        .await
}

/// Replaces the whole set (`{}` inherits everything); resolves to what is stored.
#[tauri::command]
pub async fn set_game_extension_settings(
    state: State<'_, EngineState>,
    game_id: Uuid,
    extension_id: String,
    values: Map<String, Value>,
) -> Result<Map<String, Value>, EngineError> {
    state
        .engine()?
        .set_game_extension_settings(game_id, &extension_id, values)
        .await
}

/// The game's keys laid over the extension's own config.
#[tauri::command]
pub async fn effective_game_extension_settings(
    state: State<'_, EngineState>,
    game_id: Uuid,
    extension_id: String,
) -> Result<Map<String, Value>, EngineError> {
    state
        .engine()?
        .effective_game_extension_settings(game_id, &extension_id)
        .await
}
