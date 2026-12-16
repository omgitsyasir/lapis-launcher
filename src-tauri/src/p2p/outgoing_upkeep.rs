//! Upkeep of what this device offers: pulls that finished, removed friends, expiry and the
//! rules that keep a game's share honest. Split from `outgoing.rs`.

use std::path::PathBuf;

use lapis_engine::GameState;
use serde_json::{json, Value};
use uuid::Uuid;

use super::host::{P2pEvent, P2pHost};
use super::outgoing::{norm, now, read_shares, write_shares};
use super::rpc::CALL_TIMEOUT;
use super::shares::{self, Restore};
use super::supervisor_types::Link;
use lapis_engine::EngineError;

const PAUSED: &str = "Paused while the game runs or an emulator is applied";

impl P2pHost {
    /// A friend finished pulling: they leave the share's allow list.
    pub async fn upload_done(&self, transfer: &Value) {
        let (Ok(link), Some(id), Some(peer)) = (
            self.link(),
            transfer.get("id").and_then(Value::as_str),
            transfer.get("deviceId").and_then(Value::as_str),
        ) else {
            return;
        };
        let Ok(all) = link.call("v1.transfer.list", json!({}), CALL_TIMEOUT).await else {
            return;
        };
        let source = all
            .as_array()
            .and_then(|a| {
                a.iter()
                    .find(|t| t.get("id").and_then(Value::as_str) == Some(id))
            })
            .and_then(|t| t.get("source").and_then(Value::as_str))
            .map(norm);
        let Some(source) = source else { return };
        let share = self
            .store
            .outgoing()
            .into_iter()
            .find(|r| source.starts_with(&norm(&r.path)))
            .map(|r| r.share);
        if let Some(share) = share {
            if let Err(e) = self.withdraw(&share, Some(peer)).await {
                eprintln!("[p2p] could not end the offer after a pull: {e}");
            }
        }
    }

    /// A paired device is removed: gone from every share and from the offers.
    pub async fn remove_friend(&self, device_id: &str) -> Result<(), EngineError> {
        let link = self.link()?;
        super::pairing::remove(&*link, device_id).await?;
        let now = super::device_pairing::now();
        super::device_pairing::forget_peer(&self.device_store(), device_id, now);
        let _turn = self.shares.lock().await;
        let mut list = read_shares(&*link).await?;
        shares::remove_friend_everywhere(&mut list, device_id);
        write_shares(&*link, &list).await?;
        let mut records = self.store.outgoing();
        records.retain_mut(|r| {
            r.friends.retain(|f| f.device_id != device_id);
            !r.friends.is_empty()
        });
        self.save_records(&records);
        self.emit(P2pEvent::FriendsChanged);
        Ok(())
    }

    /// Expiry after seven days, then every game record is checked against its game.
    pub async fn sweep(&self) {
        let Ok(link) = self.link() else { return };
        let _turn = self.shares.lock().await;
        let mut records = self.store.outgoing();
        let offers: Vec<_> = records
            .iter()
            .flat_map(|r| {
                r.friends
                    .iter()
                    .map(|f| (r.share.clone(), f.device_id.clone(), f.offered_at))
            })
            .collect();
        let expired = shares::expired(&offers, now());
        if !expired.is_empty() {
            let Ok(mut list) = read_shares(&*link).await else {
                return;
            };
            for (share, friend) in &expired {
                shares::remove_friend(&mut list, share, friend);
            }
            if write_shares(&*link, &list).await.is_err() {
                return;
            }
            records.retain_mut(|r| {
                r.friends.retain(|f| {
                    !expired
                        .iter()
                        .any(|(s, d)| *s == r.share && *d == f.device_id)
                });
                !r.friends.is_empty()
            });
            self.save_records(&records);
        }
        let games: Vec<Uuid> = records
            .iter()
            .filter_map(|r| r.game_id.as_deref()?.parse().ok())
            .collect();
        for id in games {
            self.game_upkeep(&*link, id).await;
        }
    }

    /// A game started, exited or changed.
    pub async fn game_changed(&self, game_id: Uuid) {
        if !self
            .store
            .outgoing()
            .iter()
            .any(|r| r.game_id.as_deref() == Some(&game_id.to_string()))
        {
            return;
        }
        let Ok(link) = self.link() else { return };
        let _turn = self.shares.lock().await;
        self.game_upkeep(&*link, game_id).await;
    }

    /// DESIGN 5(e) for one game; the caller holds the shares turn.
    async fn game_upkeep(&self, link: &dyn Link, game_id: Uuid) {
        let game = self.engine.game(game_id).await.ok().flatten();
        let mut records = self.store.outgoing();
        let Ok(mut list) = read_shares(link).await else {
            return;
        };
        let before = list.clone();
        let mut dropped = Vec::new();
        for record in records
            .iter_mut()
            .filter(|r| r.game_id.as_deref() == Some(&game_id.to_string()))
        {
            let present = game.as_ref().filter(|g| {
                matches!(
                    g.state,
                    GameState::Installed | GameState::Running | GameState::Suspended
                ) && g.install_dir.is_some()
            });
            let Some(game) = present else {
                shares::remove(&mut list, &record.share);
                dropped.push(record.share.clone());
                continue;
            };
            let layers = game.overlay.layers.len();
            if shares::must_withdraw(game.state, layers) {
                if record.withdrawn.is_none() {
                    shares::remove(&mut list, &record.share);
                    record.withdrawn = Some(PAUSED.to_owned());
                }
            } else if record.withdrawn.is_some() {
                let dir = game.install_dir.clone().unwrap_or_default();
                let vanilla = shares::has_vanilla(&dir);
                let (expected, at) = (record.tree_hash.clone(), PathBuf::from(&record.path));
                let (same, mirrored, size) = if vanilla {
                    (false, false, 0)
                } else {
                    let (dir, at) = (dir.clone(), at.clone());
                    tokio::task::spawn_blocking(move || {
                        let hashed = lapis_fs::hash_tree(&dir).ok();
                        let size = hashed
                            .as_ref()
                            .map_or(0, |m| m.files.iter().map(|f| f.size).sum());
                        let same = hashed.is_some_and(|m| Some(m.root.to_string()) == expected);
                        let mirrored = same
                            && lapis_fs::hash_tree(&at)
                                .is_ok_and(|m| Some(m.root.to_string()) == expected);
                        (same, mirrored, size)
                    })
                    .await
                    .unwrap_or((false, false, 0))
                };
                match shares::restore_decision(game.state, layers, vanilla, || same) {
                    Restore::Yes => {
                        // An overlay may have written through the links; the files are mirrored
                        // again only when the standing mirror no longer matches.
                        if !mirrored {
                            let (root, from) = (self.paths.mirrors(), dir.clone());
                            let built = tokio::task::spawn_blocking(move || {
                                super::mirror::build(&root, &from, &at, size)
                            })
                            .await;
                            if !matches!(built, Ok(Ok(()))) {
                                record.withdrawn =
                                    Some("The files could not be prepared again.".to_owned());
                                continue;
                            }
                        }
                        for f in &record.friends {
                            shares::upsert(&mut list, &record.share, &record.path, &f.device_id);
                        }
                        record.withdrawn = None;
                    }
                    Restore::No(why) => record.withdrawn = Some(why.to_owned()),
                    Restore::Later => {}
                }
            }
        }
        if list != before {
            if let Err(e) = write_shares(link, &list).await {
                eprintln!("[p2p] could not update shares: {e}");
                return;
            }
        }
        records.retain(|r| !dropped.contains(&r.share));
        if records != self.store.outgoing() {
            self.save_records(&records);
        }
    }

    /// Whether anything here still needs the daemon (for `p2p_forget_device`).
    pub fn clear_offers(&self) {
        self.save_records(&[]);
    }
}
