//! Smart shelves and metadata tag collections for the Library view.

use std::cmp::Reverse;
use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::facts::{Facts, Row};
use super::filter::{LibraryFilter, admits};

/// Days a game counts as "recently played" for the smart shelf.
pub const RECENT_PLAYED_DAYS: i64 = 30;

/// A smart shelf or metadata tag collection used to narrow the Library.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmartShelf {
    #[default]
    All,
    RecentlyPlayed,
    Unplayed,
    Installed,
    Favorites,
    Pinned,
    Hidden,
    Tag(String),
}

impl SmartShelf {
    /// Built-in smart shelves in display order.
    pub const BUILTIN: &'static [SmartShelf] = &[
        Self::All,
        Self::RecentlyPlayed,
        Self::Unplayed,
        Self::Installed,
        Self::Favorites,
        Self::Pinned,
        Self::Hidden,
    ];

    /// Human-readable shelf name.
    pub fn label(&self) -> String {
        match self {
            Self::All => "All games".to_string(),
            Self::RecentlyPlayed => "Recently played".to_string(),
            Self::Unplayed => "Unplayed".to_string(),
            Self::Installed => "Installed".to_string(),
            Self::Favorites => "Favourites".to_string(),
            Self::Pinned => "Pinned".to_string(),
            Self::Hidden => "Hidden".to_string(),
            Self::Tag(name) => name.clone(),
        }
    }

    /// Whether a game belongs on the shelf.
    pub fn matches(&self, row: &Row, now: DateTime<Utc>) -> bool {
        let facts = row.facts;
        match self {
            Self::All => true,
            Self::RecentlyPlayed => {
                let recent = |played| now.signed_duration_since(played).num_days();
                row.running
                    || facts
                        .last_played
                        .is_some_and(|p| recent(p) < RECENT_PLAYED_DAYS)
            }
            Self::Unplayed => facts.seconds == 0,
            Self::Installed => admits(LibraryFilter::Installed, row),
            Self::Favorites => row.favourite,
            Self::Pinned => row.pinned,
            Self::Hidden => facts.hidden,
            Self::Tag(name) => facts.tags.iter().any(|t| t.eq_ignore_ascii_case(name)),
        }
    }
}

/// Every tag with how many games carry it, the commonest first and then by name.
pub fn collect_tag_shelves<'a>(games: impl Iterator<Item = &'a Facts>) -> Vec<(String, usize)> {
    let mut found: HashMap<String, (String, usize)> = HashMap::new();
    for tag in games.flat_map(|facts| &facts.tags) {
        let tag = tag.trim();
        if !tag.is_empty() {
            found
                .entry(tag.to_lowercase())
                .or_insert_with(|| (tag.to_string(), 0))
                .1 += 1;
        }
    }
    let mut shelves: Vec<(String, usize)> = found.into_values().collect();
    shelves.sort_by_cached_key(|(name, count)| (Reverse(*count), name.to_lowercase()));
    shelves
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use lapis_domain::{CanonicalId, GameEntity, GameState};

    fn sample(title: &str, state: GameState) -> GameEntity {
        let mut g = GameEntity::new(CanonicalId::steam(0), title);
        g.state = state;
        g
    }

    fn on(shelf: SmartShelf, game: &GameEntity, pinned: bool, now: DateTime<Utc>) -> bool {
        let facts = Facts::of(game);
        let row = Row {
            pinned,
            ..Row::plain(&facts)
        };
        shelf.matches(&row, now)
    }

    #[test]
    fn builtin_shelves_match_expected_games() {
        let now = Utc::now();
        let fresh = sample("Fresh", GameState::Installed);
        let mut fresh = fresh;
        fresh
            .playtime
            .record_session("d", now - Duration::days(2), 600);
        fresh.metadata.tags = vec!["RPG".into()];
        let mut never = sample("Never", GameState::Catalog);
        never.metadata.collections = vec!["Backlog".into()];
        let mut hidden = sample("Hidden", GameState::Installed);
        hidden.user.hidden = true;
        hidden.user.favorite = true;

        assert!(on(SmartShelf::All, &fresh, false, now));
        assert!(on(SmartShelf::RecentlyPlayed, &fresh, false, now));
        assert!(!on(SmartShelf::RecentlyPlayed, &never, false, now));
        assert!(on(SmartShelf::Unplayed, &never, false, now));
        assert!(!on(SmartShelf::Unplayed, &fresh, false, now));
        assert!(on(SmartShelf::Installed, &fresh, false, now));
        assert!(on(SmartShelf::Favorites, &hidden, false, now));
        assert!(on(SmartShelf::Hidden, &hidden, false, now));
        assert!(on(SmartShelf::Pinned, &never, true, now));
        assert!(!on(SmartShelf::Pinned, &never, false, now));
        assert!(on(SmartShelf::Tag("rpg".into()), &fresh, false, now));
        assert!(on(SmartShelf::Tag("backlog".into()), &never, false, now));
        assert!(!on(SmartShelf::Tag("rpg".into()), &never, false, now));
    }

    #[test]
    fn recently_played_shelf_ignores_old_sessions() {
        let now = Utc::now();
        let mut old = sample("Old", GameState::Catalog);
        old.playtime
            .record_session("d", now - Duration::days(RECENT_PLAYED_DAYS + 5), 600);
        assert!(!on(SmartShelf::RecentlyPlayed, &old, false, now));
        old.state = GameState::Running;
        assert!(on(SmartShelf::RecentlyPlayed, &old, false, now));
    }

    #[test]
    fn tag_shelves_are_counted_and_the_commonest_first() {
        let mut a = sample("A", GameState::Installed);
        a.metadata.tags = vec!["Roguelike".into(), "Indie".into()];
        let mut b = sample("B", GameState::Installed);
        b.metadata.collections = vec!["indie".into(), "Backlog".into()];
        assert_eq!(
            collect_tag_shelves([Facts::of(&a), Facts::of(&b)].iter()),
            [
                ("Indie".into(), 2),
                ("Backlog".into(), 1),
                ("Roguelike".into(), 1)
            ]
        );
    }
}
