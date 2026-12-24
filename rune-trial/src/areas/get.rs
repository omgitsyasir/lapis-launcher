//! Getting games: search, adding, installing, transfers and extensions.

use lapis_engine::EngineEvent;
use rune::{El, col};

use crate::state::State;

#[derive(Default)]
pub struct Store {}

pub fn hear(_: &mut State, _: &EngineEvent) {}

pub fn settings(_: &State, _: f32) -> El {
    col()
}

pub fn enter_add(_: &mut State) {}

pub fn add(_: &State, _: f32) -> El {
    col()
}

pub fn enter_transfers(_: &mut State) {}

pub fn transfers(_: &State, _: f32) -> El {
    col()
}
