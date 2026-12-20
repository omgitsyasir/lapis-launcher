//! The folders that hold the library an emulator replaces. The emulator's settings are read
//! beside that library, so each such folder gets its own files.
//!
//! The folders come from the game's stored probe (`SteamworksInfo.libraries`, paths relative
//! to the install folder with `/`), not from a walk of the disk.
//!
//! Decision: a missing or stale probe is re-run rather than refused. Every game probed before
//! lapis-core's `libraries` field existed has `libraries: []`, and refusing would break the
//! refresh of existing bindings (after DLC or achievement changes) on upgrade. It cannot loop:
//! a fresh probe either has no Steamworks info or a non-empty `libraries`.

use std::collections::BTreeSet;

use lapis_engine::{EngineError, GameEntity, GameProbe, LapisEngine, ProbeTarget};

use crate::error::engine_error;

pub const MAX_DIRS: usize = 16;

/// What Lapis keeps in a game folder; never a target.
fn is_lapis_folder(name: &str) -> bool {
    name.to_lowercase().starts_with(".lapis")
}

/// Folders (relative with `/`, empty for the root) of the probe's `libraries` whose file name
/// is one of `targets`, ignoring case. Sorted and without repeats.
pub fn target_dirs(libraries: &[String], targets: &[String]) -> Result<Vec<String>, EngineError> {
    let wanted: Vec<String> = targets.iter().map(|t| t.to_lowercase()).collect();
    let mut found = BTreeSet::new();
    for library in libraries {
        if library.split('/').any(is_lapis_folder) {
            continue;
        }
        let (dir, name) = library.rsplit_once('/').unwrap_or(("", library));
        if wanted.contains(&name.to_lowercase()) {
            found.insert(dir.to_owned());
        }
    }
    if found.is_empty() {
        return Err(engine_error(
            "emulator.noTarget",
            "This game has no Steam API library for the emulator to replace.",
        ));
    }
    if found.len() > MAX_DIRS {
        return Err(engine_error(
            "emulator.tooManyTargets",
            "This game has too many folders with a Steam API library to bind safely.",
        ));
    }
    Ok(found.into_iter().collect())
}

/// Whether the stored probe cannot answer: there is none, or it found Steamworks but listed no
/// libraries (stored by a core that did not record them). A probe that found no Steamworks
/// library is an answer.
pub fn needs_probe(probe: Option<&GameProbe>) -> bool {
    match probe {
        None => true,
        Some(probe) => probe
            .steamworks
            .as_ref()
            .is_some_and(|info| info.libraries.is_empty()),
    }
}

/// The libraries the game's probe lists, probing once first when it cannot answer.
pub async fn probe_libraries(
    engine: &LapisEngine,
    game: &GameEntity,
) -> Result<Vec<String>, EngineError> {
    let fresh;
    let probe = if needs_probe(game.probe.as_ref()) {
        fresh = engine.probe_game_folder(ProbeTarget::Game(game.id)).await?;
        &fresh
    } else {
        match game.probe.as_ref() {
            Some(stored) => stored,
            None => return Ok(Vec::new()),
        }
    };
    Ok(probe
        .steamworks
        .as_ref()
        .map(|info| info.libraries.clone())
        .unwrap_or_default())
}

#[cfg(test)]
#[path = "emulator_targets_tests.rs"]
mod tests;
