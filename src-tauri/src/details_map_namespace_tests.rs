//! Review and DLC follow the game's own namespace, not a fixed store.

use std::path::Path;

use lapis_engine::{CanonicalId, DlcEntry, GameEntity, Rating};

use super::to_details;

fn rating(source: &str, score: u32) -> Rating {
    Rating {
        source: source.into(),
        score: Some(score),
        ..Default::default()
    }
}

fn dlc(id: &str) -> DlcEntry {
    DlcEntry {
        canonical_id: CanonicalId::parse(id).ok(),
        name: id.into(),
        ..Default::default()
    }
}

fn game(id: &str) -> GameEntity {
    let canonical = CanonicalId::parse(id).unwrap_or_else(|_| CanonicalId::steam(1));
    let mut game = GameEntity::new(canonical, "Title");
    game.metadata.ratings = vec![rating("steam", 9), rating("gog", 7)];
    game.dlc = vec![dlc("steam:111"), dlc("gog:222")];
    game
}

#[test]
fn a_steam_game_maps_its_review_and_steam_dlc() {
    let details = to_details(&game("steam:10"), &[], Path::new("root"));
    assert_eq!(details.review.map(|r| r.score), Some(9.0));
    let ids: Vec<u64> = details.dlc.iter().map(|d| d.app_id).collect();
    assert_eq!(ids, [111, 0]);
}

#[test]
fn a_gog_game_uses_its_own_rating_and_ignores_steam_dlc() {
    let details = to_details(&game("gog:20"), &[], Path::new("root"));
    assert_eq!(details.review.map(|r| r.score), Some(7.0));
    let ids: Vec<u64> = details.dlc.iter().map(|d| d.app_id).collect();
    assert_eq!(ids, [0, 222]);
}
