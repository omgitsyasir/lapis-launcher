//! Tells the engine whether the launcher's window is on screen, so that “Browsing library”
//! shows only while someone could be browsing.
//!
//! On screen means open and not minimised. A window that others cover still counts, as it did
//! before: maximising Discord over Lapis must not take the card away.

use std::sync::OnceLock;
use std::time::Duration;

use rune::{AppHandle, Tx};

use super::{Scope, preview};
use crate::state::State;

/// While other windows cover Lapis nothing announces that it was minimised, so it is asked.
const ASK_AGAIN: Duration = Duration::from_secs(3);

static WINDOW: OnceLock<AppHandle<State>> = OnceLock::new();

#[derive(Default)]
pub struct Watch {
    /// Whether the system says that nothing of the window can be seen.
    unseen: bool,
    /// Whether the window was closed to the tray.
    closed: bool,
    /// What the engine was last told.
    told: Option<bool>,
}

#[cfg(test)]
impl Watch {
    pub fn told(&self) -> Option<bool> {
        self.told
    }
}

/// The handle that knows whether the window is minimised.
pub fn watch_window(app: AppHandle<State>) {
    let _ = WINDOW.set(app);
}

/// `App::on_visibility`: the window went out of sight or came back.
pub fn seen(s: &mut State, seen: bool, _: &mut Tx) {
    let watch = &mut s.areas.discord.window;
    watch.unseen = !seen;
    if seen {
        watch.closed = false;
    }
    tell(s, covered());
}

/// `App::on_close`: with a tray, Lapis goes on without its window.
pub fn closed(s: &mut State, _: &mut Tx) {
    if rune::quitting() {
        return;
    }
    s.areas.discord.window.closed = true;
    tell(s, false);
}

/// Whether a window that cannot be seen is merely covered.
fn covered() -> bool {
    WINDOW
        .get()
        .is_some_and(|w| w.is_visible() && w.is_minimized() == Some(false))
}

/// Called on every poll.
pub fn watch(s: &mut State, tx: &mut Tx) -> bool {
    let covered = covered();
    tell(s, covered);
    let watch = &s.areas.discord.window;
    if watch.unseen && !watch.closed {
        tx.wake_after(ASK_AGAIN);
    }
    preview::catch_up(s)
}

/// The engine is a new one: it has to be told again.
pub fn forget(s: &mut State) {
    s.areas.discord.window.told = None;
    tell(s, covered());
}

/// Tells the engine when what it knows is no longer so.
pub(super) fn tell(s: &mut State, covered: bool) {
    let watch = &mut s.areas.discord.window;
    let on_screen = !watch.closed && (!watch.unseen || covered);
    if s.prefs.frozen || s.live.engine.is_none() || watch.told == Some(on_screen) {
        return;
    }
    watch.told = Some(on_screen);
    // Nothing to do when it fails: the engine is told again when it next opens.
    s.ask(
        move |backend| async move { backend.set_launcher_visible(on_screen).await },
        |_, _| {},
    );
}

/// Shows the card at once, whatever the engine last heard.
pub fn insist(s: &mut State) {
    s.areas.discord.window.told = None;
    tell(s, true);
    preview::refresh(s, Scope::All);
}
