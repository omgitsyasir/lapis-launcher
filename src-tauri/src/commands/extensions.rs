//! Extensions, approvals and trusted publishers.

use lapis_engine::{EngineError, ExtensionsOverview, RegistryDto};
use tauri::State;

use crate::engine::EngineState;
use crate::extension_install::ensure_enableable;

#[tauri::command]
pub async fn list_extensions(
    state: State<'_, EngineState>,
) -> Result<ExtensionsOverview, EngineError> {
    state.engine()?.extensions().await
}

/// What the enabled, approved extensions provide, by capability kind.
#[tauri::command]
pub async fn extension_registry(state: State<'_, EngineState>) -> Result<RegistryDto, EngineError> {
    state.engine()?.registry().await
}

#[tauri::command]
pub async fn reload_extensions(state: State<'_, EngineState>) -> Result<(), EngineError> {
    state.engine()?.reload().await
}

#[tauri::command]
pub async fn set_extension_enabled(
    state: State<'_, EngineState>,
    id: String,
    enabled: bool,
) -> Result<(), EngineError> {
    let engine = state.engine()?;
    if enabled {
        ensure_enableable(&engine.extensions().await?, &id, true)?;
    }
    engine.set_enabled(&id, enabled).await
}

#[tauri::command]
pub async fn approve_extension(
    state: State<'_, EngineState>,
    id: String,
    version: String,
) -> Result<(), EngineError> {
    state.engine()?.approve(&id, &version).await
}

#[tauri::command]
pub async fn revoke_extension_approval(
    state: State<'_, EngineState>,
    id: String,
    version: String,
) -> Result<bool, EngineError> {
    state.engine()?.revoke_approval(&id, &version).await
}

#[tauri::command]
pub async fn trust_publisher(
    state: State<'_, EngineState>,
    key: String,
    name: String,
) -> Result<(), EngineError> {
    state.engine()?.trust_publisher(&key, &name).await
}

#[tauri::command]
pub async fn untrust_publisher(
    state: State<'_, EngineState>,
    key: String,
) -> Result<bool, EngineError> {
    state.engine()?.untrust_publisher(&key).await
}
