//! "Add my device": pairing the user's own devices, listing, unlinking and forgetting them.
//! Roles are sent by `p2p::device_pairing` alone. The sync extension's `x.members` is read here
//! in Rust and only its list reaches the window; the generic extension call never does.

use lapis_engine::EngineError;
use serde::Serialize;
use tauri::State;

use crate::library_edit::error;
use crate::p2p::device_pairing::{self, Device, Linked};
use crate::p2p::device_sync::{DeviceMember, SyncExtension};
use crate::p2p::pairing::PairingInfo;
use crate::p2p::{P2pEvent, P2pHost, P2pState};

/// What linking a device came to, and whether the sync extension is there to use it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceLinkResult {
    #[serde(flatten)]
    pub linked: Linked,
    pub sync_extension: SyncExtension,
}

async fn finish(host: &P2pHost, linked: Linked) -> DeviceLinkResult {
    let sync_extension = if linked.promoted {
        host.link_sync().await
    } else {
        host.ensure_sync_config().await
    };
    host.emit(P2pEvent::FriendsChanged);
    DeviceLinkResult {
        linked,
        sync_extension,
    }
}

fn clean_engine_id(id: &str) -> Result<&str, EngineError> {
    let id = id.trim();
    if (1..=128).contains(&id.len()) && !id.chars().any(char::is_control) {
        Ok(id)
    } else {
        Err(error("p2p.notADevicePair", "That is not a known device."))
    }
}

#[tauri::command]
pub async fn p2p_device_pair_start(
    state: State<'_, P2pState>,
    mode: String,
) -> Result<PairingInfo, EngineError> {
    let host = state.host()?;
    let store = host.device_store();
    device_pairing::start(&*host.link()?, &store, &mode, device_pairing::now()).await
}

#[tauri::command]
pub async fn p2p_device_pair_accept(
    state: State<'_, P2pState>,
    code_or_uri: String,
    name: Option<String>,
) -> Result<DeviceLinkResult, EngineError> {
    let host = state.host()?;
    let store = host.device_store();
    let link = host.link()?;
    let now = device_pairing::now();
    let linked = device_pairing::accept(&*link, &store, &code_or_uri, name.as_deref(), now).await?;
    Ok(finish(&host, linked).await)
}

#[tauri::command]
pub async fn p2p_device_pair_cancel(
    state: State<'_, P2pState>,
    session_id: String,
) -> Result<(), EngineError> {
    let host = state.host()?;
    let store = host.device_store();
    device_pairing::cancel(&*host.link()?, &store, &session_id, device_pairing::now()).await
}

#[tauri::command]
pub async fn p2p_device_finish_linking(
    state: State<'_, P2pState>,
    device_id: String,
) -> Result<DeviceLinkResult, EngineError> {
    let host = state.host()?;
    let store = host.device_store();
    let link = host.link()?;
    let linked = device_pairing::finish_linking(&*link, &store, &device_id, device_pairing::now());
    Ok(finish(&host, linked.await?).await)
}

#[tauri::command]
pub async fn p2p_devices(state: State<'_, P2pState>) -> Result<Vec<Device>, EngineError> {
    let host = state.host()?;
    let store = host.device_store();
    device_pairing::devices(&*host.link()?, &store, device_pairing::now()).await
}

#[tauri::command]
pub async fn p2p_device_unlink(
    state: State<'_, P2pState>,
    device_id: String,
) -> Result<(), EngineError> {
    let host = state.host()?;
    let store = host.device_store();
    let link = host.link()?;
    device_pairing::unlink(&*link, &store, &device_id, device_pairing::now()).await?;
    host.emit(P2pEvent::FriendsChanged);
    Ok(())
}

/// Unpairs the daemon peer; with the engine's id for the device, then forgets it there too.
#[tauri::command]
pub async fn p2p_device_remove(
    state: State<'_, P2pState>,
    device_id: String,
    engine_device_id: Option<String>,
) -> Result<(), EngineError> {
    let host = state.host()?;
    let engine_id = engine_device_id
        .as_deref()
        .map(clean_engine_id)
        .transpose()?;
    let store = host.device_store();
    let now = device_pairing::now();
    device_pairing::check_removable(&*host.link()?, &store, &device_id, now).await?;
    host.remove_friend(&device_id).await?;
    if let Some(id) = engine_id {
        host.engine.forget_device(id).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn p2p_device_members(
    state: State<'_, P2pState>,
) -> Result<Vec<DeviceMember>, EngineError> {
    state.host()?.device_members().await
}

/// "Repair" on the device remote: points the sync extension at the daemon again.
#[tauri::command]
pub async fn p2p_device_sync_repair(
    state: State<'_, P2pState>,
) -> Result<SyncExtension, EngineError> {
    Ok(state.host()?.repair_sync().await)
}
