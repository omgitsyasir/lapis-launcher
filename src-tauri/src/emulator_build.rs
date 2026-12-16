//! Building an emulator binding and keeping it current. A pack that declares
//! `overlay.prepare` stages its own settings at launch, so its binding carries no files; any
//! other pack gets the files the launcher generates (the legacy path, see `emulator_files`).

use std::path::Path;

use lapis_engine::{EngineError, LapisEngine, OverlayBinding};
use uuid::Uuid;

use crate::emulator_binding::{
    candidate, is_emulator, known_game, merge, not_usable, overview_and_registry, same, targets_of,
    EmulatorCandidate,
};
use crate::emulator_files::{
    app_id_from_canonical, app_id_of, generate, valid_app_id, EmulatorInputs,
};
use crate::emulator_targets::{probe_libraries, target_dirs};
use crate::identity_store::load_or_create;
use crate::library_edit::error;
use crate::play_info::play_info;

/// Shown for a binding whose pack writes its own settings.
pub const PREPARE_NOTE: &str = "The emulator writes its settings at launch.";

/// What a refresh does with the emulator binding the game has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefreshStep {
    /// Leave it as it is; nothing is written.
    Keep,
    /// Store this binding instead (a prepare pack's, without the stale files).
    Strip(OverlayBinding),
    /// Rebuild it with this app id.
    Rebuild(String),
}

pub fn refresh_step(bound: &OverlayBinding, prepare: bool) -> RefreshStep {
    if prepare {
        if bound.extra_files.is_empty() {
            return RefreshStep::Keep;
        }
        return RefreshStep::Strip(OverlayBinding {
            extension_id: bound.extension_id.clone(),
            confirmed: bound.confirmed,
            extra_files: Vec::new(),
        });
    }
    match app_id_of(bound) {
        Some(app_id) => RefreshStep::Rebuild(app_id),
        None => RefreshStep::Keep,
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

fn invalid_app_id() -> EngineError {
    error("emulator.invalidAppId", "A Steam app id is 1 to 10 digits.")
}

/// The binding of a prepare pack: no files, the app id checked, and the relink it needs.
pub fn prepared(
    extension_id: &str,
    emulates: Option<&str>,
    canonical: &str,
    app_id: &str,
    relink: bool,
) -> Result<Built, EngineError> {
    if !valid_app_id(app_id) {
        return Err(invalid_app_id());
    }
    let relink_to = match emulates {
        Some(namespace) => match relink_decision(canonical, namespace, app_id, relink) {
            RelinkDecision::Keep => None,
            RelinkDecision::Relink(to) => Some(to),
            RelinkDecision::Conflict(existing) => {
                let message =
                    format!("This game is {namespace}:{existing}; you chose {namespace}:{app_id}.");
                return Err(error("emulator.appIdConflict", &message));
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

/// The binding for `app_id`; nothing is stored. `relink` only matters for a prepare pack.
pub async fn build(
    engine: &LapisEngine,
    data_dir: &Path,
    game_id: Uuid,
    extension_id: &str,
    app_id: &str,
    relink: bool,
) -> Result<Built, EngineError> {
    let game = known_game(engine, game_id).await?;
    if game.install_dir.is_none() {
        return Err(error(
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
        return Err(error("emulator.protected", &message));
    }
    let (overview, registry) = overview_and_registry(engine).await?;
    let extension = overview
        .extensions
        .iter()
        .find(|e| same(&e.id, extension_id))
        .ok_or_else(|| error("extension.notFound", "That extension is not installed."))?;
    if !is_emulator(extension, &registry) {
        return Err(error(
            "extension.notOverlay",
            "That extension is not an emulator.",
        ));
    }
    let chosen = candidate(extension, &registry);
    if !chosen.usable {
        return Err(not_usable(extension));
    }
    let libraries = probe_libraries(engine, &game).await?;
    let dirs = target_dirs(&libraries, &targets_of(Some(&chosen)))?;
    let identity = load_or_create(engine, data_dir).await?;
    let app_id = app_id.trim().to_owned();
    if chosen.prepare {
        let canonical = game.canonical_id.to_string();
        return prepared(
            &extension.id,
            chosen.emulates.as_deref(),
            &canonical,
            &app_id,
            relink,
        );
    }
    // Without a namespace there is no way to read app ids out of canonical ids.
    let owned_dlc = match chosen.emulates.as_deref() {
        Some(namespace) => game
            .dlc
            .iter()
            .filter(|d| d.owned)
            .filter_map(|d| {
                let canonical = d.canonical_id.as_ref()?.to_string();
                Some((
                    app_id_from_canonical(&canonical, namespace)?,
                    d.name.clone(),
                ))
            })
            .collect(),
        None => Vec::new(),
    };
    let achievements = engine
        .achievements(game_id)
        .await?
        .into_iter()
        .map(|a| {
            (
                a.definition.api_name,
                a.definition.name,
                a.definition.description,
                a.definition.hidden,
            )
        })
        .collect();
    let generated = generate(&EmulatorInputs {
        app_id,
        identity,
        owned_dlc,
        achievements,
        dirs,
    })?;
    Ok(Built {
        binding: OverlayBinding {
            extension_id: extension.id.clone(),
            confirmed: true,
            extra_files: generated.files,
        },
        relink_to: None,
    })
}

/// Brings an existing emulator binding up to date: rebuilt from the current identity, DLC and
/// achievements, or (for a prepare pack) left alone once its stale files are gone.
/// No emulator binding: nothing to do.
pub async fn refresh(
    engine: &LapisEngine,
    data_dir: &Path,
    game_id: Uuid,
) -> Result<(), EngineError> {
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
    let prepare = list
        .iter()
        .find(|c: &&EmulatorCandidate| same(&c.id, &bound.extension_id))
        .is_some_and(|c| c.prepare);
    let replacement = match refresh_step(bound, prepare) {
        RefreshStep::Keep => return Ok(()),
        RefreshStep::Strip(stripped) => stripped,
        RefreshStep::Rebuild(app_id) => {
            build(
                engine,
                data_dir,
                game_id,
                &bound.extension_id,
                &app_id,
                false,
            )
            .await?
            .binding
        }
    };
    engine
        .set_game_overlays(game_id, merge(existing, &ids, Some(replacement)))
        .await
}

#[cfg(test)]
#[path = "emulator_build_tests.rs"]
mod tests;
