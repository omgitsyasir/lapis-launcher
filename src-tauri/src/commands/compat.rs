//! Game folder probing and save-path suggestions.

use lapis_engine::{EngineError, GameProbe, ProbeTarget, RuleSuggestions, SaveSuggestions};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

/// Probes a game by id (the engine stores and announces it) or an arbitrary folder.
#[tauri::command]
pub async fn probe_game_folder(
    state: State<'_, EngineState>,
    target: ProbeTarget,
) -> Result<GameProbe, EngineError> {
    state.engine()?.probe_game_folder(target).await
}

#[tauri::command]
pub async fn suggest_save_paths(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<SaveSuggestions, EngineError> {
    state.engine()?.suggest_save_paths(game_id).await
}

/// Save, achievement and config rule suggestions for a game. Never stores anything; a source
/// that cannot be reached only adds a warning code.
#[tauri::command]
pub async fn suggest_rules(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<RuleSuggestions, EngineError> {
    state.engine()?.suggestions(game_id).await
}

/// The stored probe of a game; `None` for an unknown game or one never probed.
#[tauri::command]
pub async fn game_probe(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<Option<GameProbe>, EngineError> {
    Ok(state
        .engine()?
        .game(game_id)
        .await?
        .and_then(|game| game.probe))
}

#[cfg(test)]
#[path = "compat_tests.rs"]
mod tests;
