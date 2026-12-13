//! The key of the Steam metadata provider. The window can set it and ask whether it is set;
//! nothing returns it.

use lapis_engine::EngineError;
use tauri::State;

use crate::engine::EngineState;
use crate::library_edit::error;
use crate::provider_config::{self, ProviderKeyStatus, SecretKey};

fn data_dir(state: &EngineState) -> Result<std::path::PathBuf, EngineError> {
    state
        .data_dir()
        .ok_or_else(|| error("engine.notOpen", "The engine did not open."))
}

#[tauri::command]
pub async fn steam_key_status(
    state: State<'_, EngineState>,
) -> Result<ProviderKeyStatus, EngineError> {
    Ok(provider_config::key_status(&data_dir(&state)?))
}

#[tauri::command]
pub async fn set_steam_key(
    state: State<'_, EngineState>,
    key: String,
) -> Result<ProviderKeyStatus, EngineError> {
    let key = SecretKey::new(key);
    let dir = data_dir(&state)?;
    provider_config::set_steam_key(&dir, key)?;
    Ok(provider_config::key_status(&dir))
}
