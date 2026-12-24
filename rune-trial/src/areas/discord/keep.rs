//! Loads and saves the two sets of settings: those for every game, and one game's own.

use std::collections::BTreeMap;

use rune::{El, row};
use serde_json::{Map, Value};
use uuid::Uuid;

use super::options::word_button;
use super::{EXTENSION, Scope, links, preview, status, typed};
use crate::logic::discord_options::{Opt, Reach};
use crate::logic::discord_values::in_effect;
use crate::state::State;
use crate::views::controls::{note, section};

#[derive(Default)]
pub struct Layer {
    /// What the engine last confirmed.
    saved: Map<String, Value>,
    /// What the player chose: ahead of `saved` while a save is under way.
    pub now: Map<String, Value>,
    /// The settings in effect, the defaults and the general settings included.
    pub shown: Map<String, Value>,
    pub loaded: bool,
    pub problem: Option<String>,
    pub saving: bool,
    /// Something changed during a save, so another follows.
    again: bool,
    /// What is wrong with a typed text, by the option's key.
    pub wrong: BTreeMap<&'static str, String>,
    /// The options with a typed text that waits to be saved.
    pub typed: Vec<String>,
    /// The kinds picked for the two links.
    pub links: [String; 2],
}

/// Which text fields take the settings as they now are.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Refill {
    All,
    /// Those the player has not typed in.
    Untouched,
    None,
}

impl Scope {
    pub fn layer(self, s: &State) -> &Layer {
        match self {
            Scope::All => &s.areas.discord.all,
            Scope::Game => &s.areas.discord.own,
        }
    }

    pub fn layer_mut(self, s: &mut State) -> &mut Layer {
        match self {
            Scope::All => &mut s.areas.discord.all,
            Scope::Game => &mut s.areas.discord.own,
        }
    }

    pub fn field(self, key: &str) -> String {
        match self {
            Scope::All => format!("discord.all.{key}"),
            Scope::Game => format!("discord.game.{key}"),
        }
    }

    pub fn has(self, opt: &Opt) -> bool {
        match opt.reach {
            Reach::Both => true,
            Reach::Everywhere => self == Scope::All,
            Reach::Game => self == Scope::Game,
        }
    }
}

fn game_id(s: &State) -> Option<Uuid> {
    Uuid::parse_str(s.areas.discord.game.as_deref()?).ok()
}

pub fn reload(s: &mut State, scope: Scope) {
    // The save under way brings newer settings than this would.
    if scope.layer(s).saving {
        return;
    }
    let game = s.areas.discord.game.clone();
    let then = move |s: &mut State, answer: Result<Map<String, Value>, String>| {
        if scope == Scope::Game && s.areas.discord.game != game || scope.layer(s).saving {
            return;
        }
        match answer {
            Ok(map) => take(s, scope, map),
            Err(error) => scope.layer_mut(s).problem = Some(error),
        }
    };
    match (scope, game_id(s)) {
        (Scope::All, _) => s.ask(
            |backend| async move { backend.extension_config(EXTENSION.into()).await },
            move |s, answer| then(s, answer.map(|dto| object(dto.value))),
        ),
        (Scope::Game, Some(id)) => {
            s.ask(
                move |backend| async move {
                    backend.game_extension_settings(id, EXTENSION.into()).await
                },
                then,
            )
        }
        (Scope::Game, None) => then(s, Err("This game is only an example.".into())),
    }
}

pub(super) fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

/// Takes what the engine holds. Fields the player is typing in keep their text.
fn take(s: &mut State, scope: Scope, map: Map<String, Value>) {
    let layer = scope.layer_mut(s);
    let first = !std::mem::replace(&mut layer.loaded, true);
    layer.problem = None;
    layer.saved = map.clone();
    layer.now = map;
    settle(
        s,
        if first {
            Refill::All
        } else {
            Refill::Untouched
        },
    );
}

/// Works out the settings in effect again and brings the fields in line with them.
fn settle(s: &mut State, refill: Refill) {
    let store = &mut s.areas.discord;
    let all = in_effect(&store.all.now, None);
    let own = in_effect(&store.all.now, Some(&store.own.now));
    for (scope, shown) in [(Scope::All, all), (Scope::Game, own)] {
        let was = std::mem::replace(&mut scope.layer_mut(s).shown, shown);
        if refill != Refill::None {
            typed::fill(s, scope, &was, refill);
            links::fill(s, scope, &was, refill);
        }
    }
    let scope = s.areas.discord.preview.scope;
    preview::refresh(s, scope);
}

/// Changes the settings and saves them.
pub fn change(s: &mut State, scope: Scope, change: impl FnOnce(&mut Map<String, Value>)) {
    if !scope.layer(s).loaded {
        s.toast_bad("Not changed", "The Discord settings are not loaded yet.");
        return;
    }
    change(&mut scope.layer_mut(s).now);
    settle(s, Refill::Untouched);
    push(s, scope);
}

pub fn set(s: &mut State, scope: Scope, key: &str, value: Value) {
    change(s, scope, |map| {
        map.insert(key.into(), value);
    });
}

/// Makes the open game follow the general setting again.
pub fn follow(s: &mut State, key: &'static str) {
    typed::undo(s, Scope::Game, &[key]);
    change(s, Scope::Game, |map| {
        map.remove(key);
    });
}

fn push(s: &mut State, scope: Scope) {
    let layer = scope.layer_mut(s);
    if layer.saving {
        layer.again = true;
        return;
    }
    if layer.now == layer.saved {
        return;
    }
    layer.saving = true;
    let (map, game) = (layer.now.clone(), s.areas.discord.game.clone());
    let then = move |s: &mut State, answer: Result<Map<String, Value>, String>| {
        if scope == Scope::Game && s.areas.discord.game != game {
            if let Err(error) = answer {
                refused(s, error);
            }
            return;
        }
        saved(s, scope, answer);
    };
    match (scope, game_id(s)) {
        (Scope::All, _) => s.ask(
            |backend| async move {
                let value = Value::Object(map);
                backend.set_extension_config(EXTENSION.into(), value).await
            },
            move |s, answer| then(s, answer.map(|dto| object(dto.value))),
        ),
        (Scope::Game, Some(id)) => s.ask(
            move |backend| async move {
                let extension = EXTENSION.to_owned();
                backend
                    .set_game_extension_settings(id, extension, map)
                    .await
            },
            then,
        ),
        (Scope::Game, None) => then(s, Err("This game is only an example.".into())),
    }
}

fn saved(s: &mut State, scope: Scope, answer: Result<Map<String, Value>, String>) {
    let layer = scope.layer_mut(s);
    layer.saving = false;
    let again = std::mem::take(&mut layer.again);
    match answer {
        Ok(map) if again => {
            layer.saved = map;
            push(s, scope);
        }
        Ok(map) => {
            take(s, scope, map);
            status::look_later(s, status::AFTER_A_CHANGE);
        }
        Err(error) => {
            // Back to what the engine holds. What was typed stays, to be corrected.
            layer.now = layer.saved.clone();
            settle(s, Refill::None);
            refused(s, error);
        }
    }
}

fn refused(s: &mut State, error: String) {
    s.toast_bad("The Discord settings were not saved", error);
}

/// Leaves the open game. A change still waiting for its turn is sent first.
pub fn leave_game(s: &mut State) {
    let layer = std::mem::take(&mut s.areas.discord.own);
    if let (true, Some(id)) = (layer.again, game_id(s)) {
        s.ask(
            move |backend| async move {
                let extension = EXTENSION.to_owned();
                backend
                    .set_game_extension_settings(id, extension, layer.now)
                    .await
            },
            |s, answer| {
                if let Err(error) = answer {
                    refused(s, error);
                }
            },
        );
    }
    s.areas.discord.game = None;
    s.form.forget("discord.game.");
}

/// Shown in place of the settings until they are here.
pub fn waiting(s: &State, scope: Scope) -> Option<El> {
    let layer = scope.layer(s);
    if let Some(problem) = &layer.problem {
        let why = format!(
            "The Discord settings could not be read: {problem} If “lapis-discord” is missing on the Extensions page, install it there."
        );
        let again = word_button("discord-read-again", "Try again", move |s| reload(s, scope));
        return Some(
            section("Settings")
                .child(note(why))
                .child(row().child(again)),
        );
    }
    (!layer.loaded).then(|| section("Settings").child(note("Reading the Discord settings…")))
}
