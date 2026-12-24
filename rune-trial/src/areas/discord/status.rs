//! Watches Discord's state: when a page asks, and shortly after a change that affects it.

use std::time::Duration;

use chrono::Utc;
use lapis_launcher_core::DiscordStatus;

use super::EXTENSION;
use crate::logic::discord_diag::{DiscordDiagnosticSnapshot, record_snapshot};
use crate::logic::discord_health::{Health, judge};
use crate::state::State;

/// The extension answers soon after a change; a new connection to Discord takes longer.
pub const AFTER_A_CHANGE: &[u64] = &[2_000, 11_000];

pub fn look(s: &mut State) {
    if std::mem::replace(&mut s.areas.discord.checking, true) {
        return;
    }
    s.ask(
        |backend| async move { backend.discord_status().await },
        heard,
    );
}

fn heard(s: &mut State, answer: Result<DiscordStatus, String>) {
    let store = &mut s.areas.discord;
    store.checking = false;
    let now = Utc::now();
    store.checked = Some(now);
    match answer {
        Ok(status) => {
            let seen = DiscordDiagnosticSnapshot::from_status(&status, now);
            record_snapshot(&mut store.history, seen);
            store.status = Some(status);
            store.status_error = None;
        }
        Err(error) => store.status_error = Some(error),
    }
}

/// Looks again after these waits, in milliseconds. A newer plan replaces an older one.
pub fn look_later(s: &mut State, waits: &'static [u64]) {
    s.areas.discord.looks += 1;
    let plan = s.areas.discord.looks;
    for wait in waits {
        s.ask(
            move |_| async move {
                tokio::time::sleep(Duration::from_millis(*wait)).await;
                Ok(())
            },
            move |s, _: Result<(), String>| {
                if s.areas.discord.looks == plan {
                    look(s);
                }
            },
        );
    }
}

/// Whether the extension is switched on, when the library knows it.
pub fn extension_on(s: &State) -> Option<bool> {
    let extension = s.extensions.iter().find(|e| e.id == EXTENSION)?;
    Some(extension.enabled)
}

pub fn health(s: &State) -> Option<Health> {
    let status = s.areas.discord.status.as_ref()?;
    Some(judge(status, extension_on(s)))
}
