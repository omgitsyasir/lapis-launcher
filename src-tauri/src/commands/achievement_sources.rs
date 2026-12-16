//! Where a game's achievement files are: the rules, the formats to pick from, a dry run.

use lapis_engine::{
    AchievementFormatDto, AchievementSource, AchievementSourceTest, EngineError, GameEntity,
};
use tauri::State;
use uuid::Uuid;

use super::editing::shown;
use crate::engine::EngineState;

#[tauri::command]
pub async fn set_achievement_sources(
    state: State<'_, EngineState>,
    game_id: Uuid,
    rules: Vec<AchievementSource>,
) -> Result<GameEntity, EngineError> {
    let game = state
        .engine()?
        .set_achievement_sources(game_id, rules)
        .await?;
    Ok(shown(&state, game))
}

#[tauri::command]
pub async fn achievement_formats(
    state: State<'_, EngineState>,
) -> Result<Vec<AchievementFormatDto>, EngineError> {
    Ok(state.engine()?.achievement_formats())
}

#[tauri::command]
pub async fn test_achievement_source(
    state: State<'_, EngineState>,
    game_id: Uuid,
    rule: AchievementSource,
) -> Result<AchievementSourceTest, EngineError> {
    state.engine()?.test_achievement_source(game_id, rule).await
}
