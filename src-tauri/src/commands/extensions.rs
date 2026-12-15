//! Extensions: listing, the registry and the enable toggle.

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

/// What the enabled extensions provide, by capability kind.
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
