//! Delivering an offer: the card files, the daemon's share entries and the push to each
//! friend, and the undoing of all of it when nobody received the offer.

use std::path::{Path, PathBuf};

use lapis_engine::EngineError;
use serde_json::{json, Value};

use super::offer_game::OfferFile;
use super::outgoing::{internal, read_shares, write_shares};
use super::pairing::Friend;
use super::rpc::CALL_TIMEOUT;
use super::shares;
use super::supervisor_types::Link;
use crate::library_edit::error;

/// What this call created and must remove again when nobody received the offer.
pub(super) struct Undo {
    /// The mirrors folder and the mirror built by this call (not a reused one).
    pub mirror: Option<(PathBuf, PathBuf)>,
    /// A `package.zip` built by this call (not one an earlier offer already stands on).
    pub package: Option<PathBuf>,
}

/// Who received the offer and who did not.
pub(super) struct Delivery {
    pub sent: Vec<Friend>,
    pub failed: Vec<(Friend, EngineError)>,
}

impl Delivery {
    /// Ok when everyone received it; otherwise an error naming the friends who did not.
    pub fn finish(self) -> Result<(), EngineError> {
        let Some((_, first)) = self.failed.first() else {
            return Ok(());
        };
        let names: Vec<&str> = self
            .failed
            .iter()
            .map(|(f, _)| {
                if f.name.is_empty() {
                    f.device_id.as_str()
                } else {
                    f.name.as_str()
                }
            })
            .collect();
        Err(error(
            "p2p.partial-send",
            &format!(
                "The offer did not reach {} ({}). The others have it.",
                names.join(", "),
                first.message
            ),
        ))
    }
}

/// Removes the package built for this offer and its folder when that is now empty.
pub(super) fn remove_package(undo: &Undo) {
    let Some(zip) = &undo.package else { return };
    if let Err(e) = std::fs::remove_file(zip) {
        eprintln!("[p2p] could not remove {}: {e}", zip.display());
    }
    if let Some(parent) = zip.parent() {
        let _ = std::fs::remove_dir(parent);
    }
}

fn remove_cards<'a>(cards: impl IntoIterator<Item = &'a PathBuf>) {
    for card in cards {
        if let Err(e) = std::fs::remove_file(card) {
            eprintln!("[p2p] could not remove {}: {e}", card.display());
        }
    }
}

async fn restore(link: &dyn Link, list: &[Value]) {
    if let Err(e) = write_shares(link, list).await {
        eprintln!("[p2p] could not restore the shares: {}", e.message);
    }
}

/// Undoes everything a failed delivery made.
async fn rollback(link: &dyn Link, cards: &[PathBuf], before: &Option<Vec<Value>>, undo: &Undo) {
    remove_cards(cards);
    if let Some(list) = before {
        restore(link, list).await;
    }
    if let Some((root, mirror)) = &undo.mirror {
        super::mirror::remove(root, mirror);
    }
    remove_package(undo);
}

/// Writes each friend's card, then adds them to the share. Fills `cards` as it goes and
/// `before` with the shares as they were.
async fn stage(
    link: &dyn Link,
    outbox: &Path,
    file: &OfferFile,
    path: &str,
    to: &[Friend],
    cards: &mut Vec<PathBuf>,
    before: &mut Option<Vec<Value>>,
) -> Result<(), EngineError> {
    for friend in to {
        let dir = outbox.join(&friend.device_id);
        std::fs::create_dir_all(&dir).map_err(internal)?;
        let card = dir.join(&file.file_name);
        lapis_fs::write_atomic(&card, &file.bytes).map_err(internal)?;
        cards.push(card);
    }
    let mut list = read_shares(link).await?;
    *before = Some(list.clone());
    to.iter()
        .for_each(|f| shares::upsert(&mut list, &file.share, path, &f.device_id));
    write_shares(link, &list).await
}

/// Writes the card for each friend, lets them pull the share, and pushes the card.
///
/// When nobody received the offer everything this call made is undone (cards, share entries,
/// and what `undo` names) and the first error is returned. When only some did, the share and
/// the mirror stay for them, the others' cards and share entries go, and the caller gets
/// `Delivery` and reports the failed friends with `finish`.
pub(super) async fn deliver(
    link: &dyn Link,
    outbox: &Path,
    file: &OfferFile,
    path: &str,
    to: &[Friend],
    undo: &Undo,
) -> Result<Delivery, EngineError> {
    let (mut cards, mut before) = (Vec::new(), None);
    let staged = stage(link, outbox, file, path, to, &mut cards, &mut before).await;
    if let Err(e) = staged {
        rollback(link, &cards, &before, undo).await;
        return Err(e);
    }
    let (mut sent, mut failed) = (Vec::new(), Vec::new());
    for (friend, card) in to.iter().zip(&cards) {
        let params = json!({"peer": friend.device_id, "path": card.to_string_lossy()});
        match link.call("v1.transfer.send", params, CALL_TIMEOUT).await {
            Ok(_) => sent.push(friend.clone()),
            Err(e) => failed.push((friend.clone(), EngineError::from(e))),
        }
    }
    if sent.is_empty() && !failed.is_empty() {
        let (_, first) = failed.remove(0);
        rollback(link, &cards, &before, undo).await;
        return Err(first);
    }
    if !failed.is_empty() {
        let kept: Vec<&PathBuf> = to
            .iter()
            .zip(&cards)
            .filter(|(f, _)| failed.iter().any(|(x, _)| x.device_id == f.device_id))
            .map(|(_, card)| card)
            .collect();
        remove_cards(kept);
        if let Some(mut list) = before {
            sent.iter()
                .for_each(|f| shares::upsert(&mut list, &file.share, path, &f.device_id));
            restore(link, &list).await;
        }
    }
    Ok(Delivery { sent, failed })
}
