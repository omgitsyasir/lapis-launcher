//! Pure filtering, sorting, view-mode, and cover-fallback helpers for the Library view.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use lapis_domain::{ArtworkKind, GameEntity, GameState};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::facts::{Facts, Row};

/// Filter chip selection for the Library toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibraryFilter {
    #[default]
    All,
    Favorites,
    Installed,
    Running,
    Conflicts,
    Hidden,
}

impl LibraryFilter {
    /// All filter chips in toolbar display order.
    pub const ALL: &'static [LibraryFilter] = &[
        Self::All,
        Self::Favorites,
        Self::Installed,
        Self::Running,
        Self::Conflicts,
        Self::Hidden,
    ];

    /// Short display label for the chip.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Favorites => "Favourites",
            Self::Installed => "Installed",
            Self::Running => "Running",
            Self::Conflicts => "Conflicts",
            Self::Hidden => "Hidden",
        }
    }

    /// Stable preference key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Favorites => "favorites",
            Self::Installed => "installed",
            Self::Running => "running",
            Self::Conflicts => "conflicts",
            Self::Hidden => "hidden",
        }
    }

    /// Parses a stored key, falling back to all games.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "favorites" => Self::Favorites,
            "installed" => Self::Installed,
            "running" => Self::Running,
            "conflicts" => Self::Conflicts,
            "hidden" => Self::Hidden,
            _ => Self::All,
        }
    }
}

/// Sort order cycled by the Library sort selector button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySort {
    #[default]
    Title,
    Playtime,
    LastPlayed,
    OnDisk,
    ReleaseDate,
    RecentlyAdded,
    Publisher,
    Rating,
}

impl LibrarySort {
    /// All sort orders in menu display order.
    pub const ALL: &'static [LibrarySort] = &[
        Self::Title,
        Self::Playtime,
        Self::LastPlayed,
        Self::OnDisk,
        Self::ReleaseDate,
        Self::RecentlyAdded,
        Self::Publisher,
        Self::Rating,
    ];

    /// Display label for the sort button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Title => "Title",
            Self::Playtime => "Playtime",
            Self::LastPlayed => "Last played",
            Self::OnDisk => "Size on disk",
            Self::ReleaseDate => "Release date",
            Self::RecentlyAdded => "Recently added",
            Self::Publisher => "Publisher",
            Self::Rating => "Rating",
        }
    }

    /// What each direction means, the natural one first.
    pub fn directions(self) -> [&'static str; 2] {
        match self {
            Self::Title | Self::Publisher => ["A to Z", "Z to A"],
            Self::Playtime => ["Most played first", "Least played first"],
            Self::LastPlayed => ["Latest first", "Longest ago first"],
            Self::OnDisk => ["Largest first", "Smallest first"],
            Self::ReleaseDate | Self::RecentlyAdded => ["Newest first", "Oldest first"],
            Self::Rating => ["Best first", "Lowest first"],
        }
    }

    /// Stable preference key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Playtime => "playtime",
            Self::LastPlayed => "last_played",
            Self::OnDisk => "on_disk",
            Self::ReleaseDate => "release_date",
            Self::RecentlyAdded => "recently_added",
            Self::Publisher => "publisher",
            Self::Rating => "rating",
        }
    }

    /// Parses a stored key, falling back to title order.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "playtime" => Self::Playtime,
            "last_played" => Self::LastPlayed,
            "on_disk" => Self::OnDisk,
            "release_date" => Self::ReleaseDate,
            "recently_added" => Self::RecentlyAdded,
            "publisher" => Self::Publisher,
            "rating" => Self::Rating,
            _ => Self::Title,
        }
    }
}

/// Returns `true` for states with installed game files on this computer.
pub fn is_installed_state(state: GameState) -> bool {
    matches!(
        state,
        GameState::Installed | GameState::Running | GameState::Suspended | GameState::Staged
    )
}

/// Best available review rating normalized to `0..=100`, if the game has one.
pub fn game_rating_score(game: &GameEntity) -> Option<u32> {
    game.metadata
        .ratings
        .iter()
        .filter_map(|rating| {
            rating
                .percent
                .map(u32::from)
                .or_else(|| rating.score.map(|s| if s <= 10 { s * 10 } else { s }))
        })
        .max()
}

/// Presentation layout for the Library content area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryViewMode {
    /// Poster cards with metadata below, scalable via the poster-size slider.
    #[default]
    Grid,
    /// Dense, Steam-style cover wall: art-only tiles with a hover action overlay.
    Steam,
    /// Compact table rows.
    List,
    /// Wide store capsules in a grid. New here: the GPUI app reads it as `Grid`.
    Wide,
}

impl LibraryViewMode {
    /// Stable preference key stored in `ui-prefs.json`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Steam => "steam",
            Self::List => "list",
            Self::Wide => "wide",
        }
    }

    /// Parses a stored preference, falling back to the poster-card grid.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "steam" => Self::Steam,
            "list" => Self::List,
            "wide" => Self::Wide,
            _ => Self::Grid,
        }
    }
}

/// Whether a library filter lets a game through. Hidden games show only under `Hidden`.
pub fn admits(filter: LibraryFilter, row: &Row) -> bool {
    match filter {
        LibraryFilter::All => true,
        LibraryFilter::Favorites => row.favourite,
        LibraryFilter::Installed => is_installed_state(row.facts.state) || row.running,
        LibraryFilter::Running => row.running,
        LibraryFilter::Conflicts => row.conflict,
        LibraryFilter::Hidden => row.facts.hidden,
    }
}

/// Orders two games. `natural` is the way round people expect first: A to Z, most played,
/// newest. Games without a value come last either way, and ties go by title.
pub fn compare(a: &Facts, b: &Facts, sort: LibrarySort, natural: bool) -> Ordering {
    let by_title = || a.sort_key.cmp(&b.sort_key);
    let turned = |order: Ordering| if natural { order } else { order.reverse() };
    // Biggest first is the natural way round for everything that is counted or dated.
    fn first<T: Ord>(a: Option<T>, b: Option<T>, natural: bool) -> Ordering {
        match (a, b) {
            (Some(a), Some(b)) if natural => b.cmp(&a),
            (Some(a), Some(b)) => a.cmp(&b),
            (a, b) => b.is_some().cmp(&a.is_some()),
        }
    }
    let name = |facts: &Facts| facts.publishers.first().map(|p| p.to_lowercase());
    match sort {
        LibrarySort::Title => turned(by_title()),
        LibrarySort::Playtime => first(Some(a.seconds), Some(b.seconds), natural),
        LibrarySort::LastPlayed => first(a.last_played, b.last_played, natural),
        LibrarySort::OnDisk => first(a.size, b.size, natural),
        LibrarySort::ReleaseDate => first(a.released, b.released, natural),
        LibrarySort::RecentlyAdded => first(a.fetched, b.fetched, natural),
        LibrarySort::Publisher => first(name(a), name(b), !natural),
        LibrarySort::Rating => first(a.rating, b.rating, natural),
    }
    .then_with(by_title)
}

/// Resolves the first local artwork file among `kinds` that exists on disk.
pub(super) fn resolve_artwork_path(
    game: &GameEntity,
    media_root: Option<&Path>,
    kinds: &[ArtworkKind],
) -> Option<PathBuf> {
    for kind in kinds {
        let effective = match kind {
            ArtworkKind::Poster => game.effective.cover.as_ref(),
            ArtworkKind::Hero => game.effective.background.as_ref(),
            ArtworkKind::Header => game.effective.header.as_ref(),
            ArtworkKind::Logo => game.effective.logo.as_ref(),
            ArtworkKind::Icon => game.effective.icon.as_ref(),
            _ => None,
        };
        let img = effective.or_else(|| game.artwork.first(*kind));
        let Some(img) = img else {
            continue;
        };
        let Some(rel) = img.local_path.as_deref() else {
            continue;
        };
        if rel.trim().is_empty() {
            continue;
        }
        let candidate = Path::new(rel);
        let full = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else if let Some(root) = media_root {
            root.join(candidate)
        } else {
            candidate.to_path_buf()
        };
        if full.is_file() {
            return Some(full);
        }
    }
    None
}

/// Resolves a game's small square icon artwork on disk (falls back to the poster).
pub fn resolve_game_icon_path(game: &GameEntity, media_root: Option<&Path>) -> Option<PathBuf> {
    resolve_artwork_path(game, media_root, &[ArtworkKind::Icon, ArtworkKind::Poster])
}

/// Builds a 1-2 character uppercase monogram from a game title for fallback cover art.
pub fn game_monogram(title: &str) -> String {
    let mut chars = title
        .split_whitespace()
        .filter_map(|word| word.chars().find(|c| c.is_alphanumeric()))
        .map(|c| c.to_ascii_uppercase());
    match (chars.next(), chars.next()) {
        (Some(a), Some(b)) => format!("{a}{b}"),
        (Some(a), None) => a.to_string(),
        _ => "?".to_string(),
    }
}

/// Deterministic hue (`0.0..1.0`) hashed from a game's UUID for fallback cover gradients.
pub fn cover_hue(id: Uuid) -> f32 {
    let bytes = id.as_bytes();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    ((hash % 360) as f32) / 360.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use lapis_domain::{CanonicalId, GameSyncKind};

    fn sample_game(
        title: &str,
        state: GameState,
        seconds: u64,
        size: Option<u64>,
        developer: &str,
    ) -> GameEntity {
        let slug = title.to_lowercase().replace(' ', "-");
        let cid =
            CanonicalId::parse(&format!("test:{slug}")).unwrap_or_else(|_| CanonicalId::steam(0));
        let mut g = GameEntity::new(cid, title);
        g.state = state;
        g.install_size_bytes = size;
        if !developer.is_empty() {
            g.metadata.developers.push(developer.to_string());
        }
        if seconds > 0 {
            g.playtime.record_session("dev-1", Utc::now(), seconds);
        }
        g
    }

    fn kept(games: &[GameEntity], filter: LibraryFilter) -> Vec<String> {
        let facts: Vec<Facts> = games.iter().map(Facts::of).collect();
        let kept = facts.iter().filter(|f| admits(filter, &Row::plain(f)));
        kept.map(|f| f.title.clone()).collect()
    }

    #[test]
    fn each_filter_lets_its_games_through() {
        let mut torn = sample_game("Celeste", GameState::Installed, 3600, Some(100), "Maddy");
        torn.sync.state = GameSyncKind::Conflict;
        let running = sample_game("Hades", GameState::Running, 7200, Some(500), "Supergiant");
        let absent = sample_game("Hollow Knight", GameState::Catalog, 0, None, "Team Cherry");
        let games = [torn, running, absent];
        assert_eq!(kept(&games, LibraryFilter::All).len(), 3);
        assert_eq!(kept(&games, LibraryFilter::Installed), ["Celeste", "Hades"]);
        assert_eq!(kept(&games, LibraryFilter::Running), ["Hades"]);
        assert_eq!(kept(&games, LibraryFilter::Conflicts), ["Celeste"]);
        assert!(kept(&games, LibraryFilter::Hidden).is_empty());
    }

    #[test]
    fn sorting_turns_round_but_keeps_ties_by_title_and_gaps_last() {
        let sorted = |sort, natural| {
            let games = [
                sample_game("Beta", GameState::Installed, 60, Some(5), ""),
                sample_game("Alpha", GameState::Installed, 60, Some(9), ""),
                sample_game("Gamma", GameState::Installed, 3600, None, ""),
            ];
            let mut facts: Vec<Facts> = games.iter().map(Facts::of).collect();
            facts.sort_by(|a, b| compare(a, b, sort, natural));
            facts.into_iter().map(|f| f.title).collect::<Vec<_>>()
        };
        assert_eq!(sorted(LibrarySort::Title, true), ["Alpha", "Beta", "Gamma"]);
        assert_eq!(
            sorted(LibrarySort::Title, false),
            ["Gamma", "Beta", "Alpha"]
        );
        assert_eq!(
            sorted(LibrarySort::Playtime, true),
            ["Gamma", "Alpha", "Beta"]
        );
        assert_eq!(
            sorted(LibrarySort::Playtime, false),
            ["Alpha", "Beta", "Gamma"]
        );
        assert_eq!(
            sorted(LibrarySort::OnDisk, true),
            ["Alpha", "Beta", "Gamma"]
        );
        assert_eq!(
            sorted(LibrarySort::OnDisk, false),
            ["Beta", "Alpha", "Gamma"]
        );
    }

    #[test]
    fn the_players_sorting_title_decides_the_order() {
        let mut the = sample_game("The Witness", GameState::Installed, 0, None, "");
        the.user.sort_title = Some("Witness".into());
        let zelda = sample_game("Unrailed", GameState::Installed, 0, None, "");
        let order = compare(
            &Facts::of(&the),
            &Facts::of(&zelda),
            LibrarySort::Title,
            true,
        );
        assert_eq!(order, Ordering::Greater);
    }

    #[test]
    fn monogram_and_hue_are_deterministic() {
        assert_eq!(game_monogram("Hollow Knight"), "HK");
        assert_eq!(game_monogram("Hades"), "H");
        assert_eq!(game_monogram("   "), "?");
        let id = Uuid::from_u128(42);
        let h1 = cover_hue(id);
        let h2 = cover_hue(id);
        assert_eq!(h1, h2);
        assert!((0.0..1.0).contains(&h1));
    }

    #[test]
    fn view_mode_preferences_round_trip() {
        for mode in [
            LibraryViewMode::Grid,
            LibraryViewMode::Steam,
            LibraryViewMode::List,
            LibraryViewMode::Wide,
        ] {
            assert_eq!(LibraryViewMode::from_pref(mode.as_str()), mode);
        }
        assert_eq!(LibraryViewMode::from_pref("unknown"), LibraryViewMode::Grid);
        assert_eq!(LibraryViewMode::default(), LibraryViewMode::Grid);
    }
}
