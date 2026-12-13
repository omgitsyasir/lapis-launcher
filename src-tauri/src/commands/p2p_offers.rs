//! Peer-to-peer offers: what this device sends and what it is offered.

use lapis_engine::{EngineError, InstalledExtension};
use tauri::State;
use uuid::Uuid;

use crate::library_edit::error;
use crate::p2p::inbox::IncomingOffer;
use crate::p2p::outgoing::OutgoingOffer;
use crate::p2p::P2pState;

#[tauri::command]
pub async fn p2p_offer_game(
    state: State<'_, P2pState>,
    game_id: Uuid,
    friend_ids: Vec<String>,
) -> Result<(), EngineError> {
    state.host()?.offer_game(game_id, friend_ids).await
}

#[tauri::command]
pub async fn p2p_offer_extension(
    state: State<'_, P2pState>,
    extension_id: String,
    friend_ids: Vec<String>,
) -> Result<(), EngineError> {
    state
        .host()?
        .offer_extension(&extension_id, friend_ids)
        .await
}

#[tauri::command]
pub async fn p2p_withdraw(
    state: State<'_, P2pState>,
    share: String,
    friend_id: Option<String>,
) -> Result<(), EngineError> {
    state.host()?.withdraw(&share, friend_id.as_deref()).await
}

#[tauri::command]
pub async fn p2p_outgoing(state: State<'_, P2pState>) -> Result<Vec<OutgoingOffer>, EngineError> {
    Ok(state.host()?.outgoing_list().await)
}

#[tauri::command]
pub async fn p2p_incoming(state: State<'_, P2pState>) -> Result<Vec<IncomingOffer>, EngineError> {
    Ok(state.host()?.incoming_list().await)
}

#[tauri::command]
pub async fn p2p_accept(state: State<'_, P2pState>, offer_id: String) -> Result<(), EngineError> {
    state.host()?.accept(&offer_id).await
}

#[tauri::command]
pub async fn p2p_decline(state: State<'_, P2pState>, offer_id: String) -> Result<(), EngineError> {
    state.host()?.decline(&offer_id).await
}

#[tauri::command]
pub async fn p2p_install_game(
    state: State<'_, P2pState>,
    offer_id: String,
    destination: String,
) -> Result<(), EngineError> {
    if destination.trim().is_empty() {
        return Err(error("p2p.bad-offer", "Pick a folder for the game."));
    }
    state.host()?.install_game(&offer_id, &destination).await
}

#[tauri::command]
pub async fn p2p_install_extension(
    state: State<'_, P2pState>,
    offer_id: String,
) -> Result<InstalledExtension, EngineError> {
    state.host()?.install_extension(&offer_id).await
}
