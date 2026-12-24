//! What filters, sorting and search ask of a game, worked out once when the library arrives.

use chrono::{DateTime, NaiveDate, Utc};
use lapis_domain::{EffectiveDetails, GameEntity, GameState, GameSyncKind};
use uuid::Uuid;

use super::filter::game_rating_score;

#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// `None` for a game the engine has no record of (the demo games).
    pub id: Option<Uuid>,
    pub title: String,
    /// What the title sorts by, in lower case.
    pub sort_key: String,
    /// The player's own sorting title, when it differs from the title.
    pub sort_title: Option<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub genres: Vec<String>,
    /// Tags and collections together.
    pub tags: Vec<String>,
    pub platforms: Vec<String>,
    pub state: GameState,
    pub sync: GameSyncKind,
    pub hidden: bool,
    pub favourite: bool,
    pub seconds: u64,
    pub last_played: Option<DateTime<Utc>>,
    pub released: Option<NaiveDate>,
    /// When its details were last fetched: the nearest the record has to "added".
    pub fetched: Option<DateTime<Utc>>,
    pub size: Option<u64>,
    pub rating: Option<u32>,
    /// A Lapis server offers it. Other download sources are not counted.
    pub on_server: bool,
}

impl Facts {
    pub fn of(game: &GameEntity) -> Facts {
        let details = EffectiveDetails::of(game);
        let mut tags = details.tags;
        for name in &game.metadata.collections {
            if !tags.iter().any(|t| t.eq_ignore_ascii_case(name)) {
                tags.push(name.clone());
            }
        }
        let sort_title = Some(details.sort_title)
            .filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case(&game.title));
        Facts {
            id: Some(game.id),
            sort_key: sort_title.as_ref().unwrap_or(&game.title).to_lowercase(),
            sort_title,
            title: game.title.clone(),
            developers: details.developers,
            publishers: details.publishers,
            genres: details.genres,
            tags,
            platforms: game.metadata.platforms.clone(),
            state: game.state,
            sync: game.sync.state,
            hidden: details.hidden,
            favourite: details.favorite,
            seconds: details.playtime_seconds,
            last_played: details.last_played,
            released: details.released_on,
            fetched: game.metadata.fetched_on,
            size: game.install_size_bytes,
            rating: game_rating_score(game),
            on_server: game
                .sources
                .iter()
                .any(|s| s.kind == lapis_domain::GameSourceKind::Server),
        }
    }
}

/// A game with what the launcher knows about it beside its record.
#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub facts: &'a Facts,
    pub running: bool,
    pub conflict: bool,
    pub pinned: bool,
    pub favourite: bool,
}

impl<'a> Row<'a> {
    #[cfg(test)]
    pub fn plain(facts: &'a Facts) -> Row<'a> {
        Row {
            running: facts.state.is_running(),
            conflict: facts.sync == GameSyncKind::Conflict,
            pinned: false,
            favourite: facts.favourite,
            facts,
        }
    }
}
