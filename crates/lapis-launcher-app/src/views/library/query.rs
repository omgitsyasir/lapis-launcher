//! Advanced library filter model, facet collection, and saved smart filters.

use std::collections::HashSet;

use chrono::Datelike;
use lapis_domain::{EffectiveDetails, GameEntity, GameState};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::filter::{LibraryFilter, LibrarySort, game_has_conflict, is_installed_state};
use super::search::SearchScope;
use super::shelves::SmartShelf;

/// Coarse state facet keys used by the advanced filter builder.
pub const STATE_INSTALLED: &str = "installed";
pub const STATE_RUNNING: &str = "running";
pub const STATE_NOT_INSTALLED: &str = "not_installed";
pub const STATE_STAGED: &str = "staged";
pub const STATE_QUEUED: &str = "queued";
pub const STATE_TRANSFERRING: &str = "transferring";
pub const STATE_BROKEN: &str = "broken";

/// All state facets in display order with labels.
pub const STATE_FACETS: &[(&str, &str)] = &[
    (STATE_INSTALLED, "Installed"),
    (STATE_RUNNING, "Running"),
    (STATE_NOT_INSTALLED, "Not installed"),
    (STATE_STAGED, "Staged"),
    (STATE_QUEUED, "Queued"),
    (STATE_TRANSFERRING, "Transferring"),
    (STATE_BROKEN, "Broken"),
];

/// Advanced filter builder state: multi-select facets plus range constraints.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryQuery {
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub platforms: Vec<String>,
    pub states: Vec<String>,
    pub favorites_only: bool,
    pub unplayed_only: bool,
    pub min_playtime_secs: Option<u64>,
    pub max_playtime_secs: Option<u64>,
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub min_size_bytes: Option<u64>,
    pub max_size_bytes: Option<u64>,
}

impl LibraryQuery {
    /// Resets every advanced facet and range.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Number of active facet groups / range constraints (used for the button badge).
    pub fn active_count(&self) -> usize {
        let mut count = 0usize;
        for group in [
            &self.genres,
            &self.tags,
            &self.developers,
            &self.publishers,
            &self.platforms,
            &self.states,
        ] {
            if !group.is_empty() {
                count += 1;
            }
        }
        if self.favorites_only {
            count += 1;
        }
        if self.unplayed_only {
            count += 1;
        }
        if self.min_playtime_secs.is_some() || self.max_playtime_secs.is_some() {
            count += 1;
        }
        if self.year_from.is_some() || self.year_to.is_some() {
            count += 1;
        }
        if self.min_size_bytes.is_some() || self.max_size_bytes.is_some() {
            count += 1;
        }
        count
    }

    /// Returns `true` when no advanced facet is active.
    pub fn is_empty(&self) -> bool {
        self.active_count() == 0
    }

    /// Checks a game against every active facet.
    pub fn matches(&self, game: &GameEntity, conflict_ids: &HashSet<Uuid>) -> bool {
        let details = EffectiveDetails::of(game);
        if !self.genres.is_empty() && !any_listed(&self.genres, &details.genres) {
            return false;
        }
        if !self.tags.is_empty() {
            let mut tags: Vec<&str> = details.tags.iter().map(String::as_str).collect();
            tags.extend(game.metadata.collections.iter().map(String::as_str));
            if !any_listed(&self.tags, &tags) {
                return false;
            }
        }
        if !self.developers.is_empty() && !any_listed(&self.developers, &details.developers) {
            return false;
        }
        if !self.publishers.is_empty() && !any_listed(&self.publishers, &details.publishers) {
            return false;
        }
        if !self.platforms.is_empty() && !any_listed(&self.platforms, &game.metadata.platforms) {
            return false;
        }
        if !self.states.is_empty()
            && !self
                .states
                .iter()
                .any(|facet| state_facet_matches(facet, game, conflict_ids))
        {
            return false;
        }
        if self.favorites_only && !details.favorite {
            return false;
        }
        if self.unplayed_only && details.playtime_seconds > 0 {
            return false;
        }
        let playtime = details.playtime_seconds;
        if let Some(min) = self.min_playtime_secs
            && playtime < min
        {
            return false;
        }
        if let Some(max) = self.max_playtime_secs
            && playtime > max
        {
            return false;
        }
        let year = details.released_on.map(|date| date.year());
        if let Some(from) = self.year_from
            && year.is_none_or(|y| y < from)
        {
            return false;
        }
        if let Some(to) = self.year_to
            && year.is_none_or(|y| y > to)
        {
            return false;
        }
        let size = game.install_size_bytes;
        if let Some(min) = self.min_size_bytes
            && size.is_none_or(|bytes| bytes < min)
        {
            return false;
        }
        if let Some(max) = self.max_size_bytes
            && size.is_none_or(|bytes| bytes > max)
        {
            return false;
        }
        true
    }
}

fn any_listed<T: AsRef<str>>(selected: &[String], values: &[T]) -> bool {
    selected.iter().any(|needle| {
        values
            .iter()
            .any(|value| value.as_ref().eq_ignore_ascii_case(needle))
    })
}

fn state_facet_matches(facet: &str, game: &GameEntity, conflict_ids: &HashSet<Uuid>) -> bool {
    match facet {
        STATE_INSTALLED => is_installed_state(game.state),
        STATE_RUNNING => game.state.is_running(),
        STATE_NOT_INSTALLED => matches!(game.state, GameState::Catalog | GameState::Available),
        STATE_STAGED => game.state == GameState::Staged,
        STATE_QUEUED => game.state == GameState::Queued,
        STATE_TRANSFERRING => game.state == GameState::Transferring,
        STATE_BROKEN => game.state == GameState::Broken || game_has_conflict(game, conflict_ids),
        _ => false,
    }
}

/// Toggles a facet value in a multi-select list, case-insensitively.
pub fn toggle_facet(list: &mut Vec<String>, value: &str) {
    if let Some(pos) = list
        .iter()
        .position(|entry| entry.eq_ignore_ascii_case(value))
    {
        list.remove(pos);
    } else {
        list.push(value.to_string());
    }
}

/// Distinct facet values available across the current library.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryFacets {
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub platforms: Vec<String>,
}

impl LibraryFacets {
    /// Builds the facet lists from every game, deduplicated and sorted alphabetically.
    pub fn collect(games: &[GameEntity]) -> Self {
        let mut facets = Self::default();
        for game in games {
            let details = EffectiveDetails::of(game);
            facets.genres.extend(details.genres);
            facets.tags.extend(details.tags);
            facets
                .tags
                .extend(game.metadata.collections.iter().cloned());
            facets.developers.extend(details.developers);
            facets.publishers.extend(details.publishers);
            facets
                .platforms
                .extend(game.metadata.platforms.iter().cloned());
        }
        for list in [
            &mut facets.genres,
            &mut facets.tags,
            &mut facets.developers,
            &mut facets.publishers,
            &mut facets.platforms,
        ] {
            dedupe_sorted(list);
        }
        facets
    }
}

fn dedupe_sorted(list: &mut Vec<String>) {
    list.retain(|item| !item.trim().is_empty());
    list.sort_by_key(|item| item.to_lowercase());
    list.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
}

/// A named, persisted combination of filter chip, shelf, query, search, and sort.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLibraryFilter {
    pub id: String,
    pub name: String,
    pub filter: LibraryFilter,
    pub shelf: SmartShelf,
    pub query: LibraryQuery,
    pub sort: LibrarySort,
    pub sort_asc: bool,
    pub search: String,
    pub scope: SearchScope,
}

impl Default for SavedLibraryFilter {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            filter: LibraryFilter::All,
            shelf: SmartShelf::All,
            query: LibraryQuery::default(),
            sort: LibrarySort::Title,
            sort_asc: true,
            search: String::new(),
            scope: SearchScope::All,
        }
    }
}

impl SavedLibraryFilter {
    /// Creates a saved filter with a fresh unique id.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use lapis_domain::CanonicalId;

    fn sample(title: &str) -> GameEntity {
        let mut g = GameEntity::new(CanonicalId::steam(0), title);
        g.state = GameState::Installed;
        g.install_size_bytes = Some(5_000_000_000);
        g.metadata.genres = vec!["Action".into()];
        g.metadata.tags = vec!["Indie".into()];
        g.metadata.developers = vec!["Studio A".into()];
        g.metadata.publishers = vec!["Pub B".into()];
        g.metadata.platforms = vec!["Windows".into()];
        g.metadata.released_on = Some(
            Utc.with_ymd_and_hms(2021, 5, 1, 0, 0, 0)
                .single()
                .unwrap_or_default(),
        );
        g.playtime.record_session("d", Utc::now(), 3600);
        g
    }

    #[test]
    fn matches_selected_facets_and_ranges() {
        let g = sample("Test");
        let conflicts = HashSet::new();
        let mut q = LibraryQuery::default();
        assert!(q.is_empty());
        assert!(q.matches(&g, &conflicts));

        q.genres.push("action".into());
        q.developers.push("studio a".into());
        q.platforms.push("windows".into());
        q.year_from = Some(2020);
        q.year_to = Some(2022);
        q.min_playtime_secs = Some(1800);
        q.max_playtime_secs = Some(7200);
        q.min_size_bytes = Some(1_000_000_000);
        q.max_size_bytes = Some(10_000_000_000);
        assert!(q.matches(&g, &conflicts));
        assert!(q.active_count() >= 6);

        q.genres = vec!["Puzzle".into()];
        assert!(!q.matches(&g, &conflicts));
        q.genres.clear();
        q.favorites_only = true;
        assert!(!q.matches(&g, &conflicts));
        q.favorites_only = false;
        q.unplayed_only = true;
        assert!(!q.matches(&g, &conflicts));
        q.unplayed_only = false;
        q.year_from = Some(2022);
        assert!(!q.matches(&g, &conflicts));
        q.year_from = None;
        q.states.push(STATE_RUNNING.into());
        assert!(!q.matches(&g, &conflicts));
        q.states = vec![STATE_INSTALLED.into()];
        assert!(q.matches(&g, &conflicts));
    }

    #[test]
    fn collects_sorted_deduped_facets() {
        let mut a = sample("A");
        a.metadata.genres = vec!["RPG".into(), "Action".into(), "action".into()];
        let b = sample("B");
        let facets = LibraryFacets::collect(&[a, b]);
        assert_eq!(facets.genres, vec!["Action".to_string(), "RPG".to_string()]);
        assert_eq!(facets.tags, vec!["Indie".to_string()]);
        assert_eq!(facets.platforms, vec!["Windows".to_string()]);
    }

    #[test]
    fn toggle_facet_is_case_insensitive() {
        let mut list = vec!["Action".to_string()];
        toggle_facet(&mut list, "action");
        assert!(list.is_empty());
        toggle_facet(&mut list, "RPG");
        assert_eq!(list, vec!["RPG".to_string()]);
    }
}
