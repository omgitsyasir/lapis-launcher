//! Offers pushed to this device: which ones are refused untouched, how a received card
//! folder is read, and the shape the window sees. Nothing here accepts anything.

use std::path::{Path, PathBuf};

use lapis_engine::EngineError;
use lapis_p2p::card::{offer_file_share, Card, OFFER_FILE_MAX};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::library_edit::error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OfferKind {
    Game,
    Extension,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OfferState {
    Pending,
    Receiving,
    Ready,
    Installing,
    Done,
    Invalid,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sender {
    pub device_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canonical_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomingOffer {
    pub offer_id: String,
    pub from: Sender,
    pub kind: OfferKind,
    pub state: OfferState,
    pub received_at: String,
    pub summary: Option<Summary>,
    pub error: Option<OfferError>,
}

pub fn bad_offer(detail: &str) -> EngineError {
    eprintln!("[p2p] bad offer: {detail}");
    error("p2p.bad-offer", "offer is invalid")
}

/// Transfer and device ids go into folder names, so only these characters are allowed.
pub fn valid_id(id: &str) -> bool {
    (1..=128).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// The kind a card file name stands for.
pub fn kind_of(file_name: &str) -> Option<OfferKind> {
    let share = offer_file_share(file_name)?;
    Some(if share.starts_with("t-") {
        OfferKind::Game
    } else {
        OfferKind::Extension
    })
}

/// DESIGN 6: an offer from a stranger, with an odd name, with more than one file or with more
/// than a card's worth of bytes is rejected without asking.
pub fn should_auto_reject(
    paired: &[String],
    device_id: &str,
    name: &str,
    files: i64,
    bytes: i64,
) -> bool {
    !paired.iter().any(|p| p == device_id)
        || offer_file_share(name).is_none()
        || files != 1
        || !(0..=OFFER_FILE_MAX as i64).contains(&bytes)
}

/// File-name prefix of the lapis-p2p sidecar's sync hints.
pub const SYNC_PREFIX: &str = "lapis-sync-";

/// Sync traffic from one of this user's own devices: the name starts with [`SYNC_PREFIX`] and
/// the sender's daemon role is `full` or `admin` (from `v1.peers.list`; the device-group Remote
/// counts both as members, and the launcher never grants either to friends). The prefix is a
/// stopgap until the daemon has a transfer tag or app channel.
pub fn is_own_sync_traffic(name: &str, peer_role: Option<&str>) -> bool {
    name.starts_with(SYNC_PREFIX) && matches!(peer_role, Some("full" | "admin"))
}

/// The one regular file in `dir`, which must hold nothing else: no links, no folders.
pub fn sole_regular_file(dir: &Path) -> Result<(String, PathBuf), EngineError> {
    let entries = std::fs::read_dir(dir).map_err(|e| bad_offer(&e.to_string()))?;
    let mut found = Vec::new();
    for entry in entries {
        found.push(entry.map_err(|e| bad_offer(&e.to_string()))?);
    }
    let [entry] = found.as_slice() else {
        return Err(bad_offer("the folder does not hold exactly one entry"));
    };
    let meta = std::fs::symlink_metadata(entry.path()).map_err(|e| bad_offer(&e.to_string()))?;
    if !meta.file_type().is_file() {
        return Err(bad_offer("the entry is not a regular file"));
    }
    let name = entry
        .file_name()
        .into_string()
        .map_err(|_| bad_offer("the file name is not text"))?;
    Ok((name, entry.path()))
}

/// The folder an accepted card landed in: one file named like a card, at most 64 KiB.
pub fn read_card_folder(dir: &Path) -> Result<(String, Vec<u8>), EngineError> {
    let (name, path) = sole_regular_file(dir)?;
    if offer_file_share(&name).is_none() {
        return Err(bad_offer("the file is not named like an offer card"));
    }
    let size = std::fs::metadata(&path)
        .map_err(|e| bad_offer(&e.to_string()))?
        .len();
    if size > OFFER_FILE_MAX as u64 {
        return Err(bad_offer("the card is larger than 64 KiB"));
    }
    let bytes = std::fs::read(&path).map_err(|e| bad_offer(&e.to_string()))?;
    Ok((name, bytes))
}

/// The one file of a pulled extension folder, which must be this platform's zip.
pub fn single_zip(dir: &Path, platform: &str) -> Result<PathBuf, EngineError> {
    let (name, path) = sole_regular_file(dir)?;
    if name != format!("lapis-extension-{platform}.zip") {
        return Err(bad_offer("the file is not the extension package"));
    }
    Ok(path)
}

/// What the window shows for a parsed card. `raw` is the card's JSON, read only for the
/// display name, which no check depends on.
pub fn summarize(card: &Card, raw: &Value) -> Summary {
    let text = |key: &str| raw.get(key).and_then(Value::as_str).map(str::to_owned);
    match card {
        Card::Game(g) => Summary {
            title: Some(g.title.clone()),
            canonical_id: Some(g.canonical_id.clone()),
            size_bytes: Some(g.size_bytes),
            file_count: Some(g.file_count),
            ..Summary::default()
        },
        Card::Extension(e) => Summary {
            id: Some(e.id.clone()),
            version: Some(e.version.clone()),
            display_name: text("displayName"),
            size_bytes: Some(e.size_bytes),
            ..Summary::default()
        },
    }
}

#[cfg(test)]
#[path = "inbox_tests.rs"]
mod tests;
