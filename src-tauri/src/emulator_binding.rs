//! Binding a storefront emulator pack to a game: which installed packs can be one, building the
//! overlay binding with its generated settings, and keeping it current.
//!
//! An "emulator" is an installed extension of kind Overlay whose pack has the role `emulator`.
//! The role is the registry's (`overlay[]` entry of the extension); a pack the registry does
//! not list (disabled, or with a problem) is judged by its manifest. The key's name means
//! nothing. The engine applies the pack at launch; this module only decides what extra files
//! go with it and where.

use std::path::Path;

use lapis_engine::{
    EngineError, ExtensionKind, ExtensionsOverview, GameEntity, InstalledExtension, LapisEngine,
    OverlayBinding, OverlayRole, RegistryDto,
};
use serde::Serialize;
use uuid::Uuid;

use crate::emulator_build::build;
use crate::library_edit::error;
use crate::overlay_rules::read_overlay_rules;

const FALLBACK_TARGETS: [&str; 3] = ["steam_api64.dll", "steam_api.dll", "libsteam_api.so"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmulatorCandidate {
    pub id: String,
    pub display_name: String,
    pub version: String,
    pub enabled: bool,
    pub problem: Option<String>,
    /// Enabled with no problem: the engine will apply it.
    pub usable: bool,
    pub replaces: Vec<String>,
    pub adds: Vec<String>,
    pub rules_readable: bool,
    /// The canonical-id namespace the pack stands in for (`steam`); app ids come from it.
    pub emulates: Option<String>,
    /// The pack stages its own settings at launch; its binding carries no files. From the
    /// registry's capability (`prepare`); `prepareOptional` is not surfaced.
    pub prepare: bool,
}

/// The registry's overlay entry of the extension, if it lists one.
fn listed<'a>(
    extension: &InstalledExtension,
    registry: &'a RegistryDto,
) -> Option<&'a lapis_engine::CapabilityDto> {
    registry
        .overlay
        .iter()
        .find(|c| same(&c.extension_id, &extension.id))
}

pub fn is_emulator(extension: &InstalledExtension, registry: &RegistryDto) -> bool {
    if extension.kind != ExtensionKind::Overlay {
        return false;
    }
    match listed(extension, registry) {
        Some(entry) => entry.role == Some(OverlayRole::Emulator),
        None => read_overlay_rules(&extension.folder).role == OverlayRole::Emulator,
    }
}

pub(crate) fn candidate(
    extension: &InstalledExtension,
    registry: &RegistryDto,
) -> EmulatorCandidate {
    let rules = read_overlay_rules(&extension.folder);
    let emulates = match listed(extension, registry) {
        Some(entry) => entry.emulates.clone(),
        None => rules.emulates.clone(),
    };
    // An overlay entry always carries `prepare`; absent means not an overlay pack.
    let prepare = match listed(extension, registry) {
        Some(entry) => entry.prepare.unwrap_or(false),
        None => rules.prepare,
    };
    let usable = extension.enabled && extension.problem.is_none();
    EmulatorCandidate {
        id: extension.id.clone(),
        display_name: extension.display_name.clone(),
        version: extension.version.clone(),
        enabled: extension.enabled,
        problem: extension.problem.clone(),
        usable,
        replaces: rules.replace_targets,
        adds: rules.adds,
        rules_readable: rules.readable,
        emulates,
        prepare,
    }
}

pub fn candidates(overview: &ExtensionsOverview, registry: &RegistryDto) -> Vec<EmulatorCandidate> {
    overview
        .extensions
        .iter()
        .filter(|e| is_emulator(e, registry))
        .map(|e| candidate(e, registry))
        .collect()
}

pub(crate) fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// The game's bindings without any emulator's, then `new` last.
pub fn merge(
    existing: Vec<OverlayBinding>,
    emulator_ids: &[String],
    new: Option<OverlayBinding>,
) -> Vec<OverlayBinding> {
    let mut kept: Vec<OverlayBinding> = existing
        .into_iter()
        .filter(|b| !emulator_ids.iter().any(|id| same(id, &b.extension_id)))
        .collect();
    kept.extend(new);
    kept
}

pub(crate) fn emulator_ids(overview: &ExtensionsOverview, registry: &RegistryDto) -> Vec<String> {
    overview
        .extensions
        .iter()
        .filter(|e| is_emulator(e, registry))
        .map(|e| e.id.clone())
        .collect()
}

pub(crate) async fn overview_and_registry(
    engine: &LapisEngine,
) -> Result<(ExtensionsOverview, RegistryDto), EngineError> {
    Ok((engine.extensions().await?, engine.registry().await?))
}

/// The ids of every emulator pack.
pub(crate) async fn current_emulator_ids(engine: &LapisEngine) -> Result<Vec<String>, EngineError> {
    let (overview, registry) = overview_and_registry(engine).await?;
    Ok(emulator_ids(&overview, &registry))
}

pub(crate) fn targets_of(candidate: Option<&EmulatorCandidate>) -> Vec<String> {
    match candidate {
        Some(c) if !c.replaces.is_empty() => c.replaces.clone(),
        _ => FALLBACK_TARGETS.iter().map(|t| (*t).to_owned()).collect(),
    }
}

pub(crate) async fn known_game(engine: &LapisEngine, id: Uuid) -> Result<GameEntity, EngineError> {
    engine
        .game(id)
        .await?
        .ok_or_else(|| error("game.notFound", "No such game."))
}

pub(crate) fn not_usable(extension: &InstalledExtension) -> EngineError {
    let message = extension
        .problem
        .clone()
        .unwrap_or_else(|| "Enable this emulator in Extensions first.".to_owned());
    error("extension.notUsable", &message)
}

/// Stores the emulator binding for the game, replacing any other emulator's. A prepare pack
/// may first relink the game so its canonical id carries the chosen app id.
pub async fn bind(
    engine: &LapisEngine,
    data_dir: &Path,
    game_id: Uuid,
    extension_id: &str,
    app_id: &str,
    confirmed: bool,
    relink: bool,
) -> Result<(), EngineError> {
    if !confirmed {
        return Err(error(
            "emulator.notConfirmed",
            "Confirm what the emulator will change first.",
        ));
    }
    let built = build(engine, data_dir, game_id, extension_id, app_id, relink).await?;
    // Checked first; the game changes only when the binding is certain to follow.
    if let Some(to) = built.relink_to {
        engine.relink_game(game_id, to).await?;
    }
    let ids = current_emulator_ids(engine).await?;
    let existing = engine.game_overlays(game_id).await?;
    engine
        .set_game_overlays(game_id, merge(existing, &ids, Some(built.binding)))
        .await
}

pub async fn clear(engine: &LapisEngine, game_id: Uuid) -> Result<(), EngineError> {
    let ids = current_emulator_ids(engine).await?;
    let existing = engine.game_overlays(game_id).await?;
    engine
        .set_game_overlays(game_id, merge(existing, &ids, None))
        .await
}

#[cfg(test)]
#[path = "emulator_binding_tests.rs"]
mod tests;
