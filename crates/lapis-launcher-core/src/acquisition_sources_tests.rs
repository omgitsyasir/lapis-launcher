use lapis_domain::{CanonicalId, GameEntity, GameSource, GameSourceKind};

use super::*;

fn labels() -> Vec<(String, String)> {
    vec![
        ("lapis-acquire-depot".to_owned(), "Lapis Depot".to_owned()),
        ("other".to_owned(), "Other".to_owned()),
    ]
}

#[test]
fn extracts_unique_acquisition_drivers_with_labels() {
    let drivers = acquisition_drivers(
        &[
            ("lapis-acquire-depot", "acquisition:depot"),
            ("lapis-acquire-depot", "acquisition:depot"),
            ("other", "overlay:steam"),
            ("missing", "acquisition: "),
        ],
        &labels(),
    );
    assert_eq!(drivers.len(), 1);
    assert_eq!(drivers[0].driver_key, "depot");
    assert_eq!(drivers[0].label.as_deref(), Some("Lapis Depot"));
}

#[test]
fn adds_depot_source_for_steam_games_and_is_idempotent() {
    let drivers = acquisition_drivers(&[("lapis-acquire-depot", "acquisition:depot")], &labels());
    let mut game = GameEntity::new(CanonicalId::steam(1_030_300), "Hollow Knight: Silksong");
    ensure_acquisition_sources(&mut game, &drivers);
    assert_eq!(game.sources.len(), 1);
    let source = &game.sources[0];
    assert_eq!(source.kind, GameSourceKind::Depot);
    assert_eq!(source.driver_key, "depot");
    assert_eq!(source.external_key, "1030300");
    assert_eq!(source.label.as_deref(), Some("Lapis Depot"));

    ensure_acquisition_sources(&mut game, &drivers);
    assert_eq!(game.sources.len(), 1, "must not duplicate the source");
}

#[test]
fn keeps_existing_sources_and_skips_non_steam_games_for_depot() {
    let drivers = acquisition_drivers(&[("lapis-acquire-depot", "acquisition:depot")], &labels());
    let mut local = GameEntity::new(
        CanonicalId::parse("local:my-game").unwrap_or_else(|_| CanonicalId::steam(1)),
        "Local",
    );
    ensure_acquisition_sources(&mut local, &drivers);
    assert!(local.sources.is_empty());

    let mut steam = GameEntity::new(CanonicalId::steam(70), "Half-Life");
    steam
        .sources
        .push(GameSource::new(GameSourceKind::Depot, "depot", "70"));
    ensure_acquisition_sources(&mut steam, &drivers);
    assert_eq!(steam.sources.len(), 1);
}

#[test]
fn generic_acquisition_driver_adds_source_to_store_games() {
    let drivers = acquisition_drivers(&[("other", "acquisition:gog-tool")], &labels());
    let game = GameEntity::new(
        CanonicalId::parse("gog:123").unwrap_or_else(|_| CanonicalId::steam(1)),
        "GOG Game",
    );
    let game = with_acquisition_sources(game, &drivers);
    assert_eq!(game.sources.len(), 1);
    assert_eq!(game.sources[0].driver_key, "gog-tool");
    assert_eq!(game.sources[0].external_key, "123");
    assert_eq!(game.sources[0].label.as_deref(), Some("Other"));
}
