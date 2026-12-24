//! Choosing what the library shows: filter, shelf, sorting, search and saved filters.

use crate::logic::filter::{LibraryFilter, LibrarySort, LibraryViewMode};
use crate::logic::prefs::clamp_poster_scale;
use crate::logic::query::{LibraryQuery, SavedLibraryFilter};
use crate::logic::search::{SearchScope, push_recent};
use crate::logic::shelves::SmartShelf;
use crate::state::{Page, State};

pub const RECENTS: usize = 8;
pub const SAVED: usize = 24;
pub const NAME_FIELD: &str = "library.filter-name";

impl State {
    /// The filter in force.
    pub fn library_filter(&self) -> LibraryFilter {
        let stored = || LibraryFilter::from_pref(&self.ui.library_filter);
        self.areas.library.visit.unwrap_or_else(stored)
    }

    /// Opens the library, on the installed games only when asked to.
    pub fn open_library(&mut self, installed: bool) {
        self.areas.library.visit = installed.then_some(LibraryFilter::Installed);
        self.go(Page::Library);
    }

    /// Whether anything narrows the library.
    pub fn library_narrowed(&self) -> bool {
        self.library_filter() != LibraryFilter::All
            || self.areas.library.shelf != SmartShelf::All
            || !self.ui.library_query.is_empty()
            || !self.query.text.trim().is_empty()
    }

    pub fn view_mode(&self) -> LibraryViewMode {
        LibraryViewMode::from_pref(&self.ui.library_view_mode)
    }
}

/// Pressing the filter in force goes back to every game.
pub fn filter(s: &mut State, filter: LibraryFilter) {
    let next = if s.library_filter() == filter {
        LibraryFilter::All
    } else {
        filter
    };
    s.areas.library.visit = None;
    s.ui.library_filter = next.as_str().into();
    s.save_ui();
}

pub fn shelf(s: &mut State, shelf: SmartShelf) {
    let store = &mut s.areas.library;
    let same = store.shelf == shelf;
    store.shelf = if same { SmartShelf::All } else { shelf };
}

pub fn sort(s: &mut State, sort: LibrarySort) {
    s.ui.library_sort = sort.as_str().into();
    s.save_ui();
}

pub fn natural(s: &mut State, natural: bool) {
    s.ui.library_sort_asc = natural;
    s.save_ui();
}

pub fn scope(s: &mut State, scope: SearchScope) {
    s.ui.library_search_scope = scope.as_str().into();
    s.save_ui();
}

pub fn mode(s: &mut State, mode: LibraryViewMode) {
    s.ui.library_view_mode = mode.as_str().into();
    s.save_ui();
}

/// Sets the card size without saving, for a drag that is still going on.
pub fn scale(s: &mut State, scale: f32) {
    // Whole twentieths, as the GPUI app's slider keeps.
    s.ui.poster_scale = clamp_poster_scale((scale * 20.0).round() / 20.0);
}

pub fn query(s: &mut State, change: impl FnOnce(&mut LibraryQuery)) {
    change(&mut s.ui.library_query);
    s.save_ui();
}

/// Keeps the search for the list under the field.
pub fn remember_search(s: &mut State) {
    let text = s.query.text.clone();
    if !text.trim().is_empty() {
        push_recent(&mut s.ui.library_search_recents, &text, RECENTS);
        s.save_ui();
    }
}

pub fn search_for(s: &mut State, text: &str) {
    s.query = rune::TextEdit::new(text);
    remember_search(s);
}

pub fn forget_searches(s: &mut State) {
    s.ui.library_search_recents.clear();
    s.save_ui();
}

/// Back to every game. The order stays.
pub fn reset(s: &mut State) {
    s.areas.library.visit = None;
    s.areas.library.shelf = SmartShelf::All;
    s.query.clear();
    s.ui.library_filter = LibraryFilter::All.as_str().into();
    s.ui.library_query.clear();
    s.save_ui();
}

/// Keeps the filters, search and order in force under the name typed. A name in use is
/// written over, as saving a file is.
pub fn save_filter(s: &mut State) {
    let Some(name) = s.form.filled(NAME_FIELD) else {
        s.toast_bad("The filter needs a name", "Type one, then save it");
        return;
    };
    let mut saved = SavedLibraryFilter::new(name);
    saved.filter = s.library_filter();
    saved.shelf = s.areas.library.shelf.clone();
    saved.query = s.ui.library_query.clone();
    saved.sort = LibrarySort::from_pref(&s.ui.library_sort);
    saved.sort_asc = s.ui.library_sort_asc;
    saved.search = s.query.text.trim().to_string();
    saved.scope = SearchScope::from_pref(&s.ui.library_search_scope);
    let list = &mut s.ui.library_saved_filters;
    let same = |f: &SavedLibraryFilter| f.name.eq_ignore_ascii_case(&saved.name);
    match list.iter().position(same) {
        Some(place) => list[place] = saved,
        None if list.len() >= SAVED => {
            s.toast_bad(
                "The filter was not saved",
                format!("There are {SAVED} already; remove one first"),
            );
            return;
        }
        None => list.push(saved),
    }
    s.areas.library.naming = false;
    s.form.forget(NAME_FIELD);
    s.save_ui();
}

pub fn apply_filter(s: &mut State, id: &str) {
    let Some(saved) = s.ui.library_saved_filters.iter().find(|f| f.id == id) else {
        return;
    };
    let saved = saved.clone();
    s.query = rune::TextEdit::new(saved.search);
    let store = &mut s.areas.library;
    store.visit = None;
    store.shelf = saved.shelf;
    store.selected.clear();
    s.ui.library_filter = saved.filter.as_str().into();
    s.ui.library_query = saved.query;
    s.ui.library_sort = saved.sort.as_str().into();
    s.ui.library_sort_asc = saved.sort_asc;
    s.ui.library_search_scope = saved.scope.as_str().into();
    s.save_ui();
}

pub fn drop_filter(s: &mut State, id: &str) {
    s.ui.library_saved_filters.retain(|f| f.id != id);
    s.save_ui();
}

pub fn pin(s: &mut State, records: &[String], on: bool) {
    let pinned = &mut s.ui.pinned_games;
    pinned.retain(|p| !records.contains(p));
    if on {
        pinned.extend_from_slice(records);
    }
    s.save_ui();
}
