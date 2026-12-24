//! Where a game can be installed from, and into which folder.

use std::path::{Path, PathBuf};

use lapis_domain::{GameSource, GameSourceKind, TransferKind};
use lapis_engine::{EngineError, GameEntity, TransferJob, TransferRequestDto};
use lapis_launcher_core::{Backend, automation, engine_error};
use uuid::Uuid;

pub const NO_SERVER: &str =
    "No Lapis server has this game. Add a server in Settings, or install the game with Steam.";

/// What an install would start from. `servers` is empty when no Lapis server has the game.
pub struct Offer {
    pub game: GameEntity,
    pub servers: Vec<GameSource>,
    pub folder: PathBuf,
}

/// Lapis servers only. The depot driver takes games without checking who owns them, so the
/// launcher leaves those to the Steam client.
pub fn is_server(source: &GameSource) -> bool {
    let driver = source.driver_key.split('.').next().unwrap_or_default();
    source.kind == GameSourceKind::Server && !driver.eq_ignore_ascii_case("depot")
}

/// The title without what Windows does not allow in a folder's name.
pub fn folder_name(title: &str) -> String {
    let name: String = title
        .chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .collect();
    name.trim().trim_end_matches(['.', ' ']).to_string()
}

/// A new folder beside the other games, or the engine's own place for them.
fn destination(game: &GameEntity, games: &[GameEntity], data: &Path) -> PathBuf {
    if let Some(folder) = &game.install_dir {
        return folder.clone();
    }
    let mut parents = std::collections::BTreeMap::<&Path, usize>::new();
    for folder in games.iter().filter_map(|g| g.install_dir.as_deref()) {
        if let Some(parent) = folder.parent() {
            *parents.entry(parent).or_default() += 1;
        }
    }
    let name = folder_name(&game.title);
    let usual = parents.into_iter().max_by_key(|(_, count)| *count);
    usual
        .map(|(parent, _)| parent.join(&name))
        // Never into a folder that already holds something.
        .filter(|folder| !name.is_empty() && !folder.exists())
        .unwrap_or_else(|| automation::default_install_destination(data, game))
}

pub async fn offer(backend: Backend, id: Uuid) -> Result<Offer, EngineError> {
    let games = backend.list_games().await?;
    let data = backend.data_dir().unwrap_or_default();
    let found = games.iter().find(|g| g.id == id).cloned();
    let game = found.ok_or_else(|| engine_error("game.notFound", "This game left the library."))?;
    // The folders of every game are looked at, and one may be on a sleeping drive.
    let look = move || Offer {
        folder: destination(&game, &games, &data),
        servers: game
            .sources
            .iter()
            .filter(|s| is_server(s))
            .cloned()
            .collect(),
        game,
    };
    tokio::task::spawn_blocking(look)
        .await
        .map_err(|e| engine_error("internal", e.to_string()))
}

/// What to ask the engine for. `build` and `branch` are notes for the server.
pub fn request(
    game: &GameEntity,
    source: &GameSource,
    folder: PathBuf,
    build: Option<String>,
    branch: Option<String>,
) -> TransferRequestDto {
    let installed = game.version.as_ref().and_then(|v| v.build_id.clone());
    let note = serde_json::json!({
        "wizard": if game.install_dir.is_some() { "update" } else { "install" },
        "installedBuild": installed,
        "targetBuild": build,
        "branch": branch,
        "source": {
            "kind": "Server",
            "driverKey": source.driver_key,
            "scope": source.scope,
            "externalKey": source.external_key,
        },
    });
    TransferRequestDto {
        canonical_id: game.canonical_id.clone(),
        title: game.title.clone(),
        driver_key: source.driver_key.clone(),
        source: source.clone(),
        kind: TransferKind::ServerDownload,
        destination: folder,
        expected_tree_hash: None,
        driver_state: Some(note.to_string()),
        metadata: game.metadata.clone(),
    }
}

/// Installs without questions, for the command line and the local API: from the first server
/// that has the game, into its usual folder. `None` when no server has it.
pub async fn install(backend: &Backend, id: Uuid) -> Result<Option<TransferJob>, EngineError> {
    let offer = offer(backend.clone(), id).await?;
    let Some(server) = offer.servers.first() else {
        return Ok(None);
    };
    let request = request(&offer.game, server, offer.folder, None, None);
    Ok(Some(backend.enqueue_transfer(request).await?.job))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_servers_can_install() {
        let source = |kind, driver: &str| GameSource::new(kind, driver, "1");
        assert!(is_server(&source(
            GameSourceKind::Server,
            "lapis-remote-server"
        )));
        for (kind, driver) in [
            (GameSourceKind::Depot, "depot"),
            (GameSourceKind::Server, "depot"),
            (GameSourceKind::Server, "Depot.steam"),
            (GameSourceKind::Peer, "lapis-remote-server"),
            (GameSourceKind::Local, "local"),
        ] {
            assert!(!is_server(&source(kind, driver)), "{kind:?} {driver}");
        }
    }

    #[test]
    fn folder_names_are_ones_windows_takes() {
        assert_eq!(
            folder_name("Half-Life 2: Episode One"),
            "Half-Life 2 Episode One"
        );
        assert_eq!(folder_name(" What?.. "), "What");
        assert_eq!(folder_name("???"), "");
    }
}
