//! Building an emulator binding and keeping it current. Only a pack that declares
//! `overlay.prepare` can be bound: it stages its own settings at launch, so its binding
//! carries no files. An older pack is refused with `emulator.packageTooOld`.

use lapis_engine::{EngineError, LapisEngine, OverlayBinding};
use uuid::Uuid;

use crate::emulator_binding::{
    EmulatorCandidate, app_id_from_canonical, candidate, is_emulator, known_game, merge,
    not_usable, overview_and_registry, package_too_old, same, targets_of, valid_app_id,
};
use crate::emulator_conflicts;
use crate::emulator_targets::{probe_libraries, target_dirs};
use crate::error::engine_error;
use crate::play_info::play_info;

/// Shown for a binding whose pack writes its own settings.
pub const PREPARE_NOTE: &str = "The emulator writes its settings at launch.";

/// Where a binding made before packs prepared their own settings kept its app id.
const APP_ID_FILE: &str = "steam_settings/steam_appid.txt";

/// The app id an old binding was made with, read back from its stale files.
pub fn app_id_in_files(binding: &OverlayBinding) -> Option<String> {
    binding
        .extra_files
        .iter()
        .find(|f| f.path == APP_ID_FILE || f.path.ends_with(&format!("/{APP_ID_FILE}")))
        .map(|f| f.text.trim().to_owned())
        .filter(|id| valid_app_id(id))
}

/// What a refresh does with the emulator binding the game has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefreshStep {
    /// Leave it as it is; nothing is written.
    Keep,
    /// Store this binding instead (a prepare pack's, without the stale files), after relinking
    /// the game to `relink_to` so the app id the files held is not lost.
    Strip {
        binding: OverlayBinding,
        relink_to: Option<String>,
    },
    /// The stale files hold app id `files` but the game is already `existing` in the
    /// namespace: nothing is changed and the launch is refused until the player chooses.
    Conflict { existing: String, files: String },
    /// The pack does not prepare its own settings: launching is refused.
    TooOld,
}

/// `canonical` is the game's canonical id; `emulates` the pack's namespace (`steam`).
pub fn refresh_step(
    bound: &OverlayBinding,
    prepare: bool,
    canonical: &str,
    emulates: Option<&str>,
) -> RefreshStep {
    if !prepare {
        return RefreshStep::TooOld;
    }
    if bound.extra_files.is_empty() {
        return RefreshStep::Keep;
    }
    // The same decision as bind, never replacing an id the game already has.
    let relink_to = match (emulates, app_id_in_files(bound)) {
        (Some(namespace), Some(files)) => {
            match relink_decision(canonical, namespace, &files, false) {
                RelinkDecision::Keep => None,
                RelinkDecision::Relink(to) => Some(to),
                RelinkDecision::Conflict(existing) => {
                    return RefreshStep::Conflict { existing, files };
                }
            }
        }
        _ => None,
    };
    RefreshStep::Strip {
        binding: OverlayBinding {
            extension_id: bound.extension_id.clone(),
            confirmed: bound.confirmed,
            extra_files: Vec::new(),
        },
        relink_to,
    }
}

/// What binding does to the game's canonical id so the emulator's app id matches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelinkDecision {
    Keep,
    /// Relink the game to this canonical id first.
    Relink(String),
    /// The game already has this other app id in the namespace and `relink` was not given.
    Conflict(String),
}

pub fn relink_decision(
    canonical: &str,
    namespace: &str,
    typed: &str,
    relink: bool,
) -> RelinkDecision {
    match app_id_from_canonical(canonical, namespace) {
        Some(existing) if existing == typed => RelinkDecision::Keep,
        Some(existing) if !relink => RelinkDecision::Conflict(existing),
        _ => RelinkDecision::Relink(format!("{namespace}:{typed}")),
    }
}

/// The binding of a prepare pack: no files, and the relink it needs. The app id was checked.
pub fn prepared(
    extension_id: &str,
    emulates: Option<&str>,
    canonical: &str,
    app_id: &str,
    relink: bool,
) -> Result<Built, EngineError> {
    let relink_to = match emulates {
        Some(namespace) => match relink_decision(canonical, namespace, app_id, relink) {
            RelinkDecision::Keep => None,
            RelinkDecision::Relink(to) => Some(to),
            RelinkDecision::Conflict(existing) => {
                let message =
                    format!("This game is {namespace}:{existing}; you chose {namespace}:{app_id}.");
                return Err(engine_error("emulator.appIdConflict", message));
            }
        },
        None => None,
    };
    Ok(Built {
        binding: OverlayBinding {
            extension_id: extension_id.to_owned(),
            confirmed: true,
            extra_files: Vec::new(),
        },
        relink_to,
    })
}

/// A binding, and the canonical id the game must take before it is stored.
pub struct Built {
    pub binding: OverlayBinding,
    pub relink_to: Option<String>,
}

/// The binding for `app_id` (already checked); nothing is stored. `relink` lets a different
/// app id the game already has be replaced.
pub async fn build(
    engine: &LapisEngine,
    game_id: Uuid,
    extension_id: &str,
    app_id: &str,
    relink: bool,
) -> Result<Built, EngineError> {
    let game = known_game(engine, game_id).await?;
    if game.install_dir.is_none() {
        return Err(engine_error(
            "emulator.notInstalled",
            "Install the game before binding an emulator.",
        ));
    }
    let blocked = play_info(&game).overlay_blocked;
    if !blocked.is_empty() {
        let message = format!(
            "This game's protection rules out an emulator ({}).",
            blocked.join("; ")
        );
        return Err(engine_error("emulator.protected", message));
    }
    let (overview, registry) = overview_and_registry(engine).await?;
    let extension = overview
        .extensions
        .iter()
        .find(|e| same(&e.id, extension_id))
        .ok_or_else(|| engine_error("extension.notFound", "That extension is not installed."))?;
    if !is_emulator(extension, &registry) {
        return Err(engine_error(
            "extension.notOverlay",
            "That extension is not an emulator.",
        ));
    }
    let chosen = candidate(extension, &registry);
    if !chosen.usable {
        return Err(not_usable(extension, &chosen));
    }
    let libraries = probe_libraries(engine, &game).await?;
    // The pack stages its own files; this only refuses a game with no library to replace.
    target_dirs(&libraries, &targets_of(Some(&chosen)))?;
    let conflicts = match game.install_dir.as_deref() {
        Some(dir) => emulator_conflicts::scan(dir, &libraries),
        None => Vec::new(),
    };
    if !conflicts.is_empty() {
        return Err(existing_crack_error(&conflicts, false));
    }
    let canonical = game.canonical_id.to_string();
    prepared(
        &extension.id,
        chosen.emulates.as_deref(),
        &canonical,
        app_id.trim(),
        relink,
    )
}

/// Foreign emulator or crack files in the game folder, looked for in the root and beside
/// each library the stored probe names (or only the root when the probe fails).
pub(crate) async fn conflicts_of(
    engine: &LapisEngine,
    game: &lapis_engine::GameEntity,
) -> Vec<String> {
    let Some(dir) = game.install_dir.as_deref() else {
        return Vec::new();
    };
    match probe_libraries(engine, game).await {
        Ok(libraries) => emulator_conflicts::scan(dir, &libraries),
        Err(_) => emulator_conflicts::scan(dir, &[]),
    }
}

/// Refused binding or launch because the game already ships another Steam emulator or crack.
pub(crate) fn existing_crack_error(conflicts: &[String], bound: bool) -> EngineError {
    let names = conflicts.join(", ");
    let message = if bound {
        format!(
            "This game already ships its own Steam emulator or crack ({names}). It cannot \
             launch with the Lapis emulator bound: unbind it under Edit > Emulator (or Saves \
             & Launch) to play the game as it is."
        )
    } else {
        format!(
            "This game already ships its own Steam emulator or crack ({names}). Binding the \
             Lapis emulator would replace those files and can crash the game, so it is \
             refused; remove them first to bind it."
        )
    };
    engine_error("emulator.existingCrack", message)
}

/// Looks at the emulator binding a game has before it launches. A prepare pack's stale files
/// (from before packs prepared their own settings) are dropped once, after the game is
/// relinked to the app id they held when it has none in the namespace (a `local:` game);
/// when it has a different one the files stay and the launch fails with
/// `emulator.appIdConflict`. A bound pack that does not prepare makes the launch fail with
/// `emulator.packageTooOld`. No emulator binding: nothing to do.
pub async fn refresh(engine: &LapisEngine, game_id: Uuid) -> Result<(), EngineError> {
    let existing = engine.game_overlays(game_id).await?;
    if existing.is_empty() {
        return Ok(());
    }
    let (overview, registry) = overview_and_registry(engine).await?;
    let list = crate::emulator_binding::candidates(&overview, &registry);
    let ids = crate::emulator_binding::emulator_ids(&overview, &registry);
    let bound = existing
        .iter()
        .find(|b| ids.iter().any(|id| same(id, &b.extension_id)));
    let Some(bound) = bound else { return Ok(()) };
    let game = known_game(engine, game_id).await?;
    let conflicts = conflicts_of(engine, &game).await;
    if !conflicts.is_empty() {
        return Err(existing_crack_error(&conflicts, true));
    }
    let pack = list
        .iter()
        .find(|c: &&EmulatorCandidate| same(&c.id, &bound.extension_id));
    let prepare = pack.is_some_and(|c| c.prepare);
    let emulates = pack.and_then(|c| c.emulates.as_deref());
    let canonical = game.canonical_id.to_string();
    let replacement = match refresh_step(bound, prepare, &canonical, emulates) {
        RefreshStep::Keep => return Ok(()),
        RefreshStep::Strip { binding, relink_to } => {
            if let Some(to) = relink_to {
                engine.relink_game(game_id, to).await?;
            }
            binding
        }
        RefreshStep::Conflict { existing, files } => {
            let namespace = emulates.unwrap_or("steam");
            let message = format!(
                "This game is {namespace}:{existing}, but its emulator was bound with \
                 {namespace}:{files}. Bind the emulator again to choose one."
            );
            return Err(engine_error("emulator.appIdConflict", message));
        }
        RefreshStep::TooOld => return Err(package_too_old()),
    };
    engine
        .set_game_overlays(game_id, merge(existing, &ids, Some(replacement)))
        .await
}

#[cfg(test)]
#[path = "emulator_build_tests.rs"]
mod tests;
