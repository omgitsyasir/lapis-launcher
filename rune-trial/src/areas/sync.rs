//! Sync remotes such as Google Drive, conflicts, devices and the Steam identity.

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

pub fn identity(_: &State, _: f32) -> El {
    col()
}
