//! Adding a local game, editing its launch actions and save rules, and refreshing its
//! metadata. Plain functions over the engine so the tests run what the commands run.

use std::path::PathBuf;

use lapis_engine::{
    CanonicalId, EngineError, GameEntity, LapisEngine, LaunchAction, LocalGameDto, RefreshOptions,
    RefreshResult, SavePathRule,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::engine_error;

pub fn error(code: &'static str, message: &str) -> EngineError {
    engine_error(code, message)
}

/// What the window sends to add a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddGameInput {
    pub title: String,
    pub install_dir: String,
    /// Like `steam:1740300`; empty or absent makes a `local:` id.
    #[serde(default)]
    pub canonical_id: Option<String>,
    /// Selected executable path relative to `install_dir` (or absolute). When set, the game is
    /// added with a primary launch action so it immediately becomes `Installed` and launchable.
    #[serde(default)]
    pub executable: Option<String>,
}

pub async fn add_local(
    engine: &LapisEngine,
    input: AddGameInput,
) -> Result<GameEntity, EngineError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(error("library.invalidTitle", "Give the game a title."));
    }
    let canonical_id = match input.canonical_id.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(text) => Some(CanonicalId::parse(text).map_err(|_| {
            error(
                "library.invalidCanonicalId",
                "A store id looks like steam:1740300.",
            )
        })?),
    };
    let actions = input
        .executable
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|exe| vec![LaunchAction::primary("Play", exe)])
        .unwrap_or_default();
    engine
        .add_local_game(LocalGameDto {
            title: title.to_owned(),
            install_dir: PathBuf::from(input.install_dir.trim()),
            canonical_id,
            actions,
            roms: Vec::new(),
            save_paths: Vec::new(),
            metadata: Default::default(),
        })
        .await
}

pub async fn set_actions(
    engine: &LapisEngine,
    id: Uuid,
    actions: Vec<LaunchAction>,
) -> Result<GameEntity, EngineError> {
    engine.set_actions(id, actions).await
}

pub async fn set_save_paths(
    engine: &LapisEngine,
    id: Uuid,
    rules: Vec<SavePathRule>,
) -> Result<GameEntity, EngineError> {
    engine.set_save_paths(id, rules).await
}

/// `replace` false only fills what is empty.
pub async fn refresh(
    engine: &LapisEngine,
    id: Uuid,
    replace: bool,
) -> Result<RefreshResult, EngineError> {
    let options = RefreshOptions {
        replace,
        language: None,
    };
    engine.refresh_metadata(id, options).await
}

pub async fn cancel_refresh(engine: &LapisEngine, id: Uuid) -> Result<bool, EngineError> {
    engine.cancel_metadata_refresh(id).await
}

#[cfg(test)]
#[path = "library_edit_tests.rs"]
mod tests;
