//! The user identity: making it, and the ids of a store. Thin wrappers on the engine: its DTOs pass through as core serializes them, errors
//! stay `EngineError`. The emulator's Steam identity is `identity`.

use lapis_engine::{EngineError, IdentityState};
use tauri::State;

use crate::engine::EngineState;
use crate::user_store_identity::{checked, merge, StoreIdentityInput};

#[tauri::command]
pub async fn user_identity(state: State<'_, EngineState>) -> Result<IdentityState, EngineError> {
    state.engine()?.identity().await
}

#[tauri::command]
pub async fn create_identity(state: State<'_, EngineState>) -> Result<IdentityState, EngineError> {
    state.engine()?.create_identity().await
}

#[tauri::command]
pub async fn set_store_identity(
    state: State<'_, EngineState>,
    input: StoreIdentityInput,
) -> Result<(), EngineError> {
    let input = checked(input)?;
    let engine = state.engine()?;
    let current = engine.store_identity(&input.platform).await?;
    engine.set_store_identity(merge(current, input)).await
}
