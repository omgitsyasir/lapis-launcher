//! Asks the engine for what the pages of this area show.

use lapis_engine::EngineError;
use lapis_launcher_core::{Backend, engine_error};
use uuid::Uuid;

use super::shared::{Loaded, id_of, read};
use super::{GamePage, history, saves_page, steam, tree};
use crate::state::State;

/// How many saves of one game are listed.
const HISTORY: u32 = 25;

/// Points the page at a game; what was known of another one is dropped.
fn open(s: &mut State, index: usize) -> bool {
    let id = id_of(s, index);
    if s.areas.launch.game.id != id {
        s.areas.launch.game = GamePage {
            id,
            ..GamePage::default()
        };
        s.form.forget("launch.");
    }
    id.is_some()
}

pub fn enter_game(s: &mut State, index: usize) {
    if !open(s, index) {
        return;
    }
    emulator(s);
    pending(s);
    steam(s);
    read(
        s,
        |b, _| async move { b.get_identity().await },
        |page, answer| page.identity = answer,
    );
    enter(s);
}

/// The page's first tab says which emulator the game has.
pub fn enter_overview(s: &mut State, index: usize) {
    if open(s, index) {
        emulator(s);
    }
}

pub fn enter_saves_tab(s: &mut State, index: usize) {
    if !open(s, index) {
        return;
    }
    saves(s);
    steam(s);
    read(
        s,
        |b, _| async move { b.achievement_formats().await },
        |page, answer| page.formats = answer,
    );
}

/// The parts that are the same for every game.
pub fn enter(s: &mut State) {
    s.ask(
        |b| async move { b.processor_settings().await },
        |s, answer| s.areas.launch.tools = answer.map(|t| t.tools).into(),
    );
    s.ask(
        |b| async move { b.scripts_settings().await },
        |s, answer| s.areas.launch.scripts = answer.into(),
    );
    s.ask(
        |b| async move { b.emulator_saves_mode().await },
        |s, answer| s.areas.launch.shared_saves = answer.into(),
    );
}

pub fn enter_saves(s: &mut State) {
    s.ask(saves_page::load, |s, answer| {
        s.areas.launch.saves.take(answer.into());
    });
}

pub fn emulator(s: &mut State) {
    read(
        s,
        |b, id| async move { b.emulator_status(id).await },
        |page, answer| page.emulator = answer,
    );
    save_dir(s);
}

pub fn save_dir(s: &mut State) {
    read(
        s,
        |b, id| async move { b.emulator_save_dir(id).await },
        |page, answer| page.save_dir = answer,
    );
}

pub fn pending(s: &mut State) {
    read(
        s,
        |b, id| async move { b.pending_actions(id).await },
        |page, answer| page.pending = answer,
    );
}

/// The history, the files and the emulator's folder of the open game.
pub fn saves(s: &mut State) {
    history(s);
    save_dir(s);
    read(s, tree::load, |page, answer| page.tree = answer);
}

pub fn history(s: &mut State) {
    read(
        s,
        |b, id| async move {
            let lineage = b.save_history(id, HISTORY).await?;
            Ok(history::merge(lineage, b.save_nodes(id).await?))
        },
        |page, answer| page.history = answer,
    );
}

/// The store's facts change rarely, so one answer lasts while the game is open.
fn steam(s: &mut State) {
    if !matches!(s.areas.launch.game.steam, Loaded::Ready(_)) {
        read(s, steam::load, |page, answer| page.steam = answer);
    }
}

pub async fn game(backend: &Backend, id: Uuid) -> Result<lapis_engine::GameEntity, EngineError> {
    let found = backend.get_game(id).await?;
    found.ok_or_else(|| engine_error("game.notFound", "This game is no longer in your library."))
}

/// Slow file work on a thread meant for it.
pub async fn off<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, EngineError> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|e| engine_error("task.failed", e.to_string()))
}
