//! Finding a newer Lapis, and what the updater remembers. `installing` puts it on.

use std::path::{Path, PathBuf};
use std::time::Duration;

use lapis_launcher_core::updates::{
    self, CURRENT_VERSION, StagedInstaller, UpdateChannel, UpdateInfo,
};
use rune::Tx;

use super::update_view;
use crate::logic::installers::{self, Installer};
use crate::logic::maintenance::updates_dir;
use crate::logic::release_notes::{self, Line};
use crate::mode;
use crate::state::State;

/// As the older launcher does: at the start, then every six hours.
const EVERY: f64 = 6.0 * 3600.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Checking,
    Downloading,
    Starting,
}

#[derive(Default)]
pub struct Updates {
    pub step: Option<Step>,
    pub found: Option<UpdateInfo>,
    pub notes: Vec<Line>,
    /// A downloaded installer that is newer than this version.
    pub staged: Option<StagedInstaller>,
    /// The version to go back to.
    pub back: Option<Installer>,
    pub problem: Option<String>,
    /// When to look again, by the window's clock.
    next: f64,
    looked: bool,
}

/// The installers on disk that matter, read off the window's thread.
pub(super) struct Shelf {
    staged: Option<StagedInstaller>,
    back: Option<Installer>,
}

pub(super) fn read_shelf(dir: &Path) -> Shelf {
    let newer = |version: &str| {
        let parse = |v: &str| semver::Version::parse(v).ok();
        parse(version) > parse(CURRENT_VERSION)
    };
    Shelf {
        staged: updates::read_last_update_record(dir)
            .filter(|s| s.verified && newer(&s.version) && s.path.is_file()),
        back: installers::previous(dir, CURRENT_VERSION),
    }
}

pub(super) fn folder() -> Option<PathBuf> {
    crate::extensions::data_dir()
        .filter(|_| !mode::mocked())
        .map(|dir| updates_dir(&dir))
}

/// Runs one of the core's network calls on the thread `aside` gives it.
pub(super) fn wait<T>(
    work: impl Future<Output = Result<T, lapis_engine::EngineError>>,
) -> Result<T, String> {
    match tokio::runtime::Handle::try_current() {
        Ok(handle) => handle.block_on(work).map_err(|e| e.message),
        Err(_) => Err("The Lapis engine is not running.".into()),
    }
}

/// Looks for an update when it is time to. Never for a mock, a render or without an engine.
pub fn tick(s: &mut State, now: f64, tx: &mut Tx) {
    if s.prefs.frozen || mode::mocked() || s.live.engine.is_none() {
        return;
    }
    if !s.areas.system.updates.looked {
        s.areas.system.updates.looked = true;
        tidy(s);
    }
    if s.ui.auto_check_updates && now >= s.areas.system.updates.next {
        s.areas.system.updates.next = now + EVERY;
        tx.wake_after(Duration::from_secs_f64(EVERY));
        check(s, false);
    }
}

/// Deletes installers that are of no more use and reads which are left.
fn tidy(s: &mut State) {
    let Some(dir) = folder() else { return };
    let work = move || (installers::prune(&dir, CURRENT_VERSION), read_shelf(&dir));
    s.aside(work, |s, (freed, shelf)| {
        if freed > 0 {
            let amount = super::storage::size(freed);
            s.log(format!("Deleted old installers, {amount}"));
        }
        s.place(shelf);
    });
}

/// Asks GitHub. By hand it always says what came of it; by itself only about news.
pub fn check(s: &mut State, by_hand: bool) {
    if s.areas.system.updates.step.is_some() {
        return;
    }
    if mode::mocked() {
        s.toast(
            "No updates here",
            "The mock library never looks for updates",
        );
        return;
    }
    s.areas.system.updates.step = Some(Step::Checking);
    s.areas.system.updates.problem = None;
    let channel = UpdateChannel::from_pref(&s.ui.update_channel);
    let work = move || wait(updates::check_update_for_channel(channel));
    s.aside(work, move |s, answer| {
        s.areas.system.updates.step = None;
        if UpdateChannel::from_pref(&s.ui.update_channel) != channel {
            // The player chose another channel meanwhile.
            return check(s, by_hand);
        }
        found(s, answer, by_hand);
    });
}

pub(super) fn found(s: &mut State, answer: Result<Option<UpdateInfo>, String>, by_hand: bool) {
    match answer {
        Ok(info) => {
            s.ui.last_update_check = Some(chrono::Utc::now().to_rfc3339());
            s.save_ui();
            let updates = &mut s.areas.system.updates;
            let notes = info.as_ref().and_then(|i| i.notes.as_deref());
            updates.notes = release_notes::lines(notes.unwrap_or_default());
            updates.found = info;
            let Some(info) = &updates.found else {
                if by_hand {
                    s.toast("Lapis is up to date", format!("Version {CURRENT_VERSION}"));
                }
                return;
            };
            let version = info.version.clone();
            let snoozed = s.ui.snoozed_update_version.as_ref() == Some(&version);
            s.log(format!("Lapis {version} is available"));
            // Not over a dialog the player is busy with; the top bar shows it too.
            if by_hand || (!snoozed && s.dialog.is_none()) {
                s.show(update_view::dialog);
            }
        }
        Err(error) => {
            s.log(format!("The update check failed: {error}"));
            if by_hand {
                s.areas.system.updates.problem = Some(error.clone());
                s.toast_bad("Could not look for updates", error);
            }
        }
    }
}

pub fn choose_channel(s: &mut State, channel: &str) {
    if s.ui.update_channel == channel {
        return;
    }
    s.ui.update_channel = channel.into();
    s.save_ui();
    let updates = &mut s.areas.system.updates;
    (updates.found, updates.problem) = (None, None);
    updates.notes.clear();
    check(s, true);
}

/// Closes the dialog and does not open it by itself for this version again.
pub fn remind_later(s: &mut State) {
    let found = s.areas.system.updates.found.as_ref();
    s.ui.snoozed_update_version = found.map(|i| i.version.clone());
    s.save_ui();
    s.close_dialog();
}

/// An invented update, for a headless render.
pub fn sample(s: &mut State) {
    let notes = "## What is new\n- **Updates** install with one press\n- Themes of your own, as \
                 files to share\n\n## Fixed\n- Old installers no longer pile up on the disk";
    let updates = &mut s.areas.system.updates;
    updates.notes = release_notes::lines(notes);
    updates.found = Some(UpdateInfo {
        version: "0.2.0".into(),
        current_version: CURRENT_VERSION.into(),
        date: Some("2026-12-24T10:00:00Z".into()),
        notes: None,
        html_url: String::new(),
        prerelease: false,
        installer_url: Some(String::new()),
        asset_name: None,
        checksum: Some(String::new()),
        checksum_source: None,
        tag_name: None,
        checksum_manifest_url: None,
    });
}

impl State {
    pub(super) fn place(&mut self, shelf: Shelf) {
        self.areas.system.updates.staged = shelf.staged;
        self.areas.system.updates.back = shelf.back;
    }
}
