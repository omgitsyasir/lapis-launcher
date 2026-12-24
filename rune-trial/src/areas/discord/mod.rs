//! Discord presence: what friends see, for everything and per game.
//!
//! The settings live with the `lapis-discord` extension: one set for every game and one per
//! game over it. Both are edited the same way, so most code here takes a `Scope`.

mod card;
mod connection;
mod diagnostics;
mod first_run;
mod game_tab;
mod keep;
mod links;
mod options;
mod panel;
mod pictures;
mod preview;
mod profiles;
mod recent;
mod rules;
mod status;
mod typed;
mod window;

use lapis_engine::EngineEvent;
use lapis_launcher_core::DiscordStatus;
use rune::{El, col};

use crate::logic::discord_diag::DiscordDiagnosticSnapshot;
use crate::state::State;

pub use game_tab::{enter_game, tab};
pub use window::{closed as window_closed, seen as window_seen, watch, watch_window};

const EXTENSION: &str = "lapis-discord";

/// Which settings a control changes: those for every game, or the open game's own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    All,
    Game,
}

#[derive(Default)]
pub struct Store {
    all: keep::Layer,
    own: keep::Layer,
    /// The library id the `own` settings belong to.
    game: Option<String>,
    status: Option<DiscordStatus>,
    checked: Option<chrono::DateTime<chrono::Utc>>,
    /// Why the last look at the status failed.
    status_error: Option<String>,
    checking: bool,
    /// Counts the planned looks, so that only the latest plan is carried out.
    looks: u64,
    history: Vec<DiscordDiagnosticSnapshot>,
    /// The player's own application ID, when they set one.
    app_id: Option<String>,
    app_id_wrong: Option<String>,
    app_id_busy: bool,
    /// The Steam identity's name, which the preview wears.
    player: Option<String>,
    device: Option<String>,
    version: Option<String>,
    preview: preview::Preview,
    rule: rules::Draft,
    /// What is wrong with a new picture or its key.
    picture_wrong: Option<String>,
    profile_wrong: Option<String>,
    window: window::Watch,
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    match event {
        EngineEvent::ExtensionConfigChanged { id } if id == EXTENSION => {
            keep::reload(s, Scope::All)
        }
        EngineEvent::GameExtensionSettingsChanged {
            game_id,
            extension_id,
        } if extension_id == EXTENSION => {
            if s.areas.discord.game == Some(game_id.to_string()) {
                keep::reload(s, Scope::Game);
            }
        }
        EngineEvent::ExtensionsChanged => {
            // The extension may have been installed or switched on just now.
            keep::reload(s, Scope::All);
            status::look_later(s, status::AFTER_A_CHANGE);
        }
        _ => {}
    }
}

/// The engine opened, for the first time or again. A headless render tells it nothing.
pub fn opened(s: &mut State) {
    if s.prefs.frozen {
        return;
    }
    window::forget(s);
    first_run::offer_browsing(s);
    status::look(s);
}

pub fn enter(s: &mut State) {
    s.areas.discord.preview.scope = Scope::All;
    keep::reload(s, Scope::All);
    connection::load(s);
    preview::load_people(s);
    status::look(s);
    preview::refresh(s, Scope::All);
}

pub fn settings(s: &State, width: f32) -> El {
    let page = col().w_full().gap(16.0).child(connection::card(s));
    if let Some(waiting) = keep::waiting(s, Scope::All) {
        return page.child(waiting).child(recent::card(s));
    }
    page.child(panel::view(s, Scope::All, width))
        .child(profiles::looks(s, width))
        .child(options::who(s, Scope::All))
        .child(options::words(s, Scope::All))
        .child(options::pictures(s, Scope::All))
        .child(links::card(s, Scope::All))
        .child(rules::card(s))
        .child(options::reported(s, Scope::All))
        .child(pictures::card(s))
        .child(diagnostics::card(s))
        .child(recent::card(s))
        .child(options::reset_all())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
