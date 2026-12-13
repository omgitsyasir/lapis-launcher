//! The fake Steam identity, kept by the launcher and told to the engine.

use lapis_engine::EngineError;
use tauri::State;

use crate::engine::EngineState;
use crate::identity::{load_or_create, regenerated, save, to_store_identity, validate, Identity};
use crate::library_edit::error;

fn data_dir(state: &EngineState) -> Result<std::path::PathBuf, EngineError> {
    state
        .data_dir()
        .ok_or_else(|| error("internal", "The engine's data folder is not known."))
}

/// Stores `identity` only after the engine has accepted it.
async fn apply(state: &EngineState, identity: Identity) -> Result<Identity, EngineError> {
    let dir = data_dir(state)?;
    state
        .engine()?
        .set_store_identity(to_store_identity(&identity))
        .await?;
    save(&dir, &identity)?;
    Ok(identity)
}

#[tauri::command]
pub async fn get_identity(state: State<'_, EngineState>) -> Result<Identity, EngineError> {
    let dir = data_dir(&state)?;
    let engine = state.engine()?;
    let (identity, created) = load_or_create(&dir)?;
    if created {
        // So `{StoreUserId}` save paths resolve before anyone opens Settings.
        engine
            .set_store_identity(to_store_identity(&identity))
            .await?;
    }
    Ok(identity)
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
    let (current, _) = load_or_create(&data_dir(&state)?)?;
    apply(&state, regenerated(&current)).await
}
