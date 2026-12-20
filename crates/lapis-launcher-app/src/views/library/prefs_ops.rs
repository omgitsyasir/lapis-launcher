//! `LauncherState` mutations for persisted library preferences and transient selection.

use gpui::Context;
use uuid::Uuid;

use crate::state::LauncherState;

use super::banner::{BannerArt, BannerDensity, BannerHover};
use super::query::{LibraryQuery, SavedLibraryFilter};
use super::search::push_recent;

const MAX_RECENT_SEARCHES: usize = 8;
const MAX_SAVED_FILTERS: usize = 24;

impl LauncherState {
    /// Persists the advanced filter builder query.
    pub fn set_library_query(&mut self, query: LibraryQuery, cx: &mut Context<Self>) {
        self.library_query = query;
        self.persist_prefs();
        cx.notify();
    }

    /// Records a committed search query in the recent-searches list.
    pub fn push_search_recent(&mut self, query: &str, cx: &mut Context<Self>) {
        let before = self.library_search_recents.clone();
        push_recent(&mut self.library_search_recents, query, MAX_RECENT_SEARCHES);
        if self.library_search_recents != before {
            self.persist_prefs();
            cx.notify();
        }
    }

    /// Saves (or replaces by id) a smart filter in preferences.
    pub fn save_library_filter(&mut self, saved: SavedLibraryFilter, cx: &mut Context<Self>) {
        let saved = SavedLibraryFilter {
            name: saved.name.trim().to_string(),
            ..saved
        };
        if saved.name.is_empty() {
            return;
        }
        if let Some(existing) = self
            .saved_library_filters
            .iter_mut()
            .find(|item| item.id == saved.id)
        {
            *existing = saved;
        } else {
            self.saved_library_filters.push(saved);
            if self.saved_library_filters.len() > MAX_SAVED_FILTERS {
                let overflow = self.saved_library_filters.len() - MAX_SAVED_FILTERS;
                self.saved_library_filters.drain(..overflow);
            }
        }
        self.persist_prefs();
        cx.notify();
    }

    /// Removes a saved smart filter by id.
    pub fn remove_library_filter(&mut self, id: &str, cx: &mut Context<Self>) {
        let before = self.saved_library_filters.len();
        self.saved_library_filters.retain(|item| item.id != id);
        if self.saved_library_filters.len() != before {
            self.persist_prefs();
            cx.notify();
        }
    }

    /// Pins/unpins a game to the Pinned smart shelf and persists the set.
    pub fn toggle_pin(&mut self, game_id: Uuid, cx: &mut Context<Self>) {
        let pinned = if self.pinned_games.remove(&game_id) {
            false
        } else {
            self.pinned_games.insert(game_id);
            true
        };
        self.persist_prefs();
        self.push_toast(
            if pinned { "Pinned to top" } else { "Unpinned" },
            crate::routes::ToastTone::Info,
            cx,
        );
        cx.notify();
    }

    /// Persists the Steam banner density.
    pub fn set_banner_density(&mut self, density: BannerDensity, cx: &mut Context<Self>) {
        self.banner_density = density;
        self.persist_prefs();
        cx.notify();
    }

    /// Persists the Steam banner art preference.
    pub fn set_banner_art(&mut self, art: BannerArt, cx: &mut Context<Self>) {
        self.banner_art = art;
        self.persist_prefs();
        cx.notify();
    }

    /// Persists the Steam banner hover behaviour.
    pub fn set_banner_hover(&mut self, hover: BannerHover, cx: &mut Context<Self>) {
        self.banner_hover = hover;
        self.persist_prefs();
        cx.notify();
    }

    /// Persists whether Steam banner rows show sync/running badges.
    pub fn set_banner_show_badges(&mut self, show: bool, cx: &mut Context<Self>) {
        self.banner_show_badges = show;
        self.persist_prefs();
        cx.notify();
    }

    /// Adds or removes a game from the transient multi-select set.
    pub fn toggle_selection(&mut self, game_id: Uuid, cx: &mut Context<Self>) {
        if !self.library_selection.remove(&game_id) {
            self.library_selection.insert(game_id);
        }
        cx.notify();
    }

    /// Replaces the multi-select set with `ids`.
    pub fn set_selection(&mut self, ids: impl IntoIterator<Item = Uuid>, cx: &mut Context<Self>) {
        self.library_selection = ids.into_iter().collect();
        cx.notify();
    }

    /// Clears the multi-select set.
    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if !self.library_selection.is_empty() {
            self.library_selection.clear();
            cx.notify();
        }
    }
}
