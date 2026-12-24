//! Sync remotes such as Google Drive, conflicts, devices, the Steam identity and the welcome.

mod conflicts;
mod devices;
mod finish_view;
mod identity;
mod identity_view;
mod import;
mod light;
mod offers;
mod overview;
mod remote_cards;
mod remotes;
mod schema;
mod setup;
mod setup_view;
mod welcome;
mod words;

use std::collections::{HashMap, HashSet};

use lapis_engine::{
    DeviceDto, EngineEvent, RemoteDto, SyncConflictDto, SyncEventState, SyncStatusDto,
};
use rune::{El, col};

use crate::state::{Page, State};

#[allow(unused_imports)]
pub use identity::switch_profile;
#[allow(unused_imports)]
pub use import::import_existing_saves;
pub use light::game_mark;
#[allow(unused_imports)]
pub use remotes::sync_now;
#[allow(unused_imports)]
pub use welcome::replay as open_welcome;
pub use welcome::view as welcome;

#[derive(Default)]
pub struct Store {
    /// How syncing stands, with every remote; `None` until the engine has said.
    pub status: Option<SyncStatusDto>,
    pub conflicts: Vec<SyncConflictDto>,
    pub devices: Vec<DeviceDto>,
    /// Why the last reading failed.
    trouble: Option<String>,
    reading: bool,
    /// Something changed while reading, so read once more.
    stale: bool,
    /// Remotes with a pass under way.
    passing: HashSet<String>,
    /// The player asked for a pass of everything.
    asked: bool,
    /// Why the last pass of a remote failed.
    failures: HashMap<String, String>,
    /// Remotes, conflicts and devices something is being done to, by id.
    busy: HashSet<String>,
    /// What came of the last thing done to a remote, and whether it was good.
    said: HashMap<String, (bool, String)>,
    /// Remotes whose sign-in is open in the browser.
    signing_in: HashSet<String>,
    setup: setup::Setup,
    identity: identity::Store,
    /// The open step of the welcome.
    tour: Option<usize>,
    /// The library's folder, for the welcome.
    folder: Option<String>,
}

impl Store {
    fn remotes(&self) -> &[RemoteDto] {
        self.status.as_ref().map_or(&[], |s| s.remotes.as_slice())
    }

    fn remote(&self, id: &str) -> Option<&RemoteDto> {
        self.remotes().iter().find(|r| r.remote_id == id)
    }
}

/// Called when the engine has opened.
pub fn opened(s: &mut State) {
    refresh(s);
    welcome::offer(s);
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    match event {
        EngineEvent::SyncStateChanged {
            state,
            remote_id: Some(id),
            error,
            ..
        } => {
            let store = &mut s.areas.sync;
            if *state == SyncEventState::Syncing {
                store.passing.insert(id.clone());
            } else {
                store.passing.remove(id);
                match error {
                    Some(error) => store.failures.insert(id.clone(), error.message.clone()),
                    None => store.failures.remove(id),
                };
            }
            refresh(s);
        }
        EngineEvent::ConflictDetected { game_id, .. } => {
            conflicts::warn(s, &game_id.to_string());
            refresh(s);
        }
        EngineEvent::ExtensionNotification { method, params, .. } if method == "authorized" => {
            remotes::signed_in(s, params);
        }
        EngineEvent::ExtensionsChanged => {
            offers::reload(s);
            refresh(s);
        }
        EngineEvent::SyncStateChanged { .. }
        | EngineEvent::ConflictResolved { .. }
        | EngineEvent::DevicesChanged
        | EngineEvent::RemotesChanged
        | EngineEvent::Resync => refresh(s),
        _ => {}
    }
}

/// Asks the engine how syncing stands. Events come in bursts: while an answer is on its way
/// the rest only ask for one more.
pub fn refresh(s: &mut State) {
    let store = &mut s.areas.sync;
    if std::mem::replace(&mut store.reading, true) {
        store.stale = true;
        return;
    }
    s.ask(
        |backend| async move {
            let status = backend.sync_status().await?;
            let conflicts = backend.list_conflicts(None).await?;
            Ok((status, conflicts, backend.devices().await?))
        },
        |s, answer| {
            let store = &mut s.areas.sync;
            store.reading = false;
            let again = std::mem::take(&mut store.stale);
            match answer {
                Ok((status, conflicts, devices)) => {
                    s.drive = status.remotes.iter().any(light::is_drive);
                    store.take(status, conflicts, devices, again);
                    devices::fill_name(s);
                }
                Err(why) => store.trouble = Some(why),
            }
            if again {
                refresh(s);
            }
        },
    );
}

impl Store {
    fn take(
        &mut self,
        status: SyncStatusDto,
        mut conflicts: Vec<SyncConflictDto>,
        devices: Vec<DeviceDto>,
        stale: bool,
    ) {
        use lapis_domain::RemoteState::AuthRequired;
        let mut seen = HashSet::new();
        conflicts.retain(|c| seen.insert((c.id.clone(), c.game_id)));
        // A pass that ended without a word must not show for ever.
        if !stale && status.state != lapis_engine::SyncStatusState::Syncing {
            self.passing.clear();
        }
        let live = |id: &String| status.remotes.iter().find(|r| r.remote_id == *id);
        self.failures.retain(|id, _| live(id).is_some());
        self.said.retain(|id, _| live(id).is_some());
        self.signing_in
            .retain(|id| live(id).is_some_and(|r| r.status.state == AuthRequired));
        self.trouble = None;
        (self.status, self.conflicts, self.devices) = (Some(status), conflicts, devices);
    }
}

pub fn enter(s: &mut State) {
    refresh(s);
    offers::reload(s);
    identity::enter(s);
}

/// Opens Settings at the sync part.
pub fn open(s: &mut State) {
    s.section = super::Section::Sync;
    s.close_dialog();
    s.visit(Page::Settings);
}

pub fn settings(s: &State, width: f32) -> El {
    let mut page = col().w_full().gap(16.0).child(overview::view(s));
    if !s.areas.sync.conflicts.is_empty() {
        page = page.child(conflicts::view(s, width));
    }
    page.child(remote_cards::view(s))
        .child(devices::view(s))
        .child(welcome::again())
}

pub fn identity(s: &State, _: f32) -> El {
    identity_view::view(s)
}

pub use light::rail;

#[cfg(test)]
mod tests;
