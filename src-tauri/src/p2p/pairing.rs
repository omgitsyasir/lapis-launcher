//! Pairing and the friends list, as thin calls on the control connection. The launcher never
//! sets or raises a role.

use lapis_engine::EngineError;
use serde::Serialize;
use serde_json::{json, Value};

use super::inbox::valid_id;
use super::rpc::CALL_TIMEOUT;
use super::supervisor_types::Link;
use crate::library_edit::error;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingInfo {
    pub session_id: String,
    pub mode: String,
    pub code: Option<String>,
    pub uri: Option<String>,
    pub expires_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Friend {
    pub device_id: String,
    pub name: String,
    pub role: String,
    pub state: String,
    pub transport: Option<String>,
    pub rtt_millis: Option<f64>,
}

/// The daemon's code for a failed pairing (`CodeAuthFailed`).
const AUTH_FAILED: i64 = -32004;

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// One entry of `v1.peers.list` (or the result of `v1.pair.accept`).
pub fn friend_from(peer: &Value) -> Option<Friend> {
    let device_id = text(peer, "deviceId")?;
    let name = text(peer, "name")
        .or_else(|| text(peer, "remoteName"))
        .unwrap_or_else(|| device_id.chars().take(7).collect());
    Some(Friend {
        device_id,
        name,
        role: text(peer, "role").unwrap_or_else(|| "restricted".to_owned()),
        state: text(peer, "state").unwrap_or_else(|| "disconnected".to_owned()),
        transport: text(peer, "transport"),
        rtt_millis: peer.get("rttMillis").and_then(Value::as_f64),
    })
}

/// A name the user typed: 1 to 64 characters, no control characters.
pub fn clean_name(name: &str) -> Result<String, EngineError> {
    let name = name.trim();
    if (1..=64).contains(&name.chars().count()) && !name.chars().any(char::is_control) {
        Ok(name.to_owned())
    } else {
        Err(error(
            "p2p.rpc-error",
            "A name needs 1 to 64 characters and no control characters.",
        ))
    }
}

fn device(id: &str) -> Result<&str, EngineError> {
    if valid_id(id) {
        Ok(id)
    } else {
        Err(error("p2p.not-friend", "That is not a paired device."))
    }
}

pub async fn friends(link: &dyn Link) -> Result<Vec<Friend>, EngineError> {
    let all = link.call("v1.peers.list", json!({}), CALL_TIMEOUT).await?;
    Ok(all
        .as_array()
        .map(|a| a.iter().filter_map(friend_from).collect())
        .unwrap_or_default())
}

pub async fn start(link: &dyn Link, mode: &str) -> Result<PairingInfo, EngineError> {
    if mode != "code" && mode != "invite" {
        return Err(error("p2p.rpc-error", "Pairing is by code or invite."));
    }
    let info = link
        .call("v1.pair.start", json!({"mode": mode}), CALL_TIMEOUT)
        .await?;
    Ok(PairingInfo {
        session_id: text(&info, "sessionId").unwrap_or_default(),
        mode: mode.to_owned(),
        code: text(&info, "code"),
        uri: text(&info, "uri"),
        expires_at: text(&info, "expiresAt").unwrap_or_default(),
    })
}

pub async fn accept(
    link: &dyn Link,
    code_or_uri: &str,
    name: Option<&str>,
) -> Result<Friend, EngineError> {
    let mut params = json!({"code": code_or_uri.trim()});
    if let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) {
        params["name"] = json!(clean_name(name)?);
    }
    match link
        .call("v1.pair.accept", params, std::time::Duration::from_secs(60))
        .await
    {
        Ok(peer) => friend_from(&peer).ok_or_else(|| {
            error(
                "p2p.rpc-error",
                "The daemon did not describe the new friend.",
            )
        }),
        Err(e) if e.rpc_code == Some(AUTH_FAILED) => {
            Err(error("p2p.wrong-code", "That code or link did not work."))
        }
        Err(e) => Err(e.into()),
    }
}

pub async fn cancel(link: &dyn Link, session_id: &str) -> Result<(), EngineError> {
    link.call(
        "v1.pair.cancel",
        json!({"sessionId": session_id}),
        CALL_TIMEOUT,
    )
    .await?;
    Ok(())
}

pub async fn rename(link: &dyn Link, device_id: &str, name: &str) -> Result<(), EngineError> {
    let (id, name) = (device(device_id)?, clean_name(name)?);
    link.call(
        "v1.peer.set",
        json!({"peer": id, "name": name}),
        CALL_TIMEOUT,
    )
    .await?;
    Ok(())
}

pub async fn remove(link: &dyn Link, device_id: &str) -> Result<(), EngineError> {
    link.call(
        "v1.peers.remove",
        json!({"deviceId": device(device_id)?}),
        CALL_TIMEOUT,
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_peer_becomes_a_friend_with_its_role_shown_as_is() {
        let peer = json!({"deviceId": "ABCDEFG-1", "remoteName": "Ann", "role": "restricted",
            "state": "connected-lan", "transport": "quic", "rttMillis": 1.5});
        let friend = friend_from(&peer);
        assert_eq!(friend.as_ref().map(|f| f.name.as_str()), Some("Ann"));
        assert_eq!(friend.as_ref().map(|f| f.role.as_str()), Some("restricted"));
        assert_eq!(friend.and_then(|f| f.rtt_millis), Some(1.5));
        assert!(friend_from(&json!({"name": "no id"})).is_none());
    }

    #[test]
    fn names_are_one_to_sixty_four_characters_without_controls() {
        assert_eq!(clean_name("  Ann ").ok().as_deref(), Some("Ann"));
        assert!(clean_name("").is_err() && clean_name("   ").is_err());
        assert!(clean_name(&"x".repeat(65)).is_err());
        assert!(clean_name("a\nb").is_err());
        assert!(clean_name(&"é".repeat(64)).is_ok());
    }
}
