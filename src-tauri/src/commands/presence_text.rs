//! The texts of a game's status line (Steam `#token` names), for Settings > Discord's preview.
//! A thin wrapper: the strings are untrusted display text and are never logged.

use lapis_engine::{EngineError, PresenceTextDto};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

/// The token texts of `game_id` in `language` (a BCP 47 tag), from the first metadata
/// provider of the game that has any; `None` when none does.
#[tauri::command]
pub async fn presence_text(
    state: State<'_, EngineState>,
    game_id: Uuid,
    language: String,
) -> Result<Option<PresenceTextDto>, EngineError> {
    state.engine()?.presence_text(game_id, &language).await
}
