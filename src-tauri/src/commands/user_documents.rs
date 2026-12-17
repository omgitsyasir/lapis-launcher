//! The signed documents: this user's profile, avatar and identity settings, what a friend
//! published, and accepting a friend's key rotation. Thin wrappers on the engine: its DTOs
//! pass through as core serializes them, errors stay `EngineError`.

use lapis_engine::{
    AvatarDto, EngineError, FriendDocuments, IdentitySettings, IdentitySettingsInput, MyDocuments,
    ProfileDto, ProfileInput,
};
use tauri::ipc::Response;
use tauri::State;

use crate::engine::EngineState;

#[tauri::command]
pub async fn my_documents(state: State<'_, EngineState>) -> Result<MyDocuments, EngineError> {
    state.engine()?.my_documents().await
}

#[tauri::command]
pub async fn set_profile(
    state: State<'_, EngineState>,
    input: ProfileInput,
) -> Result<ProfileDto, EngineError> {
    state.engine()?.set_profile(input).await
}

#[tauri::command]
pub async fn set_avatar(
    state: State<'_, EngineState>,
    bytes: Vec<u8>,
) -> Result<AvatarDto, EngineError> {
    state.engine()?.set_avatar(bytes).await
}

#[tauri::command]
pub async fn clear_avatar(state: State<'_, EngineState>) -> Result<(), EngineError> {
    state.engine()?.clear_avatar().await
}

/// The image as raw bytes, so the window gets an `ArrayBuffer`.
#[tauri::command]
pub async fn avatar(state: State<'_, EngineState>, hash: String) -> Result<Response, EngineError> {
    state.engine()?.avatar(&hash).await.map(Response::new)
}

#[tauri::command]
pub async fn identity_settings(
    state: State<'_, EngineState>,
) -> Result<IdentitySettings, EngineError> {
    state.engine()?.identity_settings().await
}

#[tauri::command]
pub async fn set_identity_settings(
    state: State<'_, EngineState>,
    input: IdentitySettingsInput,
) -> Result<IdentitySettings, EngineError> {
    state.engine()?.set_identity_settings(input).await
}

#[tauri::command]
pub async fn friend_documents(
    state: State<'_, EngineState>,
    user_id: String,
) -> Result<FriendDocuments, EngineError> {
    state.engine()?.friend_documents(&user_id).await
}

#[tauri::command]
pub async fn accept_rotation(
    state: State<'_, EngineState>,
    old_user_id: String,
    new_user_id: String,
) -> Result<(), EngineError> {
    state
        .engine()?
        .accept_rotation(&old_user_id, &new_user_id)
        .await
}
