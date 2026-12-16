//! Whether the launcher window is on screen, for `lapis-discord`'s `launcherVisible` host
//! param: true while the main window is shown, not minimised and not hidden (to the tray).
//! This is not an idle signal: nothing about input or running games is tracked.
//!
//! The window is read on a short tick, because hiding a window sends no Tauri event of its own.
//! The watcher runs until the app exits. A change must hold for [`DEBOUNCE`] before it is sent, and only a
//! change is sent, through `host_params`, the single sender of host params.

use std::time::Duration;

use lapis_engine::LapisEngine;
use tauri::{AppHandle, Manager, Runtime};
use tokio::time::{interval, Instant};

use crate::host_params::{build_discord, build_env, send};

/// How long a new state must hold before it is sent.
pub const DEBOUNCE: Duration = Duration::from_secs(1);
/// How often the window is read.
const TICK: Duration = Duration::from_millis(250);

/// The window shown and not minimised.
pub fn decide(shown: bool, minimised: bool) -> bool {
    shown && !minimised
}

/// Remembers what was sent and holds a change back until it has lasted [`DEBOUNCE`].
#[derive(Debug, Clone, Copy)]
pub struct Tracker {
    sent: bool,
    pending: Option<(bool, Instant)>,
}

impl Tracker {
    /// `sent` is what the extension already has.
    pub fn new(sent: bool) -> Self {
        Self {
            sent,
            pending: None,
        }
    }

    /// Takes one reading. `Some(value)` is what to send now; `None` means nothing to send.
    pub fn observe(&mut self, visible: bool, now: Instant) -> Option<bool> {
        if visible == self.sent {
            self.pending = None;
            return None;
        }
        let since = match self.pending {
            Some((value, since)) if value == visible => since,
            _ => {
                self.pending = Some((visible, now));
                now
            }
        };
        if now.duration_since(since) >= DEBOUNCE {
            self.sent = visible;
            self.pending = None;
            return Some(visible);
        }
        None
    }
}

/// The main window's visibility now; a window that cannot be read counts as not visible.
pub fn current<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Some(window) = app.webview_windows().into_values().next() else {
        return false;
    };
    let shown = window.is_visible().unwrap_or(false);
    let minimised = window.is_minimized().unwrap_or(false);
    decide(shown, minimised)
}

/// Re-sends the `lapis-discord` params when the visibility changes; runs until the app ends.
pub async fn watch<R: Runtime>(app: AppHandle<R>, engine: LapisEngine, first: bool) {
    let mut tracker = Tracker::new(first);
    let mut ticks = interval(TICK);
    loop {
        ticks.tick().await;
        if let Some(visible) = tracker.observe(current(&app), Instant::now()) {
            send(&engine, build_discord(build_env, visible)).await;
        }
    }
}

#[cfg(test)]
#[path = "launcher_visible_tests.rs"]
mod tests;
