//! Friends: the list, invites, requests, blocks, nicknames and the device-local settings. Thin
//! wrappers on the engine: its DTOs pass through, errors stay `EngineError`. Invite text and
//! payloads are secrets and are never logged.

use lapis_domain::UserId;
use lapis_engine::{
    EngineError, FriendDto, FriendSettings, FriendSettingsInput, InviteDto, OpenInviteDto,
};
use tauri::State;

use crate::engine::EngineState;

#[tauri::command]
pub async fn friends(state: State<'_, EngineState>) -> Result<Vec<FriendDto>, EngineError> {
    state.engine()?.friends().await
}

#[tauri::command]
pub async fn create_invite(
    state: State<'_, EngineState>,
    ttl_seconds: u32,
) -> Result<InviteDto, EngineError> {
    state.engine()?.create_invite(ttl_seconds).await
}

#[tauri::command]
pub async fn invites(state: State<'_, EngineState>) -> Result<Vec<OpenInviteDto>, EngineError> {
    state.engine()?.invites().await
}

#[tauri::command]
pub async fn cancel_invite(
    state: State<'_, EngineState>,
    invite_id: String,
) -> Result<(), EngineError> {
    state.engine()?.cancel_invite(&invite_id).await
}

#[tauri::command]
pub async fn accept_invite(
    state: State<'_, EngineState>,
    invite: String,
) -> Result<UserId, EngineError> {
    state.engine()?.accept_invite(&invite).await
}

#[tauri::command]
pub async fn accept_friend(
    state: State<'_, EngineState>,
    user_id: String,
) -> Result<(), EngineError> {
    state.engine()?.accept_friend(&user_id).await
}

#[tauri::command]
pub async fn remove_friend(
    state: State<'_, EngineState>,
    user_id: String,
) -> Result<(), EngineError> {
    state.engine()?.remove_friend(&user_id).await
}

#[tauri::command]
pub async fn block_friend(
    state: State<'_, EngineState>,
    user_id: String,
) -> Result<(), EngineError> {
    state.engine()?.block(&user_id).await
}

#[tauri::command]
pub async fn unblock_friend(
    state: State<'_, EngineState>,
    user_id: String,
) -> Result<(), EngineError> {
    state.engine()?.unblock(&user_id).await
}

#[tauri::command]
pub async fn set_friend_nickname(
    state: State<'_, EngineState>,
    user_id: String,
    nickname: Option<String>,
) -> Result<(), EngineError> {
    state
        .engine()?
        .set_nickname(&user_id, nickname.as_deref())
        .await
}

#[tauri::command]
pub async fn friend_settings(state: State<'_, EngineState>) -> Result<FriendSettings, EngineError> {
    state.engine()?.friend_settings().await
}

#[tauri::command]
pub async fn set_friend_settings(
    state: State<'_, EngineState>,
    input: FriendSettingsInput,
) -> Result<FriendSettings, EngineError> {
    state.engine()?.set_friend_settings(input).await
}

#[cfg(test)]
#[path = "friends_tests.rs"]
mod tests;
