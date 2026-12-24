//! How games start: options, emulators, processors, scripts, saves.

use lapis_engine::EngineEvent;
use rune::{El, col};

use crate::state::State;

#[derive(Default)]
pub struct Store {}

pub fn hear(_: &mut State, _: &EngineEvent) {}

pub fn enter(_: &mut State) {}

pub fn settings(_: &State, _: f32) -> El {
    col()
}

/// Called when a game's Launch tab opens.
pub fn enter_game(_: &mut State, _: usize) {}

pub fn tab(_: &State, _: usize, _: f32) -> El {
    col()
}

/// Called when a game's Saves tab opens.
pub fn enter_saves_tab(_: &mut State, _: usize) {}

pub fn saves_tab(_: &State, _: usize, _: f32) -> El {
    col()
}

pub fn enter_saves(_: &mut State) {}

pub fn saves(_: &State, _: f32) -> El {
    col()
}
