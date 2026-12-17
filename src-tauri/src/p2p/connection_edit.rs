//! THE one place that edits the running daemon's config for the connection settings, and the
//! one place that grants friends the two capabilities they need. Nothing here reads or sends a
//! role, and the config paths and override names below are constants, never window input.

use lapis_engine::EngineError;
use serde_json::{json, Value};

use super::connection_settings::ConnectionSettings;
use super::connection_validate::masked;
use super::inbox::valid_id;
use super::pairing;
use super::rpc::CALL_TIMEOUT;
use super::supervisor_types::Link;
use crate::library_edit::error;

/// Applies `edits` one `v1.config.set` at a time, in order, and stops at the first failure
/// with an error that names the path. On p2p v0.2.0 only this function changes (to a single
/// compare-and-set edit with `ifVersion`).
pub async fn edit_config(link: &dyn Link, edits: &[(String, Value)]) -> Result<(), EngineError> {
    for (path, value) in edits {
        let params = json!({"path": path, "value": value});
        if let Err(e) = link.call("v1.config.set", params, CALL_TIMEOUT).await {
            return Err(error(
                "p2p.rpc-error",
                // The daemon may echo a relay URL back; its token never leaves this function.
                &format!("Could not set {path}: {}", masked(&e.message)),
            ));
        }
    }
    Ok(())
}

/// The keys the daemon applies while it runs. Always all three, so turning the toggle off
/// turns the modules off.
pub fn live_calls(settings: &ConnectionSettings) -> Vec<(String, Value)> {
    vec![
        (
            "discoveryServer.enabled".to_owned(),
            json!(settings.help_devices),
        ),
        (
            "relayServer.enabled".to_owned(),
            json!(settings.help_devices),
        ),
        (
            "relayServer.maxBytesPerSec".to_owned(),
            json!(settings.relay_max_bytes_per_sec),
        ),
    ]
}

/// The keys the daemon reads only at start. `listen` is the full address list to write.
pub fn start_time_edits(settings: &ConnectionSettings, listen: &[String]) -> Vec<(String, Value)> {
    vec![
        ("listen.addresses".to_owned(), json!(listen)),
        ("nat.stunServers".to_owned(), json!(settings.stun_servers)),
        (
            "discovery.global".to_owned(),
            json!(settings.discovery_servers),
        ),
        ("relays".to_owned(), json!(settings.relays)),
    ]
}

/// Which of the two grants a peer's overrides hold: `Some(bool)` when set.
fn held(entry: &Value, name: &str) -> Option<bool> {
    entry.pointer(&format!("/overrides/{name}"))?.as_bool()
}

fn pinned(entry: &Value) -> bool {
    entry
        .get("introducedBy")
        .is_some_and(|v| !v.is_null() && v.as_str() != Some(""))
}

/// Makes every directly paired restricted friend match the toggles: with both on, the two
/// overrides `canDiscover` and `canRelay` are true; otherwise they are removed. Friends that
/// are already right get no call, introduced peers are left alone, and own devices (full and
/// admin) need nothing because their role covers it once the modules are on.
pub async fn reconcile_friend_grants(
    link: &dyn Link,
    settings: &ConnectionSettings,
) -> Result<(), EngineError> {
    let want = settings.effective_help_friends();
    let friends = pairing::friends(link).await?;
    let config = link
        .call("v1.config.get", json!({"path": "peers"}), CALL_TIMEOUT)
        .await?;
    let entries = config.as_array().cloned().unwrap_or_default();
    let mut first = None;
    for friend in friends.iter().filter(|f| valid_id(&f.device_id)) {
        let entry = entries
            .iter()
            .find(|e| e.get("deviceId").and_then(Value::as_str) == Some(&friend.device_id));
        let Some(entry) = entry.filter(|e| !pinned(e)) else {
            continue;
        };
        let (discover, relay) = (held(entry, "canDiscover"), held(entry, "canRelay"));
        let value = match (want, discover, relay) {
            (true, Some(true), Some(true)) => continue,
            (true, ..) => json!(true),
            (false, None, None) => continue,
            (false, ..) => Value::Null,
        };
        let params = json!({
            "peer": friend.device_id,
            "overrides": {"canDiscover": value, "canRelay": value},
        });
        if let Err(e) = link.call("v1.peer.set", params, CALL_TIMEOUT).await {
            first.get_or_insert_with(|| EngineError::from(e));
        }
    }
    first.map_or(Ok(()), Err)
}

#[cfg(test)]
#[path = "connection_edit_tests.rs"]
mod tests;
