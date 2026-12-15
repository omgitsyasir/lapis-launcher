//! Each extension's config: the schema its manifest declares and the values the player set.
//! The engine checks values against the schema and strips secrets before storing.

use lapis_engine::{EngineError, ExtensionConfigDto};
use serde_json::Value;
use tauri::State;

use crate::engine::EngineState;

/// The schema (`null` when the extension declares none) and the effective config.
#[tauri::command]
pub async fn extension_config(
    state: State<'_, EngineState>,
    id: String,
) -> Result<ExtensionConfigDto, EngineError> {
    state.engine()?.extension_config(&id).await
}

/// Replaces the config after the engine has checked it; returns what is stored now.
#[tauri::command]
pub async fn set_extension_config(
    state: State<'_, EngineState>,
    id: String,
    value: Value,
) -> Result<ExtensionConfigDto, EngineError> {
    let engine = state.engine()?;
    engine.set_extension_config(&id, value).await?;
    engine.extension_config(&id).await
}
