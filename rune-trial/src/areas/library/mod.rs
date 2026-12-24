//! The library: what shows and in which order, selections, bulk changes, the Activity
//! drawer, the palette's commands and the days behind Stats.

pub mod bulk;
pub mod choose;
pub mod days;
pub mod details;
pub mod front;
pub mod keys;
pub mod log;
pub mod memo;
pub mod menu;
pub mod palette;
pub mod patch;
pub mod rail;
mod settings;
#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashSet};

use lapis_engine::{EngineEvent, SyncEventState};
use uuid::Uuid;

use crate::logic::filter::LibraryFilter;
use crate::logic::shelves::SmartShelf;
use crate::state::State;

pub use settings::settings;

#[derive(Default)]
pub struct Store {
    /// What was worked out from the library and is kept until something changes it.
    pub memo: memo::Memo,
    /// A filter for this visit only, over the stored one: the rail's Installed page.
    pub visit: Option<LibraryFilter>,
    pub shelf: SmartShelf,
    /// The filter panel is open.
    pub panel: bool,
    /// The display options are open.
    pub display: bool,
    /// The field that names a filter to save is open.
    pub naming: bool,
    /// Filter lists shown in full.
    pub whole: BTreeSet<&'static str>,
    /// Record ids of the chosen games.
    pub selected: BTreeSet<String>,
    /// Where a Shift+click counts from: a game id.
    pub anchor: Option<String>,
    /// The game the arrow keys are on: a game id.
    pub cursor: Option<String>,
    /// Cards in a row of the library, as last drawn.
    pub columns: std::cell::Cell<usize>,
    pub conflicts: HashSet<Uuid>,
    pub patch: patch::Patch,
    pub log: log::Log,
    pub days: days::Days,
    /// The engine is reading the library again.
    rereading: bool,
    /// Another change came while it was.
    reread_after: bool,
    /// Favourites of this app were offered to the engine in this run.
    moved_favourites: bool,
}

/// Called when the engine's records or the games on the pages were replaced.
pub fn arrived(s: &mut State) {
    s.areas.library.memo.forget();
    if s.entities.is_empty() {
        return;
    }
    let known = &s.entities;
    s.areas.library.selected.retain(|id| known.contains_key(id));
    if !std::mem::replace(&mut s.areas.library.moved_favourites, true) {
        details::move_favourites(s);
        read_conflicts(s);
    }
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    match event {
        EngineEvent::SyncStateChanged {
            state,
            remote_id,
            error,
            ..
        } => {
            log::sync(s, *state, remote_id.as_deref(), error.as_ref());
            // The cloud marks follow the pass once it is over.
            if *state != SyncEventState::Syncing {
                reread(s);
            }
        }
        EngineEvent::GameStateChanged { .. } => reread(s),
        EngineEvent::ConflictDetected { .. } | EngineEvent::SaveConflict { .. } => {
            log::note(s, "Two versions of a game's saves need a choice (warning)");
            read_conflicts(s);
            reread(s);
        }
        EngineEvent::ConflictResolved { .. } => {
            log::note(s, "A save conflict was resolved");
            read_conflicts(s);
            reread(s);
        }
        EngineEvent::Diagnostic { diagnostic } => log::diagnostic(s, diagnostic),
        _ => {}
    }
}

/// Reads the engine's records again; changes that come meanwhile share one more read.
fn reread(s: &mut State) {
    if s.live.engine.is_none() {
        return;
    }
    let store = &mut s.areas.library;
    if store.rereading {
        store.reread_after = true;
        return;
    }
    store.rereading = true;
    s.ask(
        |backend| async move { backend.list_games().await },
        |s, games| {
            s.areas.library.rereading = false;
            if let Ok(games) = games {
                s.take_entities(games);
            }
            if std::mem::take(&mut s.areas.library.reread_after) {
                reread(s);
            }
        },
    );
}

fn read_conflicts(s: &mut State) {
    if s.live.engine.is_none() {
        return;
    }
    s.ask(
        |backend| async move { backend.list_conflicts(None).await },
        |s, found| {
            if let Ok(found) = found {
                s.areas.library.conflicts = found.iter().map(|c| c.game_id).collect();
                s.areas.library.memo.forget();
            }
        },
    );
}

impl State {
    /// Whether a game is a favourite. The engine's record decides; this app's old list only
    /// counts for demo games and until its entries have moved over.
    pub fn favourite(&self, index: usize) -> bool {
        let Some(game) = self.games.get(index) else {
            return false;
        };
        let recorded = memo::index(self)
            .facts
            .get(index)
            .is_some_and(|f| f.favourite);
        recorded || self.prefs.favourites.contains(&game.id)
    }

    pub fn toggle_favourite(&mut self, index: usize) {
        if let Some(record) = self.games.get(index).map(|g| g.record().to_string()) {
            let on = !self.favourite(index);
            details::change(self, vec![record], details::Change::Favourite(on), false);
        }
    }

    pub fn pinned(&self, index: usize) -> bool {
        let game = self.games.get(index);
        game.is_some_and(|g| self.ui.pinned_games.iter().any(|p| p == g.record()))
    }
}
