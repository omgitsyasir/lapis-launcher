//! Installing and updating extensions. Nothing here enables.

use lapis_engine::{EngineError, ExtensionUpdate, InstalledExtension, UpdateOptions};
use tauri::State;

use crate::engine::EngineState;
use crate::extension_install::{check_folder_path, check_zip_path, InstallSourceDto};

#[tauri::command]
pub async fn install_extension(
    state: State<'_, EngineState>,
    source: InstallSourceDto,
) -> Result<InstalledExtension, EngineError> {
    let engine = state.engine()?;
    engine
        .install_extension(&source.repo(), source.options())
        .await
}

#[tauri::command]
pub async fn install_extension_file(
    state: State<'_, EngineState>,
    path: String,
) -> Result<InstalledExtension, EngineError> {
    let path = check_zip_path(&path)?;
    state.engine()?.install_extension_file(&path).await
}

#[tauri::command]
pub async fn install_extension_folder(
    state: State<'_, EngineState>,
    path: String,
) -> Result<InstalledExtension, EngineError> {
    let path = check_folder_path(&path)?;
    state.engine()?.install_extension_folder(&path).await
}

/// Bundled extensions refuse (`extension.bundled`), as do overlays and companions in use.
#[tauri::command]
pub async fn uninstall_extension(
    state: State<'_, EngineState>,
    id: String,
) -> Result<(), EngineError> {
    state.engine()?.uninstall_extension(&id).await
}

#[tauri::command]
pub async fn check_extension_updates(
    state: State<'_, EngineState>,
) -> Result<Vec<ExtensionUpdate>, EngineError> {
    state
        .engine()?
        .check_extension_updates(UpdateOptions::default())
        .await
}

#[tauri::command]
pub async fn update_extension(
    state: State<'_, EngineState>,
    id: String,
) -> Result<Option<InstalledExtension>, EngineError> {
    state
        .engine()?
        .update_extension(&id, UpdateOptions::default())
        .await
}
