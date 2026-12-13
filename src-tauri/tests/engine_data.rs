//! The engine's artwork, DLC and achievement calls against a real engine in a temp folder,
//! and what a data folder from a newer build does to `open`.

use std::error::Error;
use std::path::PathBuf;

use lapis_engine::{
    AchievementInput, ArtworkInput, ArtworkKind, ArtworkRequest, DlcInput, EngineConfig,
    LapisEngine, LocalGameDto,
};
use uuid::Uuid;

type Test = Result<(), Box<dyn Error>>;

/// A one-pixel PNG.
const PNG: [u8; 67] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xff, 0xff, 0x3f,
    0x00, 0x05, 0xfe, 0x02, 0xfe, 0xa7, 0x35, 0x81, 0x84, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42,
];

/// A fresh folder under the temp directory, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-engine-data-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn data(&self) -> PathBuf {
        self.0.join("data")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn input(kind: ArtworkKind, source: PathBuf) -> ArtworkInput {
    ArtworkInput {
        kind,
        source: Some(source),
        thumb_source: None,
        remote_url: None,
        thumb_url: None,
        stream_url: None,
        stream_kind: None,
        title: None,
        sort_order: 0,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn artwork_dlc_and_achievements_round_trip() -> Test {
    let scratch = Scratch::new()?;
    let install = scratch.0.join("game");
    std::fs::create_dir_all(&install)?;
    let png = scratch.0.join("art.png");
    std::fs::write(&png, PNG)?;

    let (engine, _) = LapisEngine::open(EngineConfig::new(scratch.data())).await?;
    let outcome = exercise(&engine, install, png).await;
    engine.shutdown().await;
    outcome
}

async fn exercise(engine: &LapisEngine, install: PathBuf, png: PathBuf) -> Test {
    let game = engine
        .add_local_game(LocalGameDto {
            title: "Round Trip".to_owned(),
            install_dir: install,
            canonical_id: None,
            actions: Vec::new(),
            roms: Vec::new(),
            save_paths: Vec::new(),
            metadata: Default::default(),
        })
        .await?;

    let game = engine
        .set_artwork(
            game.id,
            ArtworkRequest {
                images: vec![input(ArtworkKind::Poster, png.clone())],
                logo_position: None,
            },
        )
        .await?;
    let local = game.artwork.images[0]
        .local_path
        .clone()
        .ok_or("the poster has no local path")?;
    assert!(!PathBuf::from(&local).is_absolute(), "{local} is relative");
    assert!(
        engine.media_root().join(&local).is_file(),
        "{local} exists under the media root"
    );

    let game = engine
        .set_dlc(
            game.id,
            vec![DlcInput {
                name: "Soundtrack".to_owned(),
                header: Some(input(ArtworkKind::Header, png.clone())),
                ..Default::default()
            }],
        )
        .await?;
    assert_eq!(game.dlc.len(), 1);
    let header = game.dlc[0]
        .header
        .as_ref()
        .and_then(|h| h.local_path.clone());
    let header = header.ok_or("the DLC has no header file")?;
    assert!(engine.media_root().join(header).is_file());

    engine
        .set_achievements(
            game.id,
            vec![
                AchievementInput {
                    api_name: "ACH_RARE".to_owned(),
                    name: "Rare".to_owned(),
                    global_percent: Some(2.0),
                    icon: Some(input(ArtworkKind::Icon, png.clone())),
                    ..Default::default()
                },
                AchievementInput {
                    api_name: "ACH_COMMON".to_owned(),
                    name: "Common".to_owned(),
                    global_percent: Some(80.0),
                    ..Default::default()
                },
            ],
        )
        .await?;
    let found = engine.achievements(game.id).await?;
    let names: Vec<_> = found
        .iter()
        .map(|a| a.definition.api_name.as_str())
        .collect();
    assert_eq!(names, ["ACH_RARE", "ACH_COMMON"]);
    assert_eq!(
        found.iter().map(|a| a.rarity).collect::<Vec<_>>(),
        [
            Some(lapis_engine::AchievementRarity::UltraRare),
            Some(lapis_engine::AchievementRarity::Common)
        ]
    );
    let icon = found[0]
        .definition
        .icon
        .as_ref()
        .and_then(|i| i.local_path.clone());
    assert!(engine
        .media_root()
        .join(icon.ok_or("no icon file")?)
        .is_file());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_newer_schema_is_refused_with_its_code() -> Test {
    let scratch = Scratch::new()?;
    let (engine, _) = LapisEngine::open(EngineConfig::new(scratch.data())).await?;
    engine.shutdown().await;
    drop(engine);

    let database = rusqlite::Connection::open(scratch.data().join("records.db"))?;
    database.pragma_update(None, "user_version", 999)?;
    drop(database);

    match LapisEngine::open(EngineConfig::new(scratch.data())).await {
        Ok(_) => Err("a schema from the future was opened".into()),
        Err(error) => {
            assert_eq!(error.code, "store.unsupportedSchema");
            Ok(())
        }
    }
}
