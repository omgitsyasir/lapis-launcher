//! Discord presence: what friends see, for everything and per game.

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

/// Called when a game's Discord tab opens.
pub fn enter_game(_: &mut State, _: usize) {}

pub fn tab(_: &State, _: usize, _: f32) -> El {
    col()
}
