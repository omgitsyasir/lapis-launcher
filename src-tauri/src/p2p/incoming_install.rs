//! Installing what a friend offered: games through the engine, extensions through the usual
//! trust flow. Split from `incoming.rs`, which holds the inbox itself.

use std::path::Path;

use lapis_engine::{EngineError, InstalledExtension, TransferJob, TransferState};
use lapis_p2p::card::Card;
use serde_json::json;

use super::host::{P2pEvent, P2pHost};
use super::inbox::*;
use super::incoming::{not_waiting, text};
use super::receive::{game_request, pull_extension};
use super::rpc::CALL_TIMEOUT;
use super::supervisor_types::Link;
use crate::library_edit::error;

/// A folder name for a game's title.
pub fn folder_name(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .take(100)
        .collect();
    let cleaned = cleaned
        .trim_matches(|c: char| c == '.' || c == ' ')
        .to_owned();
    if cleaned.is_empty() {
        "game".to_owned()
    } else {
        cleaned
    }
}

impl P2pHost {
    /// The user chose a library folder: the engine installs the game from the friend.
    pub async fn install_game(&self, id: &str, destination: &str) -> Result<(), EngineError> {
        let offer = self
            .waiting(id, &[OfferState::Ready, OfferState::Failed])
            .await?;
        let (Card::Game(card), _) = self.card_of(id)? else {
            return Err(not_waiting());
        };
        let folder = Path::new(destination);
        if !folder.is_absolute() {
            return Err(error("p2p.bad-offer", "Pick a folder for the game."));
        }
        let target = folder.join(folder_name(&card.title));
        let request = game_request(&card, &offer.from.device_id, &offer.from.name, &target)?;
        let queued = self.engine.enqueue(request).await?;
        if let Ok(mut jobs) = self.installing.lock() {
            jobs.insert(queued.job.id, id.to_owned());
        }
        self.update(id, |o| {
            o.state = OfferState::Installing;
            o.error = None;
        })
        .await;
        Ok(())
    }

    /// An engine job moved: the offer it installs is done or failed.
    pub async fn job_changed(&self, job: &TransferJob) {
        if job.driver_key != "p2p" {
            return;
        }
        let Some(id) = self
            .installing
            .lock()
            .ok()
            .and_then(|j| j.get(&job.id).cloned())
        else {
            return;
        };
        match job.state {
            TransferState::Completed => {
                self.forget_job(&job.id);
                self.update(&id, |o| o.state = OfferState::Done).await;
                if let Ok(mut cards) = self.cards.lock() {
                    cards.remove(&id);
                }
                self.persist_received().await;
            }
            TransferState::Failed | TransferState::Cancelled => {
                self.forget_job(&job.id);
                let error = job.error.as_ref().map_or(
                    OfferError {
                        code: "p2p.transfer-failed".to_owned(),
                        message: "The install did not finish.".to_owned(),
                    },
                    |e| OfferError {
                        code: e.code.clone(),
                        message: e.message.clone(),
                    },
                );
                self.update(&id, |o| {
                    o.state = OfferState::Failed;
                    o.error = Some(error);
                })
                .await;
            }
            _ => {}
        }
    }

    fn forget_job(&self, job: &uuid::Uuid) {
        if let Ok(mut jobs) = self.installing.lock() {
            jobs.remove(job);
        }
    }

    /// Pulls the offered package, checks it against the card and hands it to the engine. It
    /// arrives disabled and unapproved; the window then runs the normal trust flow.
    pub async fn install_extension(&self, id: &str) -> Result<InstalledExtension, EngineError> {
        let offer = self
            .waiting(id, &[OfferState::Ready, OfferState::Failed])
            .await?;
        let (Card::Extension(card), _) = self.card_of(id)? else {
            return Err(not_waiting());
        };
        let link = self.link()?;
        self.update(id, |o| {
            o.state = OfferState::Installing;
            o.error = None;
        })
        .await;
        let dir = self.paths.inbox().join(format!("{id}-x"));
        let host = self.clone();
        let offer_id = id.to_owned();
        let progress = move |done, total| {
            host.emit(P2pEvent::ExtensionProgress {
                offer_id: offer_id.clone(),
                bytes_done: done,
                bytes_total: total,
            });
        };
        let result =
            match pull_extension(&*link, &offer.from.device_id, &card, &dir, progress).await {
                Ok(zip) => self.engine.install_extension_file(&zip).await,
                Err(e) => Err(e),
            };
        let _ = std::fs::remove_dir_all(&dir);
        match result {
            Ok(installed) => {
                self.update(id, |o| o.state = OfferState::Done).await;
                if let Ok(mut cards) = self.cards.lock() {
                    cards.remove(id);
                }
                self.persist_received().await;
                Ok(installed)
            }
            Err(e) => {
                let failure = OfferError {
                    code: e.code.to_owned(),
                    message: e.message.clone(),
                };
                self.update(id, |o| {
                    o.state = OfferState::Failed;
                    o.error = Some(failure);
                })
                .await;
                Err(e)
            }
        }
    }

    /// Reads the daemon's transfer list again: offers that arrived while events were missed.
    pub async fn resync_incoming(&self, link: &dyn Link) {
        let Ok(all) = link.call("v1.transfer.list", json!({}), CALL_TIMEOUT).await else {
            return;
        };
        for t in all.as_array().map(Vec::as_slice).unwrap_or_default() {
            if text(t, "direction") != "in" {
                continue;
            }
            let id = text(t, "id");
            let known = self
                .incoming
                .lock()
                .await
                .iter()
                .find(|o| o.offer_id == id)
                .map(|o| o.state);
            match (text(t, "state"), known) {
                ("offered" | "pending", None) => {
                    let offer = json!({"id": id, "deviceId": text(t, "peer"), "name": text(t, "name"),
                        "files": t.get("files"), "bytes": t.get("bytesTotal")});
                    self.on_offered(link, &offer).await;
                }
                ("completed", Some(OfferState::Receiving)) => self.on_card_arrived(id).await,
                (
                    "failed" | "cancelled" | "rejected",
                    Some(OfferState::Receiving | OfferState::Pending),
                ) => {
                    self.on_card_failed(id, text(t, "error")).await;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::folder_name;

    #[test]
    fn a_title_becomes_a_safe_folder_name() {
        assert_eq!(
            folder_name("Half-Life: Opposing Force"),
            "Half-Life_ Opposing Force"
        );
        for hostile in ["..\\..\\evil", "../../evil", "C:\\x", "a\nb", "con?"] {
            let name = folder_name(hostile);
            assert!(
                !name.contains(['/', '\\', ':', '?']) && !name.chars().any(char::is_control),
                "{name}"
            );
        }
        assert_eq!(folder_name("..."), "game");
        assert_eq!(folder_name("   "), "game");
        assert_eq!(folder_name(&"x".repeat(300)).len(), 100);
    }
}
