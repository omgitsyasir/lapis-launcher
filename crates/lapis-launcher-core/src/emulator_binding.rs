//! Binding a storefront emulator pack to a game: which installed packs can be one, building the
//! overlay binding, and keeping it current.
//!
//! An "emulator" is an installed extension of kind Overlay whose pack has the role `emulator`.
//! The role is the registry's (`overlay[]` entry of the extension); a pack the registry does
//! not list (disabled, or with a problem) is judged by its manifest. The key's name means
//! nothing. The engine applies the pack at launch; this module only decides what extra files
//! go with it and where.

use lapis_engine::{
    EngineError, ExtensionKind, ExtensionsOverview, GameEntity, InstalledExtension, LapisEngine,
    OverlayBinding, OverlayRole, RegistryDto,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::emulator_build::build;
use crate::error::engine_error;
use crate::overlay_rules::read_overlay_rules;

/// Why a pack that does not prepare its own settings cannot be bound or launched.
const TOO_OLD: &str =
    "This emulator package is too old: update it to a version that prepares its own settings.";

const FALLBACK_TARGETS: [&str; 3] = ["steam_api64.dll", "steam_api.dll", "libsteam_api.so"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    /// registry's capability (`prepare`); `prepareOptional` is not surfaced. A pack without it
    /// is too old to bind (`usable` is false, `problem` says so).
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
    let problem = extension
        .problem
        .clone()
        .or_else(|| (!prepare).then(|| TOO_OLD.to_owned()));
    let usable = extension.enabled && problem.is_none();
    EmulatorCandidate {
        id: extension.id.clone(),
        display_name: extension.display_name.clone(),
        version: extension.version.clone(),
        enabled: extension.enabled,
        problem,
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

/// Whether `id` names an emulator: a pack the registry lists now, or an older `lapis-emu-*`
/// pack that is no longer installed. The latter is still shown and can be cleared.
pub fn is_emulator_binding(id: &str, emulator_ids: &[String]) -> bool {
    emulator_ids.iter().any(|known| same(known, id))
        || id
            .get(..10)
            .is_some_and(|head| head.eq_ignore_ascii_case("lapis-emu-"))
}

/// The game's bindings without any emulator's, then `new` last.
pub fn merge(
    existing: Vec<OverlayBinding>,
    emulator_ids: &[String],
    new: Option<OverlayBinding>,
) -> Vec<OverlayBinding> {
    let mut kept: Vec<OverlayBinding> = existing
        .into_iter()
        .filter(|b| !is_emulator_binding(&b.extension_id, emulator_ids))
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
        .ok_or_else(|| engine_error("game.notFound", "No such game."))
}

pub(crate) fn package_too_old() -> EngineError {
    engine_error("emulator.packageTooOld", TOO_OLD)
}

/// `123` of `<namespace>:123`; another namespace has no app id.
pub fn app_id_from_canonical(canonical: &str, namespace: &str) -> Option<String> {
    let id = canonical.strip_prefix(namespace)?.strip_prefix(':')?;
    valid_app_id(id).then(|| id.to_owned())
}

/// 1 to 10 digits, not all zeros.
pub fn valid_app_id(id: &str) -> bool {
    (1..=10).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_digit())
        && id.bytes().any(|b| b != b'0')
}

/// Core's relink would accept `steam:abc`, so the typed id is checked here, before any relink.
pub fn check_app_id(id: &str) -> Result<(), EngineError> {
    if valid_app_id(id) {
        return Ok(());
    }
    Err(engine_error(
        "game.invalidId",
        "A Steam app id is 1 to 10 digits.",
    ))
}

pub(crate) fn not_usable(
    extension: &InstalledExtension,
    candidate: &EmulatorCandidate,
) -> EngineError {
    if extension.enabled && extension.problem.is_none() && !candidate.prepare {
        return package_too_old();
    }
    let message = extension
        .problem
        .clone()
        .unwrap_or_else(|| "Enable this emulator in Extensions first.".to_owned());
    engine_error("extension.notUsable", message)
}

/// Stores the emulator binding for the game, replacing any other emulator's. The game may
/// first be relinked so its canonical id carries the chosen app id.
pub async fn bind(
    engine: &LapisEngine,
    game_id: Uuid,
    extension_id: &str,
    app_id: &str,
    confirmed: bool,
    relink: bool,
) -> Result<(), EngineError> {
    if !confirmed {
        return Err(engine_error(
            "emulator.notConfirmed",
            "Confirm what the emulator will change first.",
        ));
    }
    let app_id = app_id.trim();
    check_app_id(app_id)?;
    let built = build(engine, game_id, extension_id, app_id, relink).await?;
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
