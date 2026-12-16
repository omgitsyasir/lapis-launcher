use std::error::Error;

use lapis_domain::ConfigPathRule;
use lapis_engine::{
    AchievementSource, EngineConfig, LapisEngine, Os, RuleSuggestion, RuleSuggestions, SavePathRule,
};
use serde_json::json;
use uuid::Uuid;

type Test = Result<(), Box<dyn Error>>;

#[test]
fn rule_suggestions_are_camel_case_lists_of_rule_and_reason() -> Test {
    let suggestions = RuleSuggestions {
        save_paths: vec![RuleSuggestion::new(
            SavePathRule::file("%APPDATA%/Game", vec![Os::Windows]),
            "Ludusavi manifest",
        )],
        achievement_sources: vec![RuleSuggestion::new(
            serde_json::from_value::<AchievementSource>(
                json!({"path": "{InstallDir}/a.ini", "format": "codex"}),
            )?,
            "found a.ini",
        )],
        config_paths: vec![RuleSuggestion::new(
            serde_json::from_value::<ConfigPathRule>(json!({"path": "{InstallDir}/c.ini"}))?,
            "config file",
        )],
        warnings: vec!["wiki.unavailable".to_owned()],
    };
    let value = serde_json::to_value(&suggestions)?;
    for key in ["savePaths", "achievementSources", "configPaths"] {
        assert_eq!(value[key].as_array().map(Vec::len), Some(1), "{key}");
        assert!(value[key][0].get("rule").is_some());
        assert!(value[key][0]["reason"].is_string());
    }
    assert_eq!(value["warnings"], json!(["wiki.unavailable"]));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn suggestions_for_an_unknown_game_are_not_found_without_the_network() -> Test {
    let dir = std::env::temp_dir().join(format!("lapis-sug-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir)?;
    let (engine, _) = LapisEngine::open(EngineConfig::new(dir.join("data"))).await?;
    let result = engine.suggestions(Uuid::new_v4()).await;
    engine.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
    match result {
        Err(error) => assert_eq!(error.code, "game.notFound"),
        Ok(_) => return Err("expected game.notFound".into()),
    }
    Ok(())
}
