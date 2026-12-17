//! The launcher's own reachability settings for the lapis-p2p daemon: STUN servers, IPv6,
//! "help my devices connect", "also help friends", the relay cap and custom servers. They live
//! in `<data_dir>/launcher/p2p-connection.json`, one file per launcher. They are deliberately
//! not core host settings (those sync across the user's devices; reachability is per machine).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Three different operators, so one outage does not blind us. Every STUN server sees the
/// user's IP address, so the list stays small. The launcher owns this list, never p2p.
pub const DEFAULT_STUN_SERVERS: [&str; 3] = [
    "stun.cloudflare.com:3478",
    "stun.l.google.com:19302",
    "global.stun.twilio.com:3478",
];

/// The relay cap in bytes per second. The daemon applies it per requesting peer and per
/// direction (not in total). 1 MB/s (about 8 Mbit/s) leaves a typical 10 to 20 Mbit/s home
/// uplink usable for the owner's own games while a relayed friend still moves saves and small
/// packs. A relay is a last resort for NATs that cannot punch, so slow-but-safe is the right
/// default. 0 means unlimited and is allowed only as an explicit user choice.
pub const DEFAULT_RELAY_BYTES_PER_SEC: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionSettings {
    /// A missing key means the defaults; an explicitly stored empty list stays empty.
    #[serde(default = "default_stun")]
    pub stun_servers: Vec<String>,
    #[serde(default = "yes")]
    pub ipv6: bool,
    /// Turns the daemon's discovery and relay host modules on for the user's own devices.
    #[serde(default)]
    pub help_devices: bool,
    /// Nested under `help_devices`: also lets directly paired friends use those modules.
    #[serde(default)]
    pub help_friends: bool,
    #[serde(default = "default_cap")]
    pub relay_max_bytes_per_sec: u64,
    /// Advanced: extra `discovery.global` entries.
    #[serde(default)]
    pub discovery_servers: Vec<String>,
    /// Advanced: extra `relays` entries.
    #[serde(default)]
    pub relays: Vec<String>,
}

fn default_stun() -> Vec<String> {
    DEFAULT_STUN_SERVERS.map(str::to_owned).to_vec()
}

fn yes() -> bool {
    true
}

fn default_cap() -> u64 {
    DEFAULT_RELAY_BYTES_PER_SEC
}

/// The file's shape: the version, then the settings.
#[derive(Serialize)]
struct Stored<'a> {
    v: u32,
    #[serde(flatten)]
    settings: &'a ConnectionSettings,
}

impl ConnectionSettings {
    pub fn defaults() -> Self {
        Self {
            stun_servers: default_stun(),
            ipv6: true,
            help_devices: false,
            help_friends: false,
            relay_max_bytes_per_sec: DEFAULT_RELAY_BYTES_PER_SEC,
            discovery_servers: Vec::new(),
            relays: Vec::new(),
        }
    }

    /// Friends are helped only when this device helps at all.
    pub fn effective_help_friends(&self) -> bool {
        self.help_devices && self.help_friends
    }
}

/// `<data_dir>/launcher/p2p-connection.json`.
pub fn connection_path(data_dir: &Path) -> PathBuf {
    data_dir.join("launcher").join("p2p-connection.json")
}

/// The saved settings; the defaults for a missing, unreadable or garbage file.
pub fn load(path: &Path) -> ConnectionSettings {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_else(ConnectionSettings::defaults)
}

pub fn save(path: &Path, settings: &ConnectionSettings) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(&Stored { v: 1, settings }).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    lapis_fs::write_atomic(path, &text).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "connection_settings_tests.rs"]
mod tests;
