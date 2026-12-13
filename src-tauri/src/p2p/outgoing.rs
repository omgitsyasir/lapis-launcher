//! Offers this device makes: cards, shares, withdrawal, expiry and the upkeep that keeps a
//! game's share standing only while its files are the ones that were offered.

use std::path::Path;
use std::time::SystemTime;

use lapis_engine::EngineError;
use serde_json::{json, Value};
use uuid::Uuid;

use super::daemon_file::epoch_secs;
use super::host::{P2pEvent, P2pHost};
use super::inbox::valid_id;
use super::offer_extension::{build_package, extension_card};
use super::offer_game::{game_card, prepare, OfferFile};
use super::offers_store::{FriendOffer, OutgoingRecord};
pub use super::outgoing_list::{OutgoingFriend, OutgoingOffer};
use super::pairing::{friends, Friend};
use super::rpc::CALL_TIMEOUT;
use super::shares;
use super::supervisor_types::Link;
use crate::library_edit::error;

pub(super) fn now() -> u64 {
    epoch_secs(SystemTime::now())
}

pub(super) fn norm(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

pub(super) fn internal(e: impl std::fmt::Display) -> EngineError {
    error("p2p.rpc-error", &e.to_string())
}

/// A failed mirror: a clear code when the volume is too full.
pub(super) fn mirror_error(e: std::io::Error) -> EngineError {
    match super::mirror::no_space(&e) {
        Some(full) => error("p2p.noSpace", &full.to_string()),
        None => internal(e),
    }
}

pub(super) async fn read_shares(link: &dyn Link) -> Result<Vec<Value>, EngineError> {
    let value = link
        .call("v1.config.get", json!({"path": "shares"}), CALL_TIMEOUT)
        .await?;
    Ok(value.as_array().cloned().unwrap_or_default())
}

pub(super) async fn write_shares(link: &dyn Link, shares: &[Value]) -> Result<(), EngineError> {
    link.call(
        "v1.config.set",
        json!({"path": "shares", "value": shares}),
        CALL_TIMEOUT,
    )
    .await?;
    Ok(())
}

/// Every id must be a paired device.
async fn require_friends(link: &dyn Link, ids: &[String]) -> Result<Vec<Friend>, EngineError> {
    let paired = friends(link).await?;
    ids.iter()
        .map(|id| {
            paired
                .iter()
                .find(|f| &f.device_id == id && valid_id(id))
                .cloned()
                .ok_or_else(|| {
                    error(
                        "p2p.not-friend",
                        "You can only send to devices you have paired with.",
                    )
                })
        })
        .collect()
}

impl P2pHost {
    pub(super) fn save_records(&self, records: &[OutgoingRecord]) {
        for gone in self
            .store
            .outgoing()
            .iter()
            .filter(|old| old.kind == "game")
        {
            if !records.iter().any(|r| r.share == gone.share) {
                super::mirror::remove(&self.paths.mirrors(), Path::new(&gone.path));
            }
        }
        if let Err(e) = self.store.save_outgoing(records) {
            eprintln!("[p2p] could not save offers: {e}");
        }
        self.emit(P2pEvent::OutgoingChanged);
    }

    /// Writes the card for each friend, lets them pull the share, and pushes the card.
    async fn deliver(
        &self,
        link: &dyn Link,
        file: &OfferFile,
        path: &str,
        to: &[Friend],
    ) -> Result<(), EngineError> {
        let mut cards = Vec::new();
        for friend in to {
            let dir = self.paths.outbox().join(&friend.device_id);
            std::fs::create_dir_all(&dir).map_err(internal)?;
            let card = dir.join(&file.file_name);
            lapis_fs::write_atomic(&card, &file.bytes).map_err(internal)?;
            cards.push((friend.device_id.clone(), card));
        }
        let mut list = read_shares(link).await?;
        to.iter()
            .for_each(|f| shares::upsert(&mut list, &file.share, path, &f.device_id));
        write_shares(link, &list).await?;
        for (peer, card) in cards {
            let params = json!({"peer": peer, "path": card.to_string_lossy()});
            link.call("v1.transfer.send", params, CALL_TIMEOUT).await?;
        }
        Ok(())
    }

    fn remember(&self, mut record: OutgoingRecord, to: &[Friend]) {
        let mut records = self.store.outgoing();
        let at = now();
        match records.iter_mut().find(|r| r.share == record.share) {
            Some(existing) => {
                for friend in to {
                    existing.friends.retain(|f| f.device_id != friend.device_id);
                    existing.friends.push(FriendOffer {
                        device_id: friend.device_id.clone(),
                        offered_at: at,
                    });
                }
                existing.withdrawn = None;
                existing.path = record.path;
            }
            None => {
                record.friends = to
                    .iter()
                    .map(|f| FriendOffer {
                        device_id: f.device_id.clone(),
                        offered_at: at,
                    })
                    .collect();
                records.push(record);
            }
        }
        self.save_records(&records);
    }

    pub async fn offer_game(
        &self,
        game_id: Uuid,
        friend_ids: Vec<String>,
    ) -> Result<(), EngineError> {
        let link = self.link()?;
        let to = require_friends(&*link, &friend_ids).await?;
        let game = self
            .engine
            .game(game_id)
            .await?
            .ok_or_else(|| error("p2p.not-shareable", "That game is not in the library."))?;
        let checked = game.clone();
        let prepared = tokio::task::spawn_blocking(move || prepare(&checked))
            .await
            .map_err(internal)??;
        let file = game_card(&game, &prepared, now())?;
        let safe: String = file
            .share
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        let root = self.paths.mirrors();
        let mirror = root.join(safe);
        let (from, at, size) = (
            prepared.install_dir.clone(),
            mirror.clone(),
            prepared.size_bytes,
        );
        tokio::task::spawn_blocking(move || super::mirror::build(&root, &from, &at, size))
            .await
            .map_err(internal)?
            .map_err(mirror_error)?;
        let _turn = self.shares.lock().await;
        let path = mirror.to_string_lossy().into_owned();
        self.deliver(&*link, &file, &path, &to).await?;
        let record = OutgoingRecord {
            share: file.share.clone(),
            kind: "game".to_owned(),
            title: game.title.clone(),
            game_id: Some(game_id.to_string()),
            extension_id: None,
            version: None,
            path,
            tree_hash: Some(prepared.tree_hash),
            friends: Vec::new(),
            withdrawn: None,
        };
        self.remember(record, &to);
        Ok(())
    }

    pub async fn offer_extension(
        &self,
        extension_id: &str,
        friend_ids: Vec<String>,
    ) -> Result<(), EngineError> {
        let link = self.link()?;
        let to = require_friends(&*link, &friend_ids).await?;
        let overview = self.engine.extensions().await?;
        let record = overview
            .extensions
            .into_iter()
            .find(|e| e.id == extension_id)
            .ok_or_else(|| error("p2p.not-shareable", "That extension is not installed."))?;
        let (outbox_ext, scratch) = (
            self.paths.outbox().join("ext"),
            self.paths.tmp().join(Uuid::new_v4().to_string()),
        );
        let built = tokio::task::spawn_blocking({
            let (record, scratch) = (record.clone(), scratch.clone());
            move || build_package(&record, &outbox_ext, &scratch)
        })
        .await
        .map_err(internal)?;
        let _ = std::fs::remove_dir_all(&scratch);
        let package = built?;
        let file = extension_card(&record, &package, now())?;
        let _turn = self.shares.lock().await;
        let path = package.zip.to_string_lossy().into_owned();
        self.deliver(&*link, &file, &path, &to).await?;
        let entry = OutgoingRecord {
            share: file.share.clone(),
            kind: "extension".to_owned(),
            title: record.display_name.clone(),
            game_id: None,
            extension_id: Some(record.id.clone()),
            version: Some(record.version.clone()),
            path,
            tree_hash: None,
            friends: Vec::new(),
            withdrawn: None,
        };
        self.remember(entry, &to);
        Ok(())
    }

    /// Cancels uploads of `path` to `friend` (or to anyone).
    pub(super) async fn cancel_uploads(&self, link: &dyn Link, path: &str, friend: Option<&str>) {
        let Ok(all) = link.call("v1.transfer.list", json!({}), CALL_TIMEOUT).await else {
            return;
        };
        for t in all.as_array().map(Vec::as_slice).unwrap_or_default() {
            let text = |k: &str| t.get(k).and_then(Value::as_str).unwrap_or_default();
            let live = matches!(
                text("state"),
                "active" | "pending" | "waiting" | "offered" | "requested"
            );
            let ours = text("direction") == "out" && norm(text("source")).starts_with(&norm(path));
            if live && ours && friend.is_none_or(|f| f == text("peer")) {
                let _ = link
                    .call(
                        "v1.transfer.cancel",
                        json!({"id": text("id")}),
                        CALL_TIMEOUT,
                    )
                    .await;
            }
        }
    }

    /// Takes one friend (or everyone) off a share and stops what they are pulling.
    pub async fn withdraw(&self, share: &str, friend: Option<&str>) -> Result<(), EngineError> {
        let link = self.link()?;
        let _turn = self.shares.lock().await;
        let mut records = self.store.outgoing();
        let Some(record) = records.iter().find(|r| r.share == share).cloned() else {
            return Ok(());
        };
        let mut list = read_shares(&*link).await?;
        match friend {
            Some(f) => shares::remove_friend(&mut list, share, f),
            None => shares::remove(&mut list, share),
        }
        write_shares(&*link, &list).await?;
        self.cancel_uploads(&*link, &record.path, friend).await;
        records.retain_mut(|r| {
            if r.share == share {
                r.friends
                    .retain(|f| friend.is_some_and(|x| x != f.device_id));
            }
            !r.friends.is_empty()
        });
        self.save_records(&records);
        Ok(())
    }
}
