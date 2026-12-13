//! What the detail view shows of a game, drawn from the engine's own data.

use lapis_engine::EngineError;
use tauri::State;

use crate::details_dto::GameDetails;
use crate::details_map::to_details;
use crate::engine::EngineState;

#[tauri::command]
pub async fn game_details(
    state: State<'_, EngineState>,
    canonical_id: String,
) -> Result<Option<GameDetails>, EngineError> {
    let engine = state.engine()?;
    let Some(root) = state.media_root() else {
        return Ok(None);
    };
    let games = engine.games().await?;
    let Some(game) = games
        .iter()
        .find(|game| game.canonical_id.to_string() == canonical_id)
    else {
        return Ok(None);
    };
    let achievements = engine.achievements(game.id).await?;
    Ok(Some(to_details(game, &achievements, &root)))
}
