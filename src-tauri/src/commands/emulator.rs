//! Binding a Steam emulator to a game. Nothing is written without `confirmed`.

use lapis_engine::{EngineError, LapisEngine};
use serde::Serialize;
use tauri::State;
use uuid::Uuid;

use crate::emulator_binding::{
    self, app_id_from_canonical, candidates, emulator_ids, known_game, overview_and_registry, same,
    targets_of, EmulatorCandidate,
};
use crate::emulator_build::PREPARE_NOTE;
use crate::emulator_targets::{probe_libraries, target_dirs};
use crate::engine::EngineState;
use crate::library_edit::error;
use crate::play_info::{play_info, PlayInfo};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BindingView {
    pub extension_id: String,
    pub app_id: Option<String>,
    pub confirmed: bool,
    /// Always empty now; kept so the wire shape does not change.
    pub files: Vec<String>,
    /// Things to tell the user about the binding, e.g. achievements that did not fit.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmulatorStatus {
    pub binding: Option<BindingView>,
    pub candidates: Vec<EmulatorCandidate>,
    pub suggested_app_id: Option<String>,
    pub info: PlayInfo,
    /// Folders holding the library to replace; `None` when there are none or the game could
    /// not be probed.
    pub targets: Option<Vec<String>>,
    pub scan_error: Option<EngineError>,
}

async fn status(engine: &LapisEngine, game_id: Uuid) -> Result<EmulatorStatus, EngineError> {
    let game = known_game(engine, game_id).await?;
    let (overview, registry) = overview_and_registry(engine).await?;
    let list = candidates(&overview, &registry);
    let ids = emulator_ids(&overview, &registry);
    let existing = engine.game_overlays(game_id).await?;
    let found = existing
        .iter()
        .find(|b| ids.iter().any(|id| same(id, &b.extension_id)));
    let binding = found.map(|b| BindingView {
        extension_id: b.extension_id.clone(),
        // Core lists no outputs for a prepare pack; the id is the game's own.
        app_id: list
            .iter()
            .find(|c| same(&c.id, &b.extension_id))
            .and_then(|c| c.emulates.as_deref())
            .and_then(|namespace| app_id_from_canonical(&game.canonical_id.to_string(), namespace)),
        confirmed: b.confirmed,
        files: Vec::new(),
        notes: vec![PREPARE_NOTE.to_owned()],
    });
    let pick = list.iter().find(|c| c.usable).or(list.first());
    let scanned = match &game.install_dir {
        Some(_) => match probe_libraries(engine, &game).await {
            Ok(libraries) => target_dirs(&libraries, &targets_of(pick)),
            Err(failure) => Err(failure),
        },
        None => Err(error(
            "emulator.notInstalled",
            "Install the game before binding an emulator.",
        )),
    };
    let (targets, scan_error) = match scanned {
        Ok(found) => (Some(found), None),
        Err(failure) => (None, Some(failure)),
    };
    let suggested_app_id = pick
        .and_then(|c| c.emulates.as_deref())
        .and_then(|ns| app_id_from_canonical(&game.canonical_id.to_string(), ns));
    Ok(EmulatorStatus {
        binding,
        candidates: list,
        suggested_app_id,
        info: play_info(&game),
        targets,
        scan_error,
    })
}

#[tauri::command]
pub async fn emulator_status(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<EmulatorStatus, EngineError> {
    status(state.engine()?, game_id).await
}

#[tauri::command]
pub async fn bind_emulator(
    state: State<'_, EngineState>,
    game_id: Uuid,
    extension_id: String,
    app_id: String,
    confirmed: bool,
    relink: Option<bool>,
) -> Result<EmulatorStatus, EngineError> {
    let engine = state.engine()?;
    let relink = relink.unwrap_or(false);
    emulator_binding::bind(engine, game_id, &extension_id, &app_id, confirmed, relink).await?;
    status(engine, game_id).await
}

#[tauri::command]
pub async fn clear_emulator(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<EmulatorStatus, EngineError> {
    let engine = state.engine()?;
    emulator_binding::clear(engine, game_id).await?;
    status(engine, game_id).await
}
