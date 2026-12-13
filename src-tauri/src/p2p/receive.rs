//! Turning a received card into an install: a game as an engine transfer driven by the
//! `acquisition:p2p` sidecar, an extension as a pulled and verified package file.

use std::path::{Path, PathBuf};
use std::time::Duration;

use lapis_engine::{
    CanonicalId, EngineError, GameMetadata, GameSource, GameSourceKind, TransferKind,
    TransferRequestDto, TreeHash,
};
use lapis_p2p::card::{ExtensionCard, GameCard};
use lapis_p2p::state::{self, Content, DriverState, Phase};
use serde_json::{json, Value};

use super::checks::platform;
use super::inbox::{bad_offer, single_zip, valid_id};
use super::rpc::CALL_TIMEOUT;
use super::supervisor_types::Link;
use crate::library_edit::error;

/// The engine request that installs a game offered by a friend. The sidecar trusts only the
/// `driver_state`, so it is built from the parsed card and proved with its own parser.
pub fn game_request(
    card: &GameCard,
    peer_id: &str,
    peer_name: &str,
    destination: &Path,
) -> Result<TransferRequestDto, EngineError> {
    if !valid_id(peer_id) {
        return Err(bad_offer("the sender's id is not valid"));
    }
    let canonical_id =
        CanonicalId::parse(&card.canonical_id).map_err(|e| bad_offer(&e.to_string()))?;
    let tree = TreeHash::try_from(card.tree_hash.clone()).map_err(|e| bad_offer(&e))?;
    let actions = card
        .actions
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| bad_offer(&e.to_string()))?;
    let driver_state = DriverState {
        v: 1,
        peer: peer_id.to_owned(),
        share: card.share.clone(),
        tree_hash: card.tree_hash.clone(),
        content: Content {
            actions,
            version: card.version.clone().unwrap_or_else(|| json!({})),
        },
        transfer_id: None,
        phase: Phase::Pull,
    }
    .to_json();
    state::parse(Some(&driver_state)).map_err(|e| bad_offer(&format!("{e:?}")))?;
    let mut source = GameSource::new(GameSourceKind::Peer, "p2p", card.share.clone());
    source.scope = peer_id.to_owned();
    source.label = Some(peer_name.to_owned());
    source.manifest_hash = Some(card.tree_hash.clone());
    Ok(TransferRequestDto {
        canonical_id,
        title: card.title.clone(),
        source,
        driver_key: "p2p".to_owned(),
        kind: TransferKind::Swarm,
        destination: destination.to_path_buf(),
        expected_tree_hash: Some(tree),
        driver_state: Some(driver_state),
        metadata: GameMetadata::default(),
    })
}

/// Size and BLAKE3 of the pulled package must be the card's.
pub fn verify_zip(zip: &Path, card: &ExtensionCard) -> Result<(), EngineError> {
    let (size, blake3) = lapis_fs::hash_file(zip).map_err(|e| bad_offer(&e.to_string()))?;
    if size != card.size_bytes || blake3 != card.blake3 {
        return Err(bad_offer("the package is not the one that was offered"));
    }
    Ok(())
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn number(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

/// An extension is small; a pull that runs longer than this is given up.
const PULL_LIMIT: Duration = Duration::from_secs(15 * 60);

/// Pulls an offered package into `dir` and returns the verified zip. `progress` is called with
/// bytes done and total as the daemon reports them. The caller deletes `dir` afterwards.
pub async fn pull_extension(
    link: &dyn Link,
    peer: &str,
    card: &ExtensionCard,
    dir: &Path,
    progress: impl Fn(u64, u64),
) -> Result<PathBuf, EngineError> {
    std::fs::create_dir_all(dir).map_err(|e| error("p2p.rpc-error", &e.to_string()))?;
    let started = link
        .call(
            "v1.transfer.pull",
            json!({"peer": peer, "share": card.share, "directory": dir.to_string_lossy()}),
            CALL_TIMEOUT,
        )
        .await?;
    let id = text(&started, "id").to_owned();
    let deadline = tokio::time::Instant::now() + PULL_LIMIT;
    loop {
        if tokio::time::Instant::now() >= deadline {
            return Err(error("p2p.transfer-failed", "the transfer took too long"));
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
        let all = link
            .call("v1.transfer.list", json!({}), CALL_TIMEOUT)
            .await?;
        let Some(ours) = all
            .as_array()
            .and_then(|a| a.iter().find(|t| text(t, "id") == id))
        else {
            return Err(error("p2p.rpc-error", "the transfer disappeared"));
        };
        progress(number(ours, "bytesDone"), number(ours, "bytesTotal"));
        match text(ours, "state") {
            "completed" => break,
            "failed" | "cancelled" | "rejected" => {
                let reason = text(ours, "error");
                let message = if reason.is_empty() {
                    "the transfer did not finish"
                } else {
                    reason
                };
                return Err(error("p2p.transfer-failed", message));
            }
            _ => {}
        }
    }
    let zip = single_zip(dir, platform())?;
    verify_zip(&zip, card)?;
    Ok(zip)
}
