//! The user identity: making, joining, restoring it, its recovery kit, and the ids of a
//! store. Thin wrappers on the engine: its DTOs pass through as core serializes them, errors
//! stay `EngineError`. Passphrases, kits and join codes go straight to the engine; nothing
//! here keeps, formats or logs one. The emulator's Steam identity is `identity`.

use lapis_engine::{EngineError, IdentityState, JoinRequestDto, JoinRequestInfo, RecoveryKitDto};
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
pub async fn begin_join(state: State<'_, EngineState>) -> Result<JoinRequestDto, EngineError> {
    state.engine()?.begin_join().await
}

#[tauri::command]
pub async fn complete_join(
    state: State<'_, EngineState>,
    request_id: String,
) -> Result<IdentityState, EngineError> {
    state.engine()?.complete_join(&request_id).await
}

#[tauri::command]
pub async fn reject_join(
    state: State<'_, EngineState>,
    request_id: String,
) -> Result<(), EngineError> {
    state.engine()?.reject_join(&request_id).await
}

#[tauri::command]
pub async fn restore_identity(
    state: State<'_, EngineState>,
    kit: String,
    passphrase: String,
) -> Result<IdentityState, EngineError> {
    state.engine()?.restore_identity(kit, passphrase).await
}

#[tauri::command]
pub async fn export_recovery_kit(
    state: State<'_, EngineState>,
    passphrase: String,
) -> Result<RecoveryKitDto, EngineError> {
    state.engine()?.export_recovery_kit(passphrase).await
}

#[tauri::command]
pub async fn join_requests(
    state: State<'_, EngineState>,
) -> Result<Vec<JoinRequestInfo>, EngineError> {
    state.engine()?.join_requests().await
}

#[tauri::command]
pub async fn approve_join(
    state: State<'_, EngineState>,
    request_id: String,
    code: String,
) -> Result<(), EngineError> {
    state.engine()?.approve_join(&request_id, &code).await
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
