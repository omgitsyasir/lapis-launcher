//! Where a game can be installed from, and into which folder.

use std::path::{Path, PathBuf};

use lapis_domain::GameSourceKind;
use lapis_engine::{EngineError, GameEntity, TransferJob};
use lapis_launcher_core::Backend;
use lapis_launcher_core::automation::install_request_for_game;
use uuid::Uuid;

pub const NO_SERVER: &str =
    "No Lapis server has this game. Add a server in Settings, or install the game with Steam.";

/// Lapis servers only. The depot driver takes games without checking who owns them, so the
/// launcher leaves those to the Steam client.
fn from_server(mut game: GameEntity) -> Option<GameEntity> {
    game.sources.retain(|s| s.kind == GameSourceKind::Server);
    (!game.sources.is_empty()).then_some(game)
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
    let name: String = game
        .title
        .chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .collect();
    let name = name.trim().trim_end_matches('.');
    let usual = parents.into_iter().max_by_key(|(_, count)| *count);
    usual
        .map(|(parent, _)| parent.join(name))
        // Never into a folder that already holds something.
        .filter(|folder| !name.is_empty() && !folder.exists())
        .unwrap_or_else(|| lapis_launcher_core::automation::default_install_destination(data, game))
}

pub async fn offer(
    backend: &Backend,
    id: Uuid,
) -> Result<Option<(GameEntity, PathBuf)>, EngineError> {
    let games = backend.list_games().await?;
    let found = games.iter().find(|g| g.id == id).cloned();
    let data = backend.data_dir().unwrap_or_default();
    Ok(found.and_then(from_server).map(|game| {
        let folder = destination(&game, &games, &data);
        (game, folder)
    }))
}

pub async fn install(backend: &Backend, id: Uuid) -> Result<Option<TransferJob>, EngineError> {
    let Some((game, folder)) = offer(backend, id).await? else {
        return Ok(None);
    };
    let mut request = install_request_for_game(&game, &folder)?;
    request.destination = folder;
    Ok(Some(backend.enqueue_transfer(request).await?.job))
}
