//! The achievements of the made-up library, which has no database to read.

use std::path::PathBuf;

use lapis_engine::EngineError;
use lapis_launcher_core::Backend;

use super::{Achievement, Records, icon, sort};
use crate::state::State;

pub fn read(s: &mut State, game: String, take: fn(&mut State, Records)) {
    let entity = s.games.iter().find(|g| g.id == game);
    let entity = entity.and_then(|g| uuid::Uuid::parse_str(g.record()).ok());
    let Some(entity) = entity else { return };
    s.ask(
        move |backend| async move { load(backend, entity, game).await },
        move |s, answer| {
            if let Ok(records) = answer {
                take(s, records);
            }
        },
    );
}

/// In the player's own time, as the database's dates are.
fn local(at: &str) -> String {
    let parsed = chrono::DateTime::parse_from_rfc3339(at);
    parsed.map_or_else(
        |_| at.into(),
        |at| {
            let at = at.with_timezone(&chrono::Local);
            at.format("%Y-%m-%d  %H:%M").to_string()
        },
    )
}

async fn load(backend: Backend, id: uuid::Uuid, game: String) -> Result<Records, EngineError> {
    let mut records = Records::of(&game);
    let Some(entity) = backend.get_game(id).await? else {
        return Ok(records);
    };
    let details = backend
        .game_details(entity.canonical_id.to_string())
        .await?;
    let found = details.map(|d| d.achievements).unwrap_or_default();
    records.achievements = found
        .into_iter()
        .map(|a| {
            let shown = if a.unlocked { a.icon } else { a.icon_gray };
            Achievement {
                name: a.name,
                description: a.description.unwrap_or_default(),
                hidden: a.hidden,
                rarity: a.percent.map(|p| p as f32),
                icon: icon(shown.map(PathBuf::from).as_deref()),
                unlocked: a.unlocked,
                unlocked_at: a.unlocked_at.as_deref().map(local),
                steps: None,
            }
        })
        .collect();
    sort(&mut records.achievements);
    Ok(records)
}
