//! Smart shelves and metadata tag collections for the Library view.

use chrono::{DateTime, Utc};
use lapis_domain::{EffectiveDetails, GameEntity};
use serde::{Deserialize, Serialize};

use super::filter::is_installed_state;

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
            Self::Favorites => "Favorites".to_string(),
            Self::Pinned => "Pinned".to_string(),
            Self::Hidden => "Hidden".to_string(),
            Self::Tag(name) => name.clone(),
        }
    }

    /// Whether `game` belongs on this shelf.
    pub fn matches(&self, game: &GameEntity, pinned: bool, now: DateTime<Utc>) -> bool {
        let details = EffectiveDetails::of(game);
        match self {
            Self::All => true,
            Self::RecentlyPlayed => {
                game.state.is_running()
                    || details.last_played.is_some_and(|played| {
                        now.signed_duration_since(played).num_seconds()
                            <= RECENT_PLAYED_DAYS * 86_400
                    })
            }
            Self::Unplayed => details.playtime_seconds == 0,
            Self::Installed => is_installed_state(game.state),
            Self::Favorites => details.favorite,
            Self::Pinned => pinned,
            Self::Hidden => details.hidden,
            Self::Tag(name) => details
                .tags
                .iter()
                .chain(game.metadata.collections.iter())
                .any(|tag| tag.eq_ignore_ascii_case(name)),
        }
    }
}

/// Collects distinct metadata tags + collections across the library as tag shelves.
pub fn collect_tag_shelves(games: &[GameEntity]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for game in games {
        let details = EffectiveDetails::of(game);
        for tag in details.tags.iter().chain(game.metadata.collections.iter()) {
            let trimmed = tag.trim();
            if !trimmed.is_empty()
                && !names
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(trimmed))
            {
                names.push(trimmed.to_string());
            }
        }
    }
    names.sort_by_key(|name| name.to_lowercase());
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use lapis_domain::{CanonicalId, GameState};

    fn sample(title: &str, state: GameState) -> GameEntity {
        let mut g = GameEntity::new(CanonicalId::steam(0), title);
        g.state = state;
        g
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

        assert!(SmartShelf::All.matches(&fresh, false, now));
        assert!(SmartShelf::RecentlyPlayed.matches(&fresh, false, now));
        assert!(!SmartShelf::RecentlyPlayed.matches(&never, false, now));
        assert!(SmartShelf::Unplayed.matches(&never, false, now));
        assert!(!SmartShelf::Unplayed.matches(&fresh, false, now));
        assert!(SmartShelf::Installed.matches(&fresh, false, now));
        assert!(SmartShelf::Favorites.matches(&hidden, false, now));
        assert!(SmartShelf::Hidden.matches(&hidden, false, now));
        assert!(SmartShelf::Pinned.matches(&never, true, now));
        assert!(!SmartShelf::Pinned.matches(&never, false, now));
        assert!(SmartShelf::Tag("rpg".into()).matches(&fresh, false, now));
        assert!(SmartShelf::Tag("backlog".into()).matches(&never, false, now));
        assert!(!SmartShelf::Tag("rpg".into()).matches(&never, false, now));
    }

    #[test]
    fn recently_played_shelf_ignores_old_sessions() {
        let now = Utc::now();
        let mut old = sample("Old", GameState::Catalog);
        old.playtime
            .record_session("d", now - Duration::days(RECENT_PLAYED_DAYS + 5), 600);
        assert!(!SmartShelf::RecentlyPlayed.matches(&old, false, now));
        old.state = GameState::Running;
        assert!(SmartShelf::RecentlyPlayed.matches(&old, false, now));
    }

    #[test]
    fn tag_shelves_are_deduped_and_sorted() {
        let mut a = sample("A", GameState::Installed);
        a.metadata.tags = vec!["Roguelike".into(), "Indie".into()];
        let mut b = sample("B", GameState::Installed);
        b.metadata.collections = vec!["indie".into(), "Backlog".into()];
        assert_eq!(
            collect_tag_shelves(&[a, b]),
            vec![
                "Backlog".to_string(),
                "Indie".to_string(),
                "Roguelike".to_string()
            ]
        );
    }
}
