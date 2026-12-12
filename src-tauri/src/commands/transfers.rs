//! Transfer jobs.

use lapis_engine::{EngineError, EnqueueResult, TransferJob, TransferRequestDto};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

#[tauri::command]
pub async fn list_transfers(
    state: State<'_, EngineState>,
    limit: u32,
) -> Result<Vec<TransferJob>, EngineError> {
    state.engine()?.jobs(limit).await
}

#[tauri::command]
pub async fn enqueue_transfer(
    state: State<'_, EngineState>,
    request: TransferRequestDto,
) -> Result<EnqueueResult, EngineError> {
    state.engine()?.enqueue(request).await
}

#[tauri::command]
pub async fn pause_transfer(
    state: State<'_, EngineState>,
    id: Uuid,
) -> Result<TransferJob, EngineError> {
    state.engine()?.pause(id).await
}

#[tauri::command]
pub async fn resume_transfer(
    state: State<'_, EngineState>,
    id: Uuid,
) -> Result<TransferJob, EngineError> {
    state.engine()?.resume(id).await
}

#[tauri::command]
pub async fn cancel_transfer(
    state: State<'_, EngineState>,
    id: Uuid,
) -> Result<TransferJob, EngineError> {
    state.engine()?.cancel(id).await
}

#[tauri::command]
pub async fn discard_transfer(
    state: State<'_, EngineState>,
    id: Uuid,
) -> Result<(), EngineError> {
    state.engine()?.discard(id).await
}
