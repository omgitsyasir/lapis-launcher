//! Editing a game: details, artwork, media, DLC, version, folder and removal.

use lapis_engine::EngineEvent;
use rune::{El, col};

use crate::state::State;

#[derive(Default)]
pub struct Store {}

pub fn hear(_: &mut State, _: &EngineEvent) {}

/// Called when a game's Edit tab opens.
pub fn enter_game(_: &mut State, _: usize) {}

pub fn tab(_: &State, _: usize, _: f32) -> El {
    col()
}
