//! Uninstalling a game: the exact plan first, then the same options for real.

use lapis_engine::{EngineError, UninstallPlan, UninstallReport};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;
use crate::uninstall_options::{to_options, UninstallChoice};

#[tauri::command]
pub async fn uninstall_plan(
    state: State<'_, EngineState>,
    game_id: Uuid,
    choice: UninstallChoice,
) -> Result<UninstallPlan, EngineError> {
    state
        .engine()?
        .uninstall_plan(game_id, to_options(&choice))
        .await
}

#[tauri::command]
pub async fn uninstall_game(
    state: State<'_, EngineState>,
    game_id: Uuid,
    choice: UninstallChoice,
) -> Result<UninstallReport, EngineError> {
    state
        .engine()?
        .uninstall_game(game_id, to_options(&choice))
        .await
}
