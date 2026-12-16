//! The device flow's peer bookkeeping that never touches a role: which peers are devices, the
//! unfinished marks, and the guards on friend pairing and removal. Nothing here sends a role;
//! that stays in `device_pairing.rs`, the one file the role guard exempts.

use lapis_engine::EngineError;
use serde::Serialize;

use super::device_pairing_store::DeviceStore;
use super::pairing::{self, Friend};
use super::supervisor_types::Link;
use crate::library_edit::error;

/// An entry of the devices list: a peer with role `full` or `admin`, or one still being linked.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    #[serde(flatten)]
    pub friend: Friend,
    pub linking: bool,
}

/// Drops the id from the unfinished list. Called whenever the peer is removed or paired again as
/// a friend, so a friend pairing never leaves a promotable id behind.
pub fn forget_peer(store: &DeviceStore, device_id: &str, now: u64) {
    if device_id.is_empty() {
        return;
    }
    if let Err(e) = store.remove_unfinished(device_id, now) {
        eprintln!("[p2p] could not update the device list: {e}");
    }
}

/// Accepts a friend code; the new friend is never left listed as an unfinished device.
pub async fn accept_friend(
    link: &dyn Link,
    store: &DeviceStore,
    code_or_uri: &str,
    name: Option<&str>,
    now: u64,
) -> Result<Friend, EngineError> {
    let friend = pairing::accept(link, code_or_uri, name).await?;
    forget_peer(store, &friend.device_id, now);
    Ok(friend)
}

/// Only a device (role `full` or `admin`) or an unfinished link may be removed as a device.
pub async fn check_removable(
    link: &dyn Link,
    store: &DeviceStore,
    device_id: &str,
    now: u64,
) -> Result<(), EngineError> {
    let id = pairing::device(device_id)?;
    let refused = || {
        error(
            "p2p.notADevicePair",
            "That device was not paired as one of yours.",
        )
    };
    if store.read(now).unfinished.iter().any(|u| u == id) {
        return Ok(());
    }
    let peers = pairing::all_peers(link).await?;
    match peers.iter().find(|p| p.device_id == id) {
        Some(p) if p.role == "full" || p.role == "admin" => Ok(()),
        _ => Err(refused()),
    }
}

/// Peers with role `full` or `admin`, plus the unfinished ones flagged `linking`.
pub async fn devices(
    link: &dyn Link,
    store: &DeviceStore,
    now: u64,
) -> Result<Vec<Device>, EngineError> {
    let unfinished = store.read(now).unfinished;
    let all = pairing::all_peers(link).await?;
    Ok(all
        .into_iter()
        .filter_map(|friend| {
            let member = friend.role == "full" || friend.role == "admin";
            let linking = !member && unfinished.contains(&friend.device_id);
            (member || linking).then_some(Device { friend, linking })
        })
        .collect())
}
