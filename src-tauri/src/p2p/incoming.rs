//! Offers pushed to this device: what the host does with each event and each click. Nothing
//! is accepted, installed or enabled without a call from the window.

use std::path::PathBuf;
use std::time::SystemTime;

use lapis_engine::EngineError;
use lapis_p2p::card::{parse_card, Card};
use serde_json::{json, Value};

use super::checks::platform;
use super::daemon_file::{epoch_secs, rfc3339};
use super::host::{P2pEvent, P2pHost};
use super::inbox::*;
use super::offers_store::ReceivedRecord;
use super::pairing;
use super::rpc::CALL_TIMEOUT;
use super::supervisor_types::Link;
use crate::library_edit::error;

pub(super) fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub(super) fn not_waiting() -> EngineError {
    error("p2p.bad-offer", "That offer is not waiting for you.")
}

impl P2pHost {
    /// Offers that were ready when the launcher last ran. One that was installing starts over.
    pub fn load_received(&self) {
        let records = self.store.received();
        if let (Ok(mut list), Ok(mut cards)) = (self.incoming.try_lock(), self.cards.lock()) {
            for mut record in records {
                if record.offer.state == OfferState::Installing {
                    record.offer.state = OfferState::Ready;
                }
                cards.insert(record.offer.offer_id.clone(), record.card);
                list.push(record.offer);
            }
        }
    }

    pub async fn incoming_list(&self) -> Vec<IncomingOffer> {
        self.incoming.lock().await.clone()
    }

    /// Changes one offer, keeps the saved cards in step and tells the window.
    pub(super) async fn update(
        &self,
        id: &str,
        change: impl FnOnce(&mut IncomingOffer),
    ) -> Option<IncomingOffer> {
        let updated = {
            let mut list = self.incoming.lock().await;
            let offer = list.iter_mut().find(|o| o.offer_id == id)?;
            change(offer);
            offer.clone()
        };
        self.persist_received().await;
        self.emit(P2pEvent::IncomingChanged);
        Some(updated)
    }

    pub(super) async fn remove(&self, id: &str) {
        self.incoming.lock().await.retain(|o| o.offer_id != id);
        if let Ok(mut cards) = self.cards.lock() {
            cards.remove(id);
        }
        self.persist_received().await;
        self.emit(P2pEvent::IncomingChanged);
    }

    /// Cards that can still be installed are kept across restarts.
    pub(super) async fn persist_received(&self) {
        let list = self.incoming.lock().await.clone();
        let records: Vec<ReceivedRecord> = {
            let cards = self.cards.lock().map(|c| c.clone()).unwrap_or_default();
            list.into_iter()
                .filter_map(|offer| {
                    cards
                        .get(&offer.offer_id)
                        .cloned()
                        .map(|card| ReceivedRecord { offer, card })
                })
                .collect()
        };
        if let Err(e) = self.store.save_received(&records) {
            eprintln!("[p2p] could not save received offers: {e}");
        }
    }

    pub(super) fn inbox_dir(&self, id: &str) -> PathBuf {
        self.paths.inbox().join(id)
    }

    /// `transfer.offered`: refuse what the rules refuse, list the rest as pending.
    pub async fn on_offered(&self, link: &dyn Link, offer: &Value) {
        let (id, device, name) = (
            text(offer, "id"),
            text(offer, "deviceId"),
            text(offer, "name"),
        );
        let files = offer.get("files").and_then(Value::as_i64).unwrap_or(-1);
        let bytes = offer.get("bytes").and_then(Value::as_i64).unwrap_or(-1);
        let friends = pairing::friends(link).await.unwrap_or_default();
        let peer = friends.iter().find(|f| f.device_id == device);
        // Own devices' sync hints belong to the sidecar: not rejected, listed or moved here.
        if is_own_sync_traffic(name, peer.map(|f| f.role.as_str())) {
            return;
        }
        let paired: Vec<String> = friends.iter().map(|f| f.device_id.clone()).collect();
        let kind = kind_of(name);
        if !valid_id(id)
            || kind.is_none()
            || should_auto_reject(&paired, device, name, files, bytes)
        {
            if let Err(e) = link
                .call("v1.transfer.reject", json!({"id": id}), CALL_TIMEOUT)
                .await
            {
                if e.rpc_code != Some(-32002) {
                    eprintln!("[p2p] could not reject {id}: {e}");
                }
            }
            return;
        }
        let Some(kind) = kind else { return };
        let from = Sender {
            device_id: device.to_owned(),
            name: peer.map(|f| f.name.clone()).unwrap_or_default(),
        };
        {
            let mut list = self.incoming.lock().await;
            if list.iter().any(|o| o.offer_id == id) {
                return;
            }
            let received_at = rfc3339(epoch_secs(SystemTime::now()));
            list.push(IncomingOffer {
                offer_id: id.to_owned(),
                from,
                kind,
                state: OfferState::Pending,
                received_at,
                summary: None,
                error: None,
            });
        }
        self.emit(P2pEvent::IncomingChanged);
    }

    pub(super) async fn waiting(
        &self,
        id: &str,
        states: &[OfferState],
    ) -> Result<IncomingOffer, EngineError> {
        let list = self.incoming.lock().await;
        list.iter()
            .find(|o| o.offer_id == id && states.contains(&o.state))
            .cloned()
            .ok_or_else(not_waiting)
    }

    /// The user accepted: only the card (at most 64 KiB) moves.
    pub async fn accept(&self, id: &str) -> Result<(), EngineError> {
        if !valid_id(id) {
            return Err(not_waiting());
        }
        self.waiting(id, &[OfferState::Pending]).await?;
        let link = self.link()?;
        let dir = self.inbox_dir(id);
        std::fs::create_dir_all(&dir).map_err(|e| error("p2p.rpc-error", &e.to_string()))?;
        let params = json!({"id": id, "directory": dir.to_string_lossy()});
        link.call("v1.transfer.approve", params, CALL_TIMEOUT)
            .await?;
        self.update(id, |o| o.state = OfferState::Receiving).await;
        Ok(())
    }

    /// Declines a pending offer, or dismisses one that is ready, invalid or failed.
    pub async fn decline(&self, id: &str) -> Result<(), EngineError> {
        if !valid_id(id) {
            return Err(not_waiting());
        }
        let offer = self
            .waiting(
                id,
                &[
                    OfferState::Pending,
                    OfferState::Ready,
                    OfferState::Invalid,
                    OfferState::Failed,
                ],
            )
            .await?;
        if offer.state == OfferState::Pending {
            self.link()?
                .call("v1.transfer.reject", json!({"id": id}), CALL_TIMEOUT)
                .await?;
        }
        self.remove(id).await;
        Ok(())
    }

    /// `transfer.completed` for an accepted card: read it, delete the folder, parse it strictly.
    pub async fn on_card_arrived(&self, id: &str) {
        if !valid_id(id) || self.waiting(id, &[OfferState::Receiving]).await.is_err() {
            return;
        }
        let dir = self.inbox_dir(id);
        let read = tokio::task::spawn_blocking({
            let dir = dir.clone();
            move || read_card_folder(&dir)
        })
        .await;
        let _ = std::fs::remove_dir_all(&dir);
        let parsed = match read {
            Ok(Ok((name, bytes))) => parse_card(&bytes, &name, platform())
                .map_err(|e| bad_offer(&e))
                .and_then(|card| {
                    serde_json::from_slice::<Value>(&bytes)
                        .map(|raw| (card, raw))
                        .map_err(|e| bad_offer(&e.to_string()))
                }),
            Ok(Err(e)) => Err(e),
            Err(e) => Err(bad_offer(&e.to_string())),
        };
        match parsed {
            Ok((card, raw)) => {
                let summary = summarize(&card, &raw);
                let kind = if matches!(card, Card::Game(_)) {
                    OfferKind::Game
                } else {
                    OfferKind::Extension
                };
                if let Ok(mut cards) = self.cards.lock() {
                    cards.insert(id.to_owned(), raw);
                }
                self.update(id, |o| {
                    o.kind = kind;
                    o.state = OfferState::Ready;
                    o.summary = Some(summary);
                })
                .await;
            }
            Err(e) => {
                let error = OfferError {
                    code: e.code.to_owned(),
                    message: e.message,
                };
                self.update(id, |o| {
                    o.state = OfferState::Invalid;
                    o.error = Some(error);
                })
                .await;
            }
        }
    }

    /// `transfer.failed` for an incoming transfer.
    pub async fn on_card_failed(&self, id: &str, reason: &str) {
        let Ok(offer) = self
            .waiting(id, &[OfferState::Pending, OfferState::Receiving])
            .await
        else {
            return;
        };
        let _ = std::fs::remove_dir_all(self.inbox_dir(id));
        if offer.state == OfferState::Pending {
            self.remove(id).await;
            return;
        }
        let error = OfferError {
            code: "p2p.transfer-failed".to_owned(),
            message: reason.to_owned(),
        };
        self.update(id, |o| {
            o.state = OfferState::Failed;
            o.error = Some(error);
        })
        .await;
    }

    pub(super) fn card_of(&self, id: &str) -> Result<(Card, Value), EngineError> {
        let raw = self
            .cards
            .lock()
            .ok()
            .and_then(|c| c.get(id).cloned())
            .ok_or_else(not_waiting)?;
        let file = format!("lapis-offer-{}.json", text(&raw, "share"));
        let bytes = serde_json::to_vec(&raw).map_err(|e| bad_offer(&e.to_string()))?;
        let card = parse_card(&bytes, &file, platform()).map_err(|e| bad_offer(&e))?;
        Ok((card, raw))
    }
}
