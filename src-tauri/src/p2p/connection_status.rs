//! What the window shows about reachability: the daemon's `v1.status` mapped to one DTO, plus
//! what the launcher knows (IPv6 detection, what was applied at start). Every field of the
//! daemon's answer is optional here and unknown fields are ignored.

use serde::Serialize;
use serde_json::Value;

use super::connection_host::Ipv6Runtime;
use super::connection_settings::ConnectionSettings;
use super::connection_start::StartSignature;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NatMapping {
    pub method: String,
    pub protocol: String,
    pub internal: String,
    pub external: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryServer {
    pub url: String,
    pub announce: bool,
    pub lookup: bool,
    pub last_announce: Option<String>,
    pub error: Option<String>,
}

/// Reserved for p2p v0.2.0 (`v1.status.listenErrors`); always empty on v0.1.0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListenError {
    pub address: String,
    pub reason: String,
    pub message: String,
    pub fallback: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ipv6Status {
    pub setting: bool,
    /// `off`, `listening` or `unavailable`.
    pub state: &'static str,
    pub reason: Option<&'static str>,
    pub address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Helping {
    pub devices: bool,
    pub friends: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionStatus {
    pub running: bool,
    pub listen: Vec<String>,
    pub external_addresses: Vec<String>,
    pub nat_mappings: Vec<NatMapping>,
    pub relay: Option<String>,
    pub global_discovery: Vec<DiscoveryServer>,
    pub lan_discovery: bool,
    pub ipv6: Ipv6Status,
    pub listen_errors: Vec<ListenError>,
    pub restart_needed: bool,
    pub helping: Helping,
}

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    let all = value.get(key).and_then(Value::as_array);
    let all = all.map(|a| a.iter().filter_map(Value::as_str));
    all.map(|a| a.map(str::to_owned).collect())
        .unwrap_or_default()
}

fn objects<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|v| v.is_object())
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// The relay the daemon uses: a plain address, or an object naming one.
fn relay_of(status: &Value) -> Option<String> {
    let relay = status.get("relay")?;
    relay.as_str().map(str::to_owned).or_else(|| {
        ["address", "url", "id"]
            .iter()
            .find_map(|key| text(relay, key))
    })
}

fn lan_of(status: &Value) -> bool {
    match status.get("lanDiscovery") {
        Some(Value::Bool(on)) => *on,
        Some(other) => flag(other, "enabled"),
        None => false,
    }
}

fn ipv6_status(
    settings: &ConnectionSettings,
    listen: &[String],
    runtime: Ipv6Runtime,
) -> Ipv6Status {
    let setting = settings.ipv6;
    let address = match runtime {
        Ipv6Runtime::Probed(addr) => Some(addr.to_string()),
        _ => None,
    };
    let (state, reason) = if !setting {
        ("off", None)
    } else if listen.iter().any(|a| a.contains("[::]")) {
        ("listening", None)
    } else if let Ipv6Runtime::Unavailable(why) = runtime {
        ("unavailable", Some(why.as_code()))
    } else {
        ("off", None)
    };
    Ipv6Status {
        setting,
        state,
        reason,
        address: address.filter(|_| state == "listening"),
    }
}

/// `status` is `v1.status`'s result while the daemon runs, `None` when it does not.
pub fn map_status(
    status: Option<&Value>,
    settings: &ConnectionSettings,
    runtime: Ipv6Runtime,
    applied: Option<&StartSignature>,
) -> ConnectionStatus {
    let empty = Value::Null;
    let running = status.is_some();
    let status = status.unwrap_or(&empty);
    let listen = strings(status, "listen");
    ConnectionStatus {
        running,
        external_addresses: strings(status, "externalAddresses"),
        nat_mappings: objects(status, "natMappings")
            .map(|m| NatMapping {
                method: text(m, "method").unwrap_or_default(),
                protocol: text(m, "protocol").unwrap_or_default(),
                internal: text(m, "internal").unwrap_or_default(),
                external: text(m, "external").unwrap_or_default(),
                expires_at: text(m, "expiresAt"),
            })
            .collect(),
        relay: relay_of(status),
        global_discovery: objects(status, "globalDiscovery")
            .map(|d| DiscoveryServer {
                url: text(d, "url").unwrap_or_default(),
                announce: flag(d, "announce"),
                lookup: flag(d, "lookup"),
                last_announce: text(d, "lastAnnounce"),
                error: text(d, "error"),
            })
            .collect(),
        lan_discovery: lan_of(status),
        ipv6: ipv6_status(settings, &listen, runtime),
        listen_errors: objects(status, "listenErrors")
            .map(|e| ListenError {
                address: text(e, "address").unwrap_or_default(),
                reason: text(e, "reason").unwrap_or_default(),
                message: text(e, "message").unwrap_or_default(),
                fallback: text(e, "fallback"),
            })
            .collect(),
        restart_needed: running && applied.is_some_and(|a| a.differs(settings)),
        helping: Helping {
            devices: settings.help_devices,
            friends: settings.effective_help_friends(),
        },
        listen,
    }
}

#[cfg(test)]
#[path = "connection_status_tests.rs"]
mod tests;
