//! Pure filtering, sorting, view-mode, and cover-fallback helpers for the Library view.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use lapis_domain::{ArtworkKind, EffectiveDetails, GameEntity, GameState, GameSyncKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::query::LibraryQuery;
use super::search::{SearchScope, score_game};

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
            Self::Favorites => "Favorites",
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
            Self::LastPlayed => "Last Played",
            Self::OnDisk => "On Disk",
            Self::ReleaseDate => "Release Date",
            Self::RecentlyAdded => "Recently Added",
            Self::Publisher => "Publisher",
            Self::Rating => "Rating",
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
}

impl LibraryViewMode {
    /// Stable preference key stored in `ui-prefs.json`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Steam => "steam",
            Self::List => "list",
        }
    }

    /// Parses a stored preference, falling back to the poster-card grid.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "steam" => Self::Steam,
            "list" => Self::List,
            _ => Self::Grid,
        }
    }
}

/// Returns `true` when the game has an active conflict either in sync state or conflict list.
pub fn game_has_conflict(game: &GameEntity, conflict_game_ids: &HashSet<Uuid>) -> bool {
    game.sync.state == GameSyncKind::Conflict || conflict_game_ids.contains(&game.id)
}

/// Filters and sorts games according to the active chip, search query, and sort order.
#[allow(dead_code)]
pub fn filter_and_sort_games<'a>(
    games: &'a [GameEntity],
    conflict_game_ids: &HashSet<Uuid>,
    filter: LibraryFilter,
    sort: LibrarySort,
    query: &str,
) -> Vec<&'a GameEntity> {
    filter_and_sort_games_scoped(
        games,
        conflict_game_ids,
        filter,
        sort,
        query,
        SearchScope::All,
        &LibraryQuery::default(),
        filter == LibraryFilter::Hidden,
    )
}

/// Full library filter: chip, fuzzy search scope, advanced query, hidden inclusion, and sort.
#[allow(clippy::too_many_arguments)]
pub fn filter_and_sort_games_scoped<'a>(
    games: &'a [GameEntity],
    conflict_game_ids: &HashSet<Uuid>,
    filter: LibraryFilter,
    sort: LibrarySort,
    query: &str,
    scope: SearchScope,
    advanced: &LibraryQuery,
    include_hidden: bool,
) -> Vec<&'a GameEntity> {
    let trimmed = query.trim();
    let mut out: Vec<&'a GameEntity> = games
        .iter()
        .filter(|g| {
            let details = EffectiveDetails::of(g);
            if !include_hidden && details.hidden {
                return false;
            }
            match filter {
                LibraryFilter::All => true,
                LibraryFilter::Favorites => details.favorite,
                LibraryFilter::Installed => is_installed_state(g.state),
                LibraryFilter::Running => g.state.is_running(),
                LibraryFilter::Conflicts => game_has_conflict(g, conflict_game_ids),
                LibraryFilter::Hidden => details.hidden,
            }
        })
        .filter(|g| advanced.matches(g, conflict_game_ids))
        .filter(|g| trimmed.is_empty() || score_game(g, trimmed, scope).is_some())
        .collect();

    out.sort_by(|a, b| compare_games(a, b, sort));
    out
}

fn compare_games(a: &GameEntity, b: &GameEntity, sort: LibrarySort) -> Ordering {
    let by_title = || a.title.to_lowercase().cmp(&b.title.to_lowercase());
    match sort {
        LibrarySort::Title => by_title(),
        LibrarySort::Playtime => b
            .playtime
            .total_seconds()
            .cmp(&a.playtime.total_seconds())
            .then_with(by_title),
        LibrarySort::LastPlayed => b
            .playtime
            .last_played()
            .cmp(&a.playtime.last_played())
            .then_with(by_title),
        LibrarySort::OnDisk => b
            .install_size_bytes
            .unwrap_or(0)
            .cmp(&a.install_size_bytes.unwrap_or(0))
            .then_with(by_title),
        LibrarySort::ReleaseDate => b
            .metadata
            .released_on
            .cmp(&a.metadata.released_on)
            .then_with(by_title),
        LibrarySort::RecentlyAdded => b
            .metadata
            .fetched_on
            .cmp(&a.metadata.fetched_on)
            .then_with(by_title),
        LibrarySort::Publisher => {
            let publisher = |g: &GameEntity| {
                EffectiveDetails::of(g)
                    .publishers
                    .first()
                    .map(|s| s.to_lowercase())
                    .unwrap_or_default()
            };
            publisher(a).cmp(&publisher(b)).then_with(by_title)
        }
        LibrarySort::Rating => game_rating_score(b)
            .unwrap_or(0)
            .cmp(&game_rating_score(a).unwrap_or(0))
            .then_with(by_title),
    }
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

/// Resolves a local poster image path on disk, falling back to `Header` if no poster exists.
pub fn resolve_cover_path(game: &GameEntity, media_root: Option<&Path>) -> Option<PathBuf> {
    resolve_artwork_path(
        game,
        media_root,
        &[ArtworkKind::Poster, ArtworkKind::Header],
    )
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
    use chrono::{Duration, Utc};
    use lapis_domain::CanonicalId;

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

    #[test]
    fn filters_by_chip_and_query() {
        let mut g_conflict = sample_game("Celeste", GameState::Installed, 3600, Some(100), "Maddy");
        g_conflict.sync.state = GameSyncKind::Conflict;
        let g_running = sample_game("Hades", GameState::Running, 7200, Some(500), "Supergiant");
        let g_catalog = sample_game("Hollow Knight", GameState::Catalog, 0, None, "Team Cherry");
        let games = vec![g_conflict.clone(), g_running.clone(), g_catalog];
        let conflicts = HashSet::new();

        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::All,
                LibrarySort::Title,
                ""
            )
            .len(),
            3
        );
        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::Installed,
                LibrarySort::Title,
                ""
            )
            .len(),
            2
        );
        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::Running,
                LibrarySort::Title,
                ""
            )[0]
            .title,
            "Hades"
        );
        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::Conflicts,
                LibrarySort::Title,
                ""
            )[0]
            .title,
            "Celeste"
        );
        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::All,
                LibrarySort::Title,
                "supergiant"
            )[0]
            .title,
            "Hades"
        );
    }

    #[test]
    fn sorts_by_playtime_last_played_and_size() {
        let now = Utc::now();
        let mut a = sample_game("Alpha", GameState::Installed, 600, Some(2_000), "");
        let mut b = sample_game("Beta", GameState::Installed, 3600, Some(500), "");
        a.playtime.devices.clear();
        b.playtime.devices.clear();
        a.playtime
            .record_session("d1", now - Duration::hours(1), 600);
        b.playtime
            .record_session("d1", now - Duration::days(2), 3600);
        let games = vec![a, b];
        let conflicts = HashSet::new();

        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::All,
                LibrarySort::Playtime,
                ""
            )[0]
            .title,
            "Beta"
        );
        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::All,
                LibrarySort::LastPlayed,
                ""
            )[0]
            .title,
            "Alpha"
        );
        assert_eq!(
            filter_and_sort_games(
                &games,
                &conflicts,
                LibraryFilter::All,
                LibrarySort::OnDisk,
                ""
            )[0]
            .title,
            "Alpha"
        );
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
        ] {
            assert_eq!(LibraryViewMode::from_pref(mode.as_str()), mode);
        }
        assert_eq!(LibraryViewMode::from_pref("unknown"), LibraryViewMode::Grid);
        assert_eq!(LibraryViewMode::default(), LibraryViewMode::Grid);
    }
}
