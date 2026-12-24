//! How games start and how their saves are kept.
//!
//! `load` asks the engine for what the pages show; every other module is one card or dialog.

mod action_edit;
mod action_list;
mod actions;
mod args;
mod emulator;
mod emulator_bind;
mod events;
mod history;
mod hook_edit;
mod hooks;
mod how;
mod identity;
mod load;
mod metadata;
mod pending;
mod processor;
mod processor_work;
mod restore;
mod rule_edit;
mod rules;
mod saves_page;
mod shared;
mod steam;
mod suggest;
mod tested;
mod tool_form;
mod tool_presets;
mod tools;
mod tree;

use std::collections::{BTreeMap, HashMap, HashSet};

use lapis_domain::{ProcessorTool, ScriptsSettings};
use lapis_engine::{
    AchievementFormatDto, EmulatorSaveDir, EmulatorSaves, PendingActionDto, ScriptReport,
};
use lapis_launcher_core::{EmulatorStatus, Identity};
use rune::{El, col};
use uuid::Uuid;

use crate::state::State;
use crate::views::controls::note;
use shared::Loaded;

pub use emulator::in_short as emulator_in_short;
pub use events::{ended, hear, noticed};
pub use how::{ask as ask_how, menu as run_menu};
pub use load::{enter, enter_game, enter_overview, enter_saves, enter_saves_tab};
pub use metadata::refresh_button;
pub use saves_page::view as saves;
pub use shared::details as unfold;

/// What the Launch and Saves tabs know of the game that is open.
#[derive(Default)]
pub struct GamePage {
    id: Option<Uuid>,
    emulator: Loaded<EmulatorStatus>,
    save_dir: Loaded<EmulatorSaveDir>,
    identity: Loaded<Identity>,
    history: Loaded<Vec<history::Save>>,
    tree: Loaded<tree::Tree>,
    steam: Loaded<Option<steam::Facts>>,
    pending: Loaded<Vec<PendingActionDto>>,
    formats: Loaded<Vec<AchievementFormatDto>>,
    /// Only asked for when the player wants suggestions.
    suggested: Option<Loaded<Vec<suggest::Suggestion>>>,
    /// What testing a rule found, by the key of its row.
    tested: HashMap<String, Loaded<tested::Tested>>,
    attributes: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct Store {
    game: GamePage,
    tools: Loaded<Vec<ProcessorTool>>,
    scripts: Loaded<ScriptsSettings>,
    /// Whether emulated games share one save folder.
    shared_saves: Loaded<EmulatorSaves>,
    saves: saves_page::Page,
    /// Buttons whose work is under way.
    busy: HashSet<String>,
    /// Saves being fetched from another device: done and total bytes.
    fetching: HashMap<String, (u64, u64)>,
    /// Games whose executable is being processed.
    processing: HashSet<Uuid>,
    hook_tests: HashMap<String, Result<ScriptReport, String>>,
    how: how::Draft,
    action: action_edit::Draft,
    rule: rule_edit::Draft,
    hook: hook_edit::Draft,
    bind: emulator_bind::Draft,
}

const GAP: f32 = 16.0;
/// Two columns from here on.
const WIDE: f32 = 1180.0;

/// Cards in one column, or in two when there is room.
fn columns(
    room: f32,
    left: impl IntoIterator<Item = Option<El>>,
    right: impl IntoIterator<Item = Option<El>>,
) -> El {
    let stack = |cards: Vec<Option<El>>, width: f32| {
        let stack = col().w(width).gap(GAP);
        let cards = cards.into_iter().flatten();
        cards.fold(stack, |stack, card| stack.child(card))
    };
    let (left, right): (Vec<_>, Vec<_>) = (left.into_iter().collect(), right.into_iter().collect());
    if room < WIDE {
        return stack(left.into_iter().chain(right).collect(), room);
    }
    let each = (room - GAP) / 2.0;
    rune::row()
        .w_full()
        .gap(GAP)
        .items_start()
        .child(stack(left, each))
        .child(stack(right, each))
}

/// Why a tab has nothing to show, when it has not.
fn absent(s: &State, index: usize) -> Option<El> {
    if s.entity(index).is_some() {
        return None;
    }
    Some(match &s.live.closed {
        Some(why) => shared::warning(crate::theme::amber(), why),
        None if shared::id_of(s, index).is_none() => {
            note("This is a made-up demo game, so there is nothing to set up.")
        }
        None => note("Opening your library…"),
    })
}

pub fn tab(s: &State, index: usize, room: f32) -> El {
    if let Some(note) = absent(s, index) {
        return note;
    }
    let left = [
        pending::card(s, index),
        Some(actions::card(s, index)),
        Some(hooks::game_card(s, index)),
        steam::launch_card(s, index),
    ];
    let right = [
        Some(emulator::card(s, index)),
        Some(processor::card(s, index)),
        Some(identity::card(s, index)),
        steam::builds_card(s),
    ];
    columns(room, left, right)
}

pub fn saves_tab(s: &State, index: usize, room: f32) -> El {
    if let Some(note) = absent(s, index) {
        return note;
    }
    let left = [Some(history::card(s, index)), Some(tree::card(s))];
    let right = [
        Some(rules::card(s, index)),
        Some(emulator::saves_card(s, index)),
        steam::saves_card(s, index),
    ];
    columns(room, left, right)
}

pub fn settings(s: &State, _: f32) -> El {
    col()
        .w_full()
        .gap(GAP)
        .child(emulator::mode_card(s))
        .child(hooks::global_card(s))
        .child(tools::card(s))
        .child(tool_form::card(s))
        .child(tool_presets::card(s))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
