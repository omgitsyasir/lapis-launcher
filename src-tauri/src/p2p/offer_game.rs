//! Offering an installed game: what must be true, and the card that describes it.

use std::path::PathBuf;

use lapis_engine::{EngineError, GameEntity, GameState};
use lapis_p2p::actions::validate_actions;
use lapis_p2p::card::parse_card;
use lapis_p2p::share::game_share;
use serde_json::{json, Map, Value};

use super::checks::platform;
use super::daemon_file::rfc3339;
use super::shares::has_vanilla;
use crate::library_edit::error;

/// A game that passed every check, with the numbers its card needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub install_dir: PathBuf,
    pub tree_hash: String,
    pub size_bytes: u64,
    pub file_count: u64,
}

/// An offer card ready to be written and sent.
#[derive(Debug, Clone, PartialEq)]
pub struct OfferFile {
    pub share: String,
    pub file_name: String,
    pub bytes: Vec<u8>,
}

fn not_shareable(message: &str) -> EngineError {
    error("p2p.not-shareable", message)
}

/// DESIGN 5(d): installed, shareable, not running, no overlay, and the files still hash to the
/// recorded tree. Hashes the install folder, so it blocks.
pub fn prepare(game: &GameEntity) -> Result<Prepared, EngineError> {
    if matches!(game.state, GameState::Running | GameState::Suspended) {
        return Err(error(
            "p2p.game-running",
            "Close the game before sending it.",
        ));
    }
    if !game.overlay.layers.is_empty() {
        return Err(error(
            "p2p.overlay-present",
            "An emulator or patch is applied to this game.",
        ));
    }
    let (Some(dir), Some(tree)) = (&game.install_dir, &game.tree_hash) else {
        return Err(not_shareable(
            "This game is not installed here with a recorded hash.",
        ));
    };
    if game.state != GameState::Installed || !game.capabilities.can_share_p2p {
        return Err(not_shareable("This game cannot be shared right now."));
    }
    if has_vanilla(dir) {
        return Err(error(
            "p2p.overlay-present",
            "An emulator or patch is applied to this game.",
        ));
    }
    let manifest = lapis_fs::hash_tree(dir).map_err(|e| {
        error(
            "p2p.files-changed",
            &format!("Could not check the files: {e}"),
        )
    })?;
    if manifest.root.to_string() != *tree {
        return Err(error("p2p.files-changed", super::shares::CHANGED_MESSAGE));
    }
    let size_bytes: u64 = manifest.files.iter().map(|f| f.size).sum();
    let file_count = manifest.files.len() as u64;
    if file_count == 0 || size_bytes == 0 {
        return Err(not_shareable(
            "There is nothing to send in this game's folder.",
        ));
    }
    Ok(Prepared {
        install_dir: dir.clone(),
        tree_hash: tree.clone(),
        size_bytes,
        file_count,
    })
}

/// The action fields a card may carry, with paths made safe or the game refused.
fn action_json(action: &Value) -> Result<Value, EngineError> {
    let Some(object) = action.as_object() else {
        return Err(not_shareable("A launch action is not valid."));
    };
    let mut out = Map::new();
    for key in [
        "name",
        "executable",
        "arguments",
        "workingDir",
        "isPrimary",
        "os",
        "id",
        "kind",
        "arch",
    ] {
        match object.get(key) {
            None | Some(Value::Null) => {}
            Some(Value::String(s)) if s.is_empty() && key != "name" => {}
            Some(Value::Array(a)) if a.is_empty() => {}
            Some(value) => {
                out.insert(key.to_owned(), value.clone());
            }
        }
    }
    for key in ["executable", "workingDir"] {
        let Some(path) = out.get(key).and_then(Value::as_str) else {
            continue;
        };
        let safe = lapis_fs::safe_relative_path(path).map_err(|_| {
            not_shareable(
                "A launch action points outside the game's folder, so it cannot be shared.",
            )
        })?;
        out.insert(key.to_owned(), json!(safe));
    }
    Ok(Value::Object(out))
}

fn version_json(game: &GameEntity) -> Value {
    let version =
        serde_json::to_value(game.version.clone().unwrap_or_default()).unwrap_or_default();
    let pick = |key: &str| version.get(key).cloned().unwrap_or(Value::Null);
    json!({"buildId": pick("buildId"), "branch": pick("branch"), "label": pick("label"), "updatedAt": pick("updatedAt")})
}

/// DESIGN 5(c), game card. Checked with the same parser the receiver uses.
pub fn game_card(
    game: &GameEntity,
    prepared: &Prepared,
    offered_at: u64,
) -> Result<OfferFile, EngineError> {
    let share = game_share(&prepared.tree_hash)
        .ok_or_else(|| not_shareable("The game's recorded hash is not valid."))?;
    let title: String = game
        .title
        .chars()
        .filter(|c| !c.is_control())
        .take(256)
        .collect();
    let actions = game
        .actions
        .iter()
        .map(|a| action_json(&serde_json::to_value(a).unwrap_or_default()))
        .collect::<Result<Vec<_>, _>>()?;
    validate_actions(&actions)
        .map_err(|e| not_shareable(&format!("A launch action cannot be shared: {e}")))?;
    let card = json!({
        "lapisOffer": 1, "kind": "game", "share": share, "treeHash": prepared.tree_hash,
        "canonicalId": game.canonical_id.to_string(), "title": title,
        "sizeBytes": prepared.size_bytes, "fileCount": prepared.file_count,
        "actions": actions, "version": version_json(game), "offeredAt": rfc3339(offered_at),
    });
    finish(&share, &card)
}

/// Serializes `card` and proves the receiving side's parser accepts it.
pub fn finish(share: &str, card: &Value) -> Result<OfferFile, EngineError> {
    let bytes = serde_json::to_vec(card).map_err(|e| not_shareable(&e.to_string()))?;
    let file_name = format!("lapis-offer-{share}.json");
    parse_card(&bytes, &file_name, platform())
        .map_err(|e| not_shareable(&format!("The offer card is not valid: {e}")))?;
    Ok(OfferFile {
        share: share.to_owned(),
        file_name,
        bytes,
    })
}
