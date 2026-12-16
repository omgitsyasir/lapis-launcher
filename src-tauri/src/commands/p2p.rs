//! Peer-to-peer: status, settings, pairing and friends.

use lapis_engine::EngineError;
use tauri::State;

use crate::extension_install::ensure_enableable;
use crate::library_edit::error;
use crate::p2p::checks::EXTENSION_ID;
use crate::p2p::device_pairing;
use crate::p2p::pairing::{self, Friend, PairingInfo};
use crate::p2p::supervisor_types::{State as Run, Status};
use crate::p2p::{P2pState, P2pStatus};

/// Applies when the engine did not open, so there is no host at all.
fn offline() -> P2pStatus {
    P2pStatus {
        status: Status::new(
            Run::Unavailable,
            Some("Lapis could not open its data folder.".to_owned()),
        ),
        installed: false,
        enabled: false,
    }
}

#[tauri::command]
pub async fn p2p_status(state: State<'_, P2pState>) -> Result<P2pStatus, EngineError> {
    Ok(match state.host() {
        Ok(host) => host.status().await,
        Err(_) => offline(),
    })
}

#[tauri::command]
pub async fn p2p_retry(state: State<'_, P2pState>) -> Result<P2pStatus, EngineError> {
    let host = state.host()?;
    host.supervisor().retry();
    Ok(host.status().await)
}

#[tauri::command]
pub async fn p2p_set_enabled(state: State<'_, P2pState>, enabled: bool) -> Result<(), EngineError> {
    let host = state.host()?;
    let overview = host.engine.extensions().await?;
    if !overview.extensions.iter().any(|e| e.id == EXTENSION_ID) {
        return Err(error(
            "p2p.not-installed",
            "The lapis-p2p extension is not installed.",
        ));
    }
    ensure_enableable(&overview, EXTENSION_ID, enabled)?;
    host.engine.set_enabled(EXTENSION_ID, enabled).await?;
    host.reconcile().await;
    Ok(())
}

#[tauri::command]
pub async fn p2p_set_device_name(
    state: State<'_, P2pState>,
    name: String,
) -> Result<(), EngineError> {
    state.host()?.set_device_name(&name).await
}

#[tauri::command]
pub async fn p2p_forget_device(state: State<'_, P2pState>) -> Result<(), EngineError> {
    state.host()?.forget_device()
}

#[tauri::command]
pub async fn p2p_pair_start(
    state: State<'_, P2pState>,
    mode: String,
) -> Result<PairingInfo, EngineError> {
    pairing::start(&*state.host()?.link()?, &mode).await
}

#[tauri::command]
pub async fn p2p_pair_accept(
    state: State<'_, P2pState>,
    code_or_uri: String,
    name: Option<String>,
) -> Result<Friend, EngineError> {
    let host = state.host()?;
    let store = host.device_store();
    let link = host.link()?;
    let now = device_pairing::now();
    device_pairing::accept_friend(&*link, &store, &code_or_uri, name.as_deref(), now).await
}

#[tauri::command]
pub async fn p2p_pair_cancel(
    state: State<'_, P2pState>,
    session_id: String,
) -> Result<(), EngineError> {
    pairing::cancel(&*state.host()?.link()?, &session_id).await
}

#[tauri::command]
pub async fn p2p_friends(state: State<'_, P2pState>) -> Result<Vec<Friend>, EngineError> {
    pairing::friends(&*state.host()?.link()?).await
}

#[tauri::command]
pub async fn p2p_rename_friend(
    state: State<'_, P2pState>,
    device_id: String,
    name: String,
) -> Result<(), EngineError> {
    pairing::rename(&*state.host()?.link()?, &device_id, &name).await
}

#[tauri::command]
pub async fn p2p_remove_friend(
    state: State<'_, P2pState>,
    device_id: String,
) -> Result<(), EngineError> {
    state.host()?.remove_friend(&device_id).await
}
