//! The fake Steam identity, kept by the engine (`identity_store`).

use lapis_engine::EngineError;
use tauri::State;

use crate::engine::EngineState;
use crate::identity::{regenerated, validate, Identity};
use crate::identity_store::{load_or_create, save};
use crate::library_edit::error;

fn data_dir(state: &EngineState) -> Result<std::path::PathBuf, EngineError> {
    state
        .data_dir()
        .ok_or_else(|| error("internal", "The engine's data folder is not known."))
}

async fn apply(state: &EngineState, identity: Identity) -> Result<Identity, EngineError> {
    save(state.engine()?, &data_dir(state)?, &identity).await?;
    Ok(identity)
}

#[tauri::command]
pub async fn get_identity(state: State<'_, EngineState>) -> Result<Identity, EngineError> {
    load_or_create(state.engine()?, &data_dir(&state)?).await
}

#[tauri::command]
pub async fn set_identity(
    state: State<'_, EngineState>,
    identity: Identity,
) -> Result<Identity, EngineError> {
    apply(&state, validate(&identity)?).await
}

#[tauri::command]
pub async fn regenerate_steam_id(state: State<'_, EngineState>) -> Result<Identity, EngineError> {
    let current = load_or_create(state.engine()?, &data_dir(&state)?).await?;
    apply(&state, regenerated(&current)).await
}
