use std::path::Path;

use super::*;
use crate::mock::MockBackend;

#[tokio::test]
async fn resolves_games_by_uuid_canonical_and_title() {
    let mock = MockBackend::new();
    let games = mock.list_games().await.unwrap_or_default();
    let first = match games.first() {
        Some(g) => g.clone(),
        None => {
            assert!(false, "expected seeded games");
            return;
        }
    };
    assert_eq!(
        resolve_game(&games, &first.id.to_string())
            .ok()
            .map(|g| g.id),
        Some(first.id)
    );
    assert_eq!(
        resolve_game(&games, &first.canonical_id.to_string())
            .ok()
            .map(|g| g.id),
        Some(first.id)
    );
    assert_eq!(
        resolve_game(&games, &first.title.to_ascii_lowercase())
            .ok()
            .map(|g| g.id),
        Some(first.id)
    );
    assert_eq!(
        resolve_game(&games, "definitely-not-a-game")
            .err()
            .map(|e| e.code),
        Some("cli.gameNotFound")
    );
    assert_eq!(
        resolve_game(&games, "  ").err().map(|e| e.code),
        Some("cli.usage")
    );
}

#[tokio::test]
async fn builds_install_request_from_deliverable_source() {
    let mock = MockBackend::new();
    let games = mock.list_games().await.unwrap_or_default();
    let deliverable = games.iter().find(|g| {
        g.sources
            .iter()
            .any(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server))
    });
    let Some(game) = deliverable else {
        assert!(false, "expected a game with a deliverable source");
        return;
    };
    let request = install_request_for_game(game, Path::new("/tmp/lapis"));
    match request {
        Ok(req) => {
            assert_eq!(req.canonical_id, game.canonical_id);
            assert!(
                req.destination.starts_with(Path::new("/tmp/lapis")) || game.install_dir.is_some()
            );
            assert!(req.driver_state.is_some());
        }
        Err(err) => assert!(false, "unexpected error: {}", err.message),
    }
    let export = library_export_json(&games);
    assert!(export.contains("\"canonicalId\""));
}
