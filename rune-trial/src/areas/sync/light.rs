//! How syncing stands in one icon and a few words.

use lapis_domain::{GameSyncKind, RemoteState};
use lapis_engine::{RemoteDto, SyncStatusState};
use rune::{Color, El, Icon, el, icon};

use super::words::{count, when};
use super::{Store, open};
use crate::icons;
use crate::state::State;
use crate::theme::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// The engine has not said yet.
    Unknown,
    Off,
    Synced,
    Syncing,
    Conflict,
    /// A remote waits for a sign-in or a passphrase.
    Waiting,
    Offline,
    Error,
}

/// What a remote keeps its things in, such as `gdrive`.
pub fn backend(remote: &RemoteDto) -> &str {
    let named = |key: &str| remote.config.get(key).and_then(|v| v.as_str());
    named("backend").or(named("provider")).unwrap_or_default()
}

pub fn is_drive(remote: &RemoteDto) -> bool {
    backend(remote) == "gdrive"
}

pub fn glyph_of(backend: &str) -> &'static Icon {
    match backend {
        "gdrive" => &icons::GOOGLE_DRIVE,
        "s3" => &icons::S3,
        "fs" => &icons::FOLDER,
        "webdav" => &icons::LINK,
        "onedrive" | "dropbox" => &icons::CLOUD,
        _ => &icons::SERVER,
    }
}

impl Store {
    pub fn syncing(&self) -> bool {
        let says = self.status.as_ref().map(|s| s.state);
        self.asked || !self.passing.is_empty() || says == Some(SyncStatusState::Syncing)
    }

    pub fn light(&self) -> Light {
        let Some(status) = &self.status else {
            return Light::Unknown;
        };
        let any = |state: RemoteState| status.remotes.iter().any(|r| r.status.state == state);
        if self.syncing() {
            Light::Syncing
        } else if !self.conflicts.is_empty() {
            Light::Conflict
        } else if status.remotes.is_empty() {
            Light::Off
        } else if any(RemoteState::AuthRequired) || any(RemoteState::Locked) {
            Light::Waiting
        } else if any(RemoteState::Error)
            || status.state == SyncStatusState::Error
            || !self.failures.is_empty()
        {
            Light::Error
        } else if any(RemoteState::Offline) || status.state == SyncStatusState::Offline {
            Light::Offline
        } else {
            Light::Synced
        }
    }

    /// The state in a few words.
    pub fn headline(&self) -> String {
        match self.light() {
            Light::Unknown => "Looking at your remotes…".into(),
            Light::Off => "Sync is off".into(),
            Light::Synced => match self.status.as_ref().and_then(|s| s.last_sync_at) {
                Some(at) => format!("Synced {}", when(at)),
                None => "Ready for the first sync".into(),
            },
            Light::Syncing => "Syncing…".into(),
            Light::Conflict => count(self.conflicts.len(), "save conflict") + " to settle",
            Light::Waiting => "A remote is waiting for you".into(),
            Light::Offline => "A remote cannot be reached".into(),
            Light::Error => "The last sync had a problem".into(),
        }
    }
}

pub fn look(s: &State) -> (&'static Icon, Color) {
    match s.areas.sync.light() {
        Light::Unknown | Light::Synced if s.drive => (&icons::GOOGLE_DRIVE, blue()),
        Light::Synced => (&icons::CLOUD, blue()),
        Light::Unknown | Light::Off => (&icons::CLOUD, muted()),
        Light::Syncing => (&icons::CLOUD_SYNC, blue()),
        Light::Conflict | Light::Waiting => (&icons::CLOUD_ALERT, amber()),
        Light::Offline => (&icons::CLOUD_ALERT, muted()),
        Light::Error => (&icons::CLOUD_ALERT, red()),
    }
}

/// The cloud at the foot of the rail.
pub fn rail(s: &State) -> El {
    let (glyph, color) = look(s);
    let says = match &s.live.closed {
        Some(_) => "Sync is paused: the library is not open".into(),
        None => s.areas.sync.headline(),
    };
    el().key("sync-state")
        .role("button")
        .label(says.clone())
        .help(says)
        .focusable(true)
        .size(44.0, 44.0)
        .radius(11.0)
        .center()
        .hover(veil(0.06))
        .press_scale(0.9)
        .on_press(|s: &mut State| open(s))
        .child(icon(glyph, 19.0).color(color))
}

/// How one game's saves and records stand, for its page.
pub fn game_mark(s: &State, game: usize) -> (&'static Icon, &'static str, Color) {
    let entity = s.entity(game);
    let own = entity.is_some_and(|g| s.areas.sync.conflicts.iter().any(|c| c.game_id == g.id));
    let glyph = if s.drive {
        &icons::GOOGLE_DRIVE
    } else {
        &icons::CLOUD
    };
    match entity.map(|g| g.sync.state) {
        _ if own => (&icons::CLOUD_ALERT, "Save conflict", amber()),
        Some(GameSyncKind::Conflict) => (&icons::CLOUD_ALERT, "Save conflict", amber()),
        Some(GameSyncKind::Synced) => (glyph, "Synced", green()),
        Some(GameSyncKind::Pending) => (glyph, "Waiting to sync", blue()),
        Some(GameSyncKind::Syncing) => (&icons::CLOUD_SYNC, "Syncing", blue()),
        None if s.drive => (glyph, "Google Drive", green()),
        Some(GameSyncKind::NotSynced) | None => (&icons::CLOUD, "Not synced", muted()),
    }
}
