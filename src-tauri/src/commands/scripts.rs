//! Launch scripts: the global settings, a game's own hooks, and trying one out.

use lapis_engine::{
    EngineError, GameEntity, GameScripts, Hook, ScriptHook, ScriptReport, ScriptsSettings,
};
use tauri::State;
use uuid::Uuid;

use super::editing::shown;
use crate::engine::EngineState;

#[tauri::command]
pub async fn scripts_settings(
    state: State<'_, EngineState>,
) -> Result<ScriptsSettings, EngineError> {
    state.engine()?.scripts_settings().await
}

#[tauri::command]
pub async fn set_scripts_settings(
    state: State<'_, EngineState>,
    settings: ScriptsSettings,
) -> Result<(), EngineError> {
    state.engine()?.set_scripts_settings(settings).await
}

#[tauri::command]
pub async fn set_game_scripts(
    state: State<'_, EngineState>,
    game_id: Uuid,
    scripts: GameScripts,
) -> Result<GameEntity, EngineError> {
    let game = state.engine()?.set_game_scripts(game_id, scripts).await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn test_script(
    state: State<'_, EngineState>,
    game_id: Option<Uuid>,
    hook: Hook,
    script: ScriptHook,
) -> Result<ScriptReport, EngineError> {
    state.engine()?.test_script(game_id, hook, script).await
}
