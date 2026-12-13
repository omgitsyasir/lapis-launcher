//! Where an emulated game keeps its saves.

use lapis_engine::{EmulatorSaveDir, EmulatorSaves, EngineError};
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;
use crate::library_edit::error;
use crate::open_path;

#[tauri::command]
pub async fn emulator_save_dir(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<EmulatorSaveDir, EngineError> {
    state.engine()?.emulator_save_dir(game_id).await
}

#[tauri::command]
pub async fn open_emulator_save_dir(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<(), EngineError> {
    let dir = state.engine()?.emulator_save_dir(game_id).await?;
    if !dir.exists {
        return Err(error(
            "path.notFolder",
            "The saves folder is made at the first launch with the emulator.",
        ));
    }
    open_path::open_dir(&dir.path)
}

#[tauri::command]
pub async fn emulator_saves_mode(
    state: State<'_, EngineState>,
) -> Result<EmulatorSaves, EngineError> {
    state.engine()?.emulator_saves_mode().await
}

#[tauri::command]
pub async fn set_emulator_saves_mode(
    state: State<'_, EngineState>,
    mode: EmulatorSaves,
) -> Result<(), EngineError> {
    state.engine()?.set_emulator_saves_mode(mode).await
}
