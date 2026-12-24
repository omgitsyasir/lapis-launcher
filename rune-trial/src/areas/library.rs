//! Filters, saved filters, selection and the library's own settings.

use lapis_engine::EngineEvent;
use rune::{El, col};

use crate::state::State;

#[derive(Default)]
pub struct Store {}

pub fn hear(_: &mut State, _: &EngineEvent) {}

pub fn settings(_: &State, _: f32) -> El {
    col()
}
