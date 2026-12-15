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

use crate::emulator_files::{app_id_from_canonical, app_id_of, generate, EmulatorInputs};
use crate::emulator_targets::{probe_libraries, target_dirs};
use crate::identity_store::load_or_create;
use crate::library_edit::error;
use crate::overlay_rules::read_overlay_rules;
use crate::play_info::play_info;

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

fn candidate(extension: &InstalledExtension, registry: &RegistryDto) -> EmulatorCandidate {
    let rules = read_overlay_rules(&extension.folder);
    let emulates = match listed(extension, registry) {
        Some(entry) => entry.emulates.clone(),
        None => rules.emulates.clone(),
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

fn not_usable(extension: &InstalledExtension) -> EngineError {
    let message = extension
        .problem
        .clone()
        .unwrap_or_else(|| "Enable this emulator in Extensions first.".to_owned());
    error("extension.notUsable", &message)
}

/// The binding for `app_id`, with its settings files; nothing is stored.
pub async fn build(
    engine: &LapisEngine,
    data_dir: &Path,
    game_id: Uuid,
    extension_id: &str,
    app_id: &str,
) -> Result<OverlayBinding, EngineError> {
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
        app_id: app_id.trim().to_owned(),
        identity,
        owned_dlc,
        achievements,
        dirs,
    })?;
    Ok(OverlayBinding {
        extension_id: extension.id.clone(),
        confirmed: true,
        extra_files: generated.files,
    })
}

/// Rebuilds an existing emulator binding from the current identity, DLC and achievements.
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
    let ids = current_emulator_ids(engine).await?;
    let bound = existing
        .iter()
        .find(|b| ids.iter().any(|id| same(id, &b.extension_id)));
    let Some(bound) = bound else { return Ok(()) };
    let Some(app_id) = app_id_of(bound) else {
        return Ok(());
    };
    let rebuilt = build(engine, data_dir, game_id, &bound.extension_id, &app_id).await?;
    engine
        .set_game_overlays(game_id, merge(existing, &ids, Some(rebuilt)))
        .await
}

/// Stores the emulator binding for the game, replacing any other emulator's.
pub async fn bind(
    engine: &LapisEngine,
    data_dir: &Path,
    game_id: Uuid,
    extension_id: &str,
    app_id: &str,
    confirmed: bool,
) -> Result<(), EngineError> {
    if !confirmed {
        return Err(error(
            "emulator.notConfirmed",
            "Confirm what the emulator will change first.",
        ));
    }
    let built = build(engine, data_dir, game_id, extension_id, app_id).await?;
    let ids = current_emulator_ids(engine).await?;
    let existing = engine.game_overlays(game_id).await?;
    engine
        .set_game_overlays(game_id, merge(existing, &ids, Some(built)))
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
