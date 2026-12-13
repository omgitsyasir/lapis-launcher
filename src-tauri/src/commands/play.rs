//! Suspending and resuming a running game, and what the window may offer for it.
//!
//! There is no global hotkey: v0.1.0 of the engine leaves grabbing one to the host, and this
//! launcher does not. Suspend and resume are buttons on the game page.

use lapis_engine::EngineError;
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;
use crate::library_edit::error;
use crate::play_info::{self, PlayInfo};

#[tauri::command]
pub async fn suspend_game(state: State<'_, EngineState>, game_id: Uuid) -> Result<(), EngineError> {
    state.engine()?.suspend_game(game_id).await
}

#[tauri::command]
pub async fn resume_game(state: State<'_, EngineState>, game_id: Uuid) -> Result<(), EngineError> {
    state.engine()?.resume_game(game_id).await
}

#[tauri::command]
pub async fn play_info(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<PlayInfo, EngineError> {
    let game = state
        .engine()?
        .game(game_id)
        .await?
        .ok_or_else(|| error("game.notFound", "No such game."))?;
    Ok(play_info::play_info(&game))
}
