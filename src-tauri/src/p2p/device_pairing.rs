//! "Add my device": the only module that sends a role to the daemon. A device pair is the one
//! way a peer becomes `full` (a member of the sync group); friends stay `restricted`.
//!
//! The role goes out in exactly two cases: the acceptor, right after a device code was accepted,
//! and the inviter, on `pair.succeeded` for a session that was recorded as a device pair. A peer
//! can also be demoted to `restricted`. `admin` is never granted: [`Role`] has no such value.
//! `role_guard_tests.rs` fails the build if any other module sends a role.

use lapis_engine::EngineError;
use serde::Serialize;
use serde_json::{json, Value};

use super::daemon_file::epoch_secs;
use super::device_code::{mark_code, mark_uri, not_a_device_code, unmark};
use super::device_pairing_store::{parse_rfc3339, DeviceStore, Session, FALLBACK_LIFETIME};
pub use super::device_peers::{accept_friend, check_removable, devices, forget_peer, Device};
use super::pairing::{self, Friend, PairingInfo};
use super::rpc::CALL_TIMEOUT;
use super::supervisor_types::Link;
use crate::library_edit::error;

/// The only roles this module can send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Full,
    Restricted,
}

impl Role {
    fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Restricted => "restricted",
        }
    }
}

/// A paired device and whether it is a group member yet.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Linked {
    pub device: Friend,
    pub promoted: bool,
}

pub fn now() -> u64 {
    epoch_secs(std::time::SystemTime::now())
}

fn store_error(message: String) -> EngineError {
    error(
        "p2p.rpc-error",
        &format!("Could not save the pairing: {message}"),
    )
}

/// Every role change this launcher makes goes through here.
async fn set_role(link: &dyn Link, device_id: &str, role: Role) -> Result<(), EngineError> {
    let id = pairing::device(device_id)?;
    link.call(
        "v1.peer.role",
        json!({"peer": id, "role": role.as_str()}),
        CALL_TIMEOUT,
    )
    .await?;
    Ok(())
}

/// Starts a pair for one of the user's own devices and remembers its session.
pub async fn start(
    link: &dyn Link,
    store: &DeviceStore,
    mode: &str,
    now: u64,
) -> Result<PairingInfo, EngineError> {
    let mut info = pairing::start(link, mode).await?;
    let expires = parse_rfc3339(&info.expires_at).filter(|at| *at > now);
    let session = Session {
        started_at: now,
        expires_at: expires.unwrap_or(now + FALLBACK_LIFETIME),
    };
    if info.session_id.is_empty() {
        return Err(error(
            "p2p.rpc-error",
            "The daemon did not start a pairing.",
        ));
    }
    if let Err(message) = store.add_session(&info.session_id, session, now) {
        let _ = pairing::cancel(link, &info.session_id).await;
        return Err(store_error(message));
    }
    info.code = info.code.as_deref().map(mark_code);
    info.uri = info.uri.as_deref().map(mark_uri);
    Ok(info)
}

/// Gives the peer the group role and a lasting name. A failure leaves it `restricted`, listed
/// as unfinished so the user can retry.
async fn promote(link: &dyn Link, store: &DeviceStore, friend: Friend, now: u64) -> Linked {
    match set_role(link, &friend.device_id, Role::Full).await {
        Ok(()) => {
            if let Err(e) = store.remove_unfinished(&friend.device_id, now) {
                eprintln!("[p2p] could not update the device list: {e}");
            }
            // The daemon shows a remote name until one is set; keep it.
            if !friend.device_id.starts_with(&friend.name) {
                if let Err(e) = pairing::rename(link, &friend.device_id, &friend.name).await {
                    eprintln!("[p2p] could not set the device name: {e}");
                }
            }
            let device = Friend {
                role: Role::Full.as_str().to_owned(),
                ..friend
            };
            Linked {
                device,
                promoted: true,
            }
        }
        Err(e) => {
            eprintln!("[p2p] could not link {}: {e}", friend.device_id);
            if let Err(e) = store.add_unfinished(&friend.device_id, now) {
                eprintln!("[p2p] could not remember the unfinished link: {e}");
            }
            Linked {
                device: friend,
                promoted: false,
            }
        }
    }
}

/// The acceptor's side: only a device code is taken, and the other device is promoted at once.
pub async fn accept(
    link: &dyn Link,
    store: &DeviceStore,
    code_or_uri: &str,
    name: Option<&str>,
    now: u64,
) -> Result<Linked, EngineError> {
    let inner = unmark(code_or_uri).ok_or_else(not_a_device_code)?;
    let friend = pairing::accept(link, &inner, name).await?;
    Ok(promote(link, store, friend, now).await)
}

/// Ends a device session on both ends; the record is dropped even if the daemon call fails.
pub async fn cancel(
    link: &dyn Link,
    store: &DeviceStore,
    session_id: &str,
    now: u64,
) -> Result<(), EngineError> {
    store.take_session(session_id, now).map_err(store_error)?;
    pairing::cancel(link, session_id).await
}

/// The inviter's side. Only a session recorded as a device pair promotes anyone; every other
/// `pair.succeeded` (friends) answers `None` and changes nothing.
pub async fn on_pair_succeeded(
    link: &dyn Link,
    store: &DeviceStore,
    data: &Value,
    now: u64,
) -> Option<Linked> {
    let text = |key: &str| data.get(key).and_then(Value::as_str).unwrap_or_default();
    let session = text("sessionId");
    if session.is_empty() {
        // Not the device that started the pair (or no session): nothing to promote.
        return None;
    }
    if !store.take_session(session, now).ok()? {
        // A friend session: its device must not stay promotable.
        forget_peer(store, text("deviceId"), now);
        return None;
    }
    let id = text("deviceId");
    let known = pairing::all_peers(link)
        .await
        .ok()
        .and_then(|all| all.into_iter().find(|p| p.device_id == id));
    let friend =
        known.or_else(|| pairing::friend_from(&json!({"deviceId": id, "name": text("name")})))?;
    Some(promote(link, store, friend, now).await)
}

/// A pair that failed or ended: its session is forgotten and nothing is promoted.
pub fn on_pair_failed(store: &DeviceStore, data: &Value, now: u64) {
    if let Some(id) = data.get("sessionId").and_then(Value::as_str) {
        if let Err(e) = store.take_session(id, now) {
            eprintln!("[p2p] could not drop the pairing session: {e}");
        }
    }
}

/// Retries the promotion, only for a device that paired as one and was left unfinished.
pub async fn finish_linking(
    link: &dyn Link,
    store: &DeviceStore,
    device_id: &str,
    now: u64,
) -> Result<Linked, EngineError> {
    let id = pairing::device(device_id)?;
    if !store.read(now).unfinished.iter().any(|u| u == id) {
        return Err(error(
            "p2p.notADevicePair",
            "That device was not paired as one of yours.",
        ));
    }
    let friend = pairing::all_peers(link)
        .await?
        .into_iter()
        .find(|p| p.device_id == id)
        .ok_or_else(|| error("p2p.not-friend", "That is not a paired device."))?;
    let linked = promote(link, store, friend, now).await;
    if linked.promoted {
        Ok(linked)
    } else {
        Err(error(
            "p2p.rpc-error",
            "Could not finish linking. Try again, or remove the device.",
        ))
    }
}

/// Stops syncing with a device but stays friends: a demotion, which only lowers access.
pub async fn unlink(
    link: &dyn Link,
    store: &DeviceStore,
    device_id: &str,
    now: u64,
) -> Result<(), EngineError> {
    set_role(link, device_id, Role::Restricted).await?;
    store
        .remove_unfinished(device_id, now)
        .map_err(store_error)?;
    Ok(())
}

#[cfg(test)]
#[path = "device_pairing_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "device_pairing_inviter_tests.rs"]
mod inviter_tests;
