//! Pure helpers shared by the CLI companion and the opt-in local HTTP API.

use std::path::{Path, PathBuf};

use lapis_domain::{GameEntity, GameSourceKind, TransferKind};
use lapis_engine::{EngineError, TransferRequestDto};
use serde_json::{Value, json};

use crate::error::engine_error;

/// Resolves a game by UUID, canonical id, or exact (case-insensitive) title.
pub fn resolve_game(games: &[GameEntity], selector: &str) -> Result<GameEntity, EngineError> {
    let needle = selector.trim();
    if needle.is_empty() {
        return Err(engine_error(
            "cli.usage",
            "A game id or canonical id is required.",
        ));
    }
    if let Ok(id) = uuid::Uuid::parse_str(needle)
        && let Some(game) = games.iter().find(|g| g.id == id)
    {
        return Ok(game.clone());
    }
    if let Some(game) = games
        .iter()
        .find(|g| g.canonical_id.to_string().eq_ignore_ascii_case(needle))
    {
        return Ok(game.clone());
    }
    if let Some(game) = games
        .iter()
        .find(|g| g.title.trim().eq_ignore_ascii_case(needle))
    {
        return Ok(game.clone());
    }
    let known: Vec<String> = games
        .iter()
        .map(|g| format!("{} ({})", g.canonical_id, g.id))
        .collect();
    Err(engine_error(
        "cli.gameNotFound",
        format!(
            "No game matches `{needle}`. Known games: {}",
            known.join(", ")
        ),
    ))
}

/// Builds a transfer request installing `game` from its first deliverable source.
pub fn install_request_for_game(
    game: &GameEntity,
    data_dir: &Path,
) -> Result<TransferRequestDto, EngineError> {
    let source = game
        .sources
        .iter()
        .find(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server))
        .cloned()
        .ok_or_else(|| {
            engine_error(
                "cli.noSource",
                format!(
                    "`{}` has no deliverable Depot/Server source. Add one from the launcher first.",
                    game.title
                ),
            )
        })?;
    let kind = match source.kind {
        GameSourceKind::Depot => TransferKind::Depot,
        _ => TransferKind::ServerDownload,
    };
    let destination = game.install_dir.clone().unwrap_or_else(|| {
        data_dir
            .join("games")
            .join(game.canonical_id.to_string().replace(':', "-"))
    });
    let driver_state = json!({
        "automation": "cli",
        "source": {
            "kind": format!("{:?}", source.kind),
            "driverKey": source.driver_key,
            "scope": source.scope,
            "externalKey": source.external_key,
        }
    })
    .to_string();
    Ok(TransferRequestDto {
        canonical_id: game.canonical_id.clone(),
        title: game.title.clone(),
        driver_key: source.driver_key.clone(),
        source,
        kind,
        destination,
        expected_tree_hash: None,
        driver_state: Some(driver_state),
        metadata: game.metadata.clone(),
    })
}

/// Default install destination for a game under `data_dir`.
pub fn default_install_destination(data_dir: &Path, game: &GameEntity) -> PathBuf {
    game.install_dir.clone().unwrap_or_else(|| {
        data_dir
            .join("games")
            .join(game.canonical_id.to_string().replace(':', "-"))
    })
}

/// Serializes the library as a pretty JSON array (no secrets, no local paths beyond installDir).
pub fn library_export_json(games: &[GameEntity]) -> String {
    let items: Vec<Value> = games
        .iter()
        .map(|g| {
            json!({
                "id": g.id.to_string(),
                "canonicalId": g.canonical_id.to_string(),
                "title": g.title,
                "state": format!("{:?}", g.state),
                "installed": g.state.has_files(),
                "running": g.state.is_running(),
                "favorite": g.user.favorite,
                "installDir": g.install_dir.as_ref().map(|p| p.to_string_lossy().into_owned()),
                "installSizeBytes": g.install_size_bytes,
                "playtimeSeconds": g.playtime.total_seconds(),
                "sources": g.sources.iter().map(|s| format!("{:?}", s.kind)).collect::<Vec<_>>(),
            })
        })
        .collect();
    serde_json::to_string_pretty(&items).unwrap_or_else(|_| "[]".to_owned())
}

#[cfg(test)]
#[path = "automation_tests.rs"]
mod tests;
