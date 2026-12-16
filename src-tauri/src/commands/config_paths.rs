//! Where a game's config files are: the rules and a dry run of one rule.

use lapis_domain::ConfigPathRule;
use lapis_engine::{ConfigPathTest, EngineError, GameEntity};
use tauri::State;
use uuid::Uuid;

use super::editing::shown;
use crate::engine::EngineState;

#[tauri::command]
pub async fn set_config_paths(
    state: State<'_, EngineState>,
    game_id: Uuid,
    rules: Vec<ConfigPathRule>,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.set_config_paths(game_id, rules).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn test_config_path(
    state: State<'_, EngineState>,
    game_id: Uuid,
    rule: ConfigPathRule,
) -> Result<ConfigPathTest, EngineError> {
    state.engine()?.test_config_path(game_id, rule).await
}

#[cfg(test)]
#[path = "config_paths_tests.rs"]
mod tests;
