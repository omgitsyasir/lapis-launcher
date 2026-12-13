//! What survives a restart: offers this device made (`p2p-offers.json`) and cards received
//! and not yet installed (`p2p-received.json`), both under `<data_dir>/launcher`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::inbox::IncomingOffer;

/// A friend an offer was made to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FriendOffer {
    pub device_id: String,
    /// Seconds since the Unix epoch.
    pub offered_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingRecord {
    pub share: String,
    /// `game` or `extension`.
    pub kind: String,
    pub title: String,
    pub game_id: Option<String>,
    pub extension_id: Option<String>,
    pub version: Option<String>,
    /// What the share serves: the install folder, or the single zip.
    pub path: String,
    pub tree_hash: Option<String>,
    pub friends: Vec<FriendOffer>,
    /// Why the share is not standing now, if it is not.
    pub withdrawn: Option<String>,
}

/// A card that was accepted and parsed, kept until it is installed or dismissed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivedRecord {
    pub offer: IncomingOffer,
    pub card: Value,
}

pub struct OfferStore {
    dir: PathBuf,
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Vec<T> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            eprintln!("[p2p] ignoring {}: {e}", path.display());
            Vec::new()
        }),
        Err(_) => Vec::new(),
    }
}

fn write<T: Serialize>(path: &Path, items: &[T]) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(items).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    lapis_fs::write_atomic(path, &bytes).map_err(|e| e.to_string())
}

impl OfferStore {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: data_dir.join("launcher"),
        }
    }

    fn outgoing_path(&self) -> PathBuf {
        self.dir.join("p2p-offers.json")
    }

    fn received_path(&self) -> PathBuf {
        self.dir.join("p2p-received.json")
    }

    pub fn outgoing(&self) -> Vec<OutgoingRecord> {
        read(&self.outgoing_path())
    }

    pub fn save_outgoing(&self, records: &[OutgoingRecord]) -> Result<(), String> {
        write(&self.outgoing_path(), records)
    }

    pub fn received(&self) -> Vec<ReceivedRecord> {
        read(&self.received_path())
    }

    pub fn save_received(&self, records: &[ReceivedRecord]) -> Result<(), String> {
        write(&self.received_path(), records)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::p2p::inbox::{OfferKind, OfferState, Sender};
    use crate::p2p::Scratch;

    #[test]
    fn records_survive_a_round_trip_and_a_missing_or_broken_file_is_empty(
    ) -> Result<(), Box<dyn Error>> {
        let scratch = Scratch::new()?;
        let store = OfferStore::new(&scratch.0);
        assert!(store.outgoing().is_empty() && store.received().is_empty());
        let outgoing = OutgoingRecord {
            share: "t-1".to_owned(),
            kind: "game".to_owned(),
            title: "G".to_owned(),
            game_id: Some("id".to_owned()),
            extension_id: None,
            version: None,
            path: "C:/g".to_owned(),
            tree_hash: Some("tree:blake3:00".to_owned()),
            friends: vec![FriendOffer {
                device_id: "A".to_owned(),
                offered_at: 5,
            }],
            withdrawn: None,
        };
        store.save_outgoing(std::slice::from_ref(&outgoing))?;
        assert_eq!(store.outgoing(), [outgoing]);
        let received = ReceivedRecord {
            offer: IncomingOffer {
                offer_id: "o1".to_owned(),
                from: Sender {
                    device_id: "A".to_owned(),
                    name: "Ann".to_owned(),
                },
                kind: OfferKind::Game,
                state: OfferState::Ready,
                received_at: "2026-01-01T00:00:00Z".to_owned(),
                summary: None,
                error: None,
            },
            card: serde_json::json!({"lapisOffer": 1}),
        };
        store.save_received(std::slice::from_ref(&received))?;
        assert_eq!(store.received(), [received]);
        std::fs::write(
            scratch.0.join("launcher").join("p2p-offers.json"),
            b"not json",
        )?;
        assert!(store.outgoing().is_empty());
        Ok(())
    }
}
