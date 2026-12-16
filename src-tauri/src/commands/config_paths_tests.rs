//! Wire shapes of the config path commands and the engine behind them in a temp folder.

use std::error::Error;
use std::path::PathBuf;

use lapis_domain::ConfigPathRule;
use lapis_engine::{ConfigPathTest, EngineConfig, EngineError, LapisEngine};
use uuid::Uuid;

use crate::library_edit::{add_local, AddGameInput};

type Test = Result<(), Box<dyn Error>>;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-cp-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn rule(path: &str, snapshot: bool) -> ConfigPathRule {
    ConfigPathRule {
        path: path.to_owned(),
        snapshot,
    }
}

fn code<T>(result: Result<T, EngineError>) -> Result<&'static str, Box<dyn Error>> {
    match result {
        Err(error) => Ok(error.code),
        Ok(_) => Err("expected an error".into()),
    }
}

/// An engine with one game whose install folder is `dir`.
async fn with_game(scratch: &Scratch) -> Result<(LapisEngine, Uuid, PathBuf), Box<dyn Error>> {
    let (engine, _) = LapisEngine::open(EngineConfig::new(scratch.0.join("data"))).await?;
    let dir = scratch.0.join("games").join("demo");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("game.exe"), b"MZ")?;
    let input = AddGameInput {
        title: "Demo".to_owned(),
        install_dir: dir.to_string_lossy().into_owned(),
        canonical_id: None,
    };
    let game = add_local(&engine, input).await?;
    Ok((engine, game.id, dir))
}

#[test]
fn a_rule_is_path_and_snapshot_and_snapshot_defaults_off() -> Test {
    let value = serde_json::to_value(rule("{InstallDir}/a.ini", true))?;
    assert_eq!(
        value,
        serde_json::json!({ "path": "{InstallDir}/a.ini", "snapshot": true })
    );
    let parsed: ConfigPathRule = serde_json::from_str(r#"{"path": "{InstallDir}/a.ini"}"#)?;
    assert_eq!(parsed.path, "{InstallDir}/a.ini");
    assert!(!parsed.snapshot);
    Ok(())
}

#[test]
fn a_dry_run_serialises_camel_case() -> Test {
    let test = ConfigPathTest {
        matched_files: vec![PathBuf::from("a.ini")],
        total_bytes: 7,
    };
    let value = serde_json::to_value(&test)?;
    assert_eq!(value["matchedFiles"][0], "a.ini");
    assert_eq!(value["totalBytes"], 7);
    Ok(())
}

#[test]
fn engine_features_report_both_sets_of_rules() -> Test {
    let features = tauri::async_runtime::block_on(super::super::engine_features());
    let value = serde_json::to_value(features)?;
    assert_eq!(value["achievementSources"], true);
    assert_eq!(value["configPaths"], true);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn rules_round_trip_and_bad_ones_are_refused() -> Test {
    let scratch = Scratch::new()?;
    let (engine, id, _dir) = with_game(&scratch).await?;
    let outcome = async {
        let rules = vec![rule("{InstallDir}/cfg/a.ini", true)];
        engine.set_config_paths(id, rules.clone()).await?;
        let stored = engine.game(id).await?.ok_or("game missing")?;
        assert_eq!(stored.config_paths, rules);

        let wide = engine
            .set_config_paths(id, vec![rule("{InstallDir}/*", false)])
            .await;
        assert_eq!(code(wide)?, "rules.tooWide");

        let folder = "{InstallDir}/p/*/a.ini";
        let snapshotted = engine.set_config_paths(id, vec![rule(folder, true)]).await;
        assert_eq!(code(snapshotted)?, "rules.invalidPattern");
        engine
            .set_config_paths(id, vec![rule(folder, false)])
            .await?;
        Ok::<(), Box<dyn Error>>(())
    }
    .await;
    engine.shutdown().await;
    outcome
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dry_run_lists_what_a_rule_matches() -> Test {
    let scratch = Scratch::new()?;
    let (engine, id, dir) = with_game(&scratch).await?;
    let outcome = async {
        let empty = engine
            .test_config_path(id, rule("{InstallDir}/cfg/a.ini", false))
            .await?;
        assert!(empty.matched_files.is_empty());
        assert_eq!(empty.total_bytes, 0);

        std::fs::create_dir_all(dir.join("cfg"))?;
        std::fs::write(dir.join("cfg").join("a.ini"), b"12345")?;
        let found = engine
            .test_config_path(id, rule("{InstallDir}/cfg/a.ini", false))
            .await?;
        assert_eq!(found.matched_files.len(), 1);
        assert_eq!(found.total_bytes, 5);
        Ok::<(), Box<dyn Error>>(())
    }
    .await;
    engine.shutdown().await;
    outcome
}
