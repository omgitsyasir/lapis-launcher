//! A small client of the Lapis local IPC, version 1 (`lapis-core/protocol/v1/lapis-ipc.md`):
//! `hello`, `sessionInfo`, and the `suspended` and `resumed` notifications. Everything else
//! the engine says is ignored.

mod client;
mod config;
mod lines;
mod wire;

#[cfg(all(test, windows))]
mod client_tests;

pub use client::{Stopped, Timing, run};
pub use config::Config;
pub use wire::SessionInfo;

/// What the HUD learns from the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Connected { game_id: String },
    Session(SessionInfo),
    Suspended(bool),
}
