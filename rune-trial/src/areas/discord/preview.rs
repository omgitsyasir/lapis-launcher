//! The card friends would see, kept in step with every choice and keystroke.

use serde_json::Value;

use super::{Scope, typed};
use crate::logic::discord_activity::{PreviewOptions, PreviewOutput};
use crate::logic::discord_config::load;
use crate::logic::discord_facts::{PreviewFacts, facts_from_game, sample_facts};
use crate::logic::discord_preview::render_presence;
use crate::state::State;

/// Longer than any time after which the card may hide.
const AWAY: u64 = 1441 * 60;

pub struct Preview {
    /// The settings that shape it.
    pub scope: Scope,
    /// A sample, a library id, or empty for the game being played or last played.
    pub pick: String,
    pub unfocused: bool,
    pub away: bool,
    pub private: bool,
    pub unreadable: bool,
    pub out: PreviewOutput,
    /// The library game it is about, by its place on the shelf.
    pub game: Option<usize>,
    /// The engine had not told about the game yet when this was drawn.
    pub waits_for: Option<String>,
    /// Unlocked and total achievements of the library game with this id.
    counts: Option<(String, Option<(u32, u32)>)>,
}

impl Default for Preview {
    fn default() -> Preview {
        Preview {
            scope: Scope::All,
            pick: String::new(),
            unfocused: false,
            away: false,
            private: false,
            unreadable: false,
            out: PreviewOutput::default(),
            game: None,
            waits_for: None,
            counts: None,
        }
    }
}

/// The game being played, else the one last played.
pub fn likely(s: &State) -> Option<usize> {
    let running = s.games.iter().position(|g| s.run(g).is_some());
    running.or_else(|| {
        let played = s.games.iter().enumerate();
        let played = played.filter_map(|(at, g)| Some((g.days_ago?, at)));
        played.min().map(|(_, at)| at)
    })
}

fn subject(s: &State, scope: Scope) -> Option<usize> {
    let pick = match scope {
        Scope::All => s.areas.discord.preview.pick.as_str(),
        Scope::Game => s.areas.discord.game.as_deref()?,
    };
    if pick.is_empty() {
        return likely(s);
    }
    s.games.iter().position(|g| g.record() == pick)
}

/// What the extension would know about the game or sample.
fn facts(s: &State, scope: Scope) -> (PreviewFacts, Option<usize>) {
    let store = &s.areas.discord;
    let device = store.device.as_deref();
    let Some(at) = subject(s, scope) else {
        let sample = match store.preview.pick.as_str() {
            "" => "hollow-knight",
            sample => sample,
        };
        return (sample_facts(sample, device).unwrap_or_default(), None);
    };
    let game = &s.games[at];
    let mut facts = match s.entities.get(game.record()) {
        Some(entity) => facts_from_game(entity, device),
        // Until the engine has told about it, or for an invented game.
        None => PreviewFacts {
            title: game.title.clone(),
            tags: game.meta.tags.clone(),
            status: Some("In game".into()),
            device: device.map(str::to_owned),
            focused: Some(true),
            playtime_seconds: game.seconds,
            elapsed_seconds: 25 * 60,
            ..PreviewFacts::default()
        },
    };
    facts.achievements = match &store.preview.counts {
        Some((id, counts)) if id == game.record() => *counts,
        _ => None,
    };
    (facts, Some(at))
}

/// Draws the card anew from the settings, the typed texts and the pretended situation.
pub fn refresh(s: &mut State, scope: Scope) {
    let (typed, wrong) = typed::read(s, scope);
    let mut map = scope.layer(s).shown.clone();
    let layer = scope.layer_mut(s);
    layer.typed = typed.keys().cloned().collect();
    layer.wrong = wrong;
    map.extend(typed);
    if s.areas.discord.preview.scope != scope {
        return;
    }
    let (mut facts, game) = facts(s, scope);
    let preview = &mut s.areas.discord.preview;
    if preview.unfocused {
        facts.focused = Some(false);
    }
    if preview.away {
        facts.idle_seconds = AWAY;
    }
    facts.play_privately = preview.private;
    facts.unreadable = preview.unreadable;
    let options = PreviewOptions::of(&map);
    let form = load(&Value::Object(map)).form;
    preview.out = render_presence(&form, &facts, &options);
    preview.game = game;
    let id = game.map(|at| s.games[at].record().to_owned());
    count_achievements(s, id.as_deref());
    s.areas.discord.preview.waits_for = id.filter(|id| !s.entities.contains_key(id));
}

/// The engine tells about the library a moment after it opened.
pub fn catch_up(s: &mut State) -> bool {
    let preview = &s.areas.discord.preview;
    let told = preview.waits_for.as_ref();
    if !told.is_some_and(|id| s.entities.contains_key(id)) {
        return false;
    }
    refresh(s, preview.scope);
    true
}

/// Reads how many achievements the game has, once per game.
fn count_achievements(s: &mut State, game: Option<&str>) {
    let Some(game) = game else { return };
    let preview = &mut s.areas.discord.preview;
    if preview.counts.as_ref().is_some_and(|(id, _)| id == game) {
        return;
    }
    let id = game.to_owned();
    preview.counts = Some((id.clone(), None));
    s.aside(
        move || (super::recent::achievements(&id), id),
        |s, (counts, id)| {
            let preview = &mut s.areas.discord.preview;
            if counts.is_some() && preview.counts.as_ref().is_some_and(|(at, _)| *at == id) {
                preview.counts = Some((id, counts));
                let scope = preview.scope;
                refresh(s, scope);
            }
        },
    );
}

/// The names the card wears: the player's and the device's.
pub fn load_people(s: &mut State) {
    s.ask(
        |backend| async move {
            let player = backend.get_identity().await.ok().map(|i| i.account_name);
            let devices = backend.devices().await.unwrap_or_default();
            let device = devices.into_iter().find(|d| d.is_this_device);
            let version = backend.app_info().await.ok().map(|info| info.version);
            Ok((player, device.map(|d| d.name), version))
        },
        |s, answer: Result<_, String>| {
            // The card does without them.
            let Ok((player, device, version)) = answer else {
                return;
            };
            let store = &mut s.areas.discord;
            store.player = player.filter(|name| !name.trim().is_empty());
            (store.device, store.version) = (device, version);
            let scope = store.preview.scope;
            refresh(s, scope);
        },
    );
}
