//! `library_edit` against a real engine in a temp folder. Refreshing is only checked for a
//! game with no provider: the engine's fake-provider helpers are crate-private and a real
//! provider needs a working extension.

use std::error::Error;
use std::path::PathBuf;

use lapis_engine::{
    ActionKind, Arch, EngineConfig, EngineError, GameState, InstallOrigin, LapisEngine,
    LaunchAction, Os, SavePathRule,
};
use uuid::Uuid;

use super::*;

type Test = Result<(), Box<dyn Error>>;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-l2-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn game_dir(&self) -> Result<PathBuf, Box<dyn Error>> {
        let dir = self.0.join("games").join("demo");
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("game.exe"), b"MZ")?;
        Ok(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn open(scratch: &Scratch) -> Result<LapisEngine, Box<dyn Error>> {
    let (engine, _) = LapisEngine::open(EngineConfig::new(scratch.0.join("data"))).await?;
    Ok(engine)
}

fn input(title: &str, dir: &std::path::Path, id: Option<&str>) -> AddGameInput {
    AddGameInput {
        title: title.to_owned(),
        install_dir: dir.to_string_lossy().into_owned(),
        canonical_id: id.map(str::to_owned),
        executable: None,
    }
}

fn code<T>(result: Result<T, EngineError>) -> Result<&'static str, Box<dyn Error>> {
    match result {
        Err(error) => Ok(error.code),
        Ok(_) => Err("expected an error".into()),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn adding_a_game_stages_it_and_keeps_a_store_id() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    let outcome = async {
        let dir = scratch.game_dir()?;
        let game = add_local(&engine, input("  Demo ", &dir, None)).await?;
        assert_eq!(game.title, "Demo");
        assert_eq!(game.state, GameState::Staged);
        assert_eq!(game.install_origin, InstallOrigin::Adopted);
        assert!(String::from(game.canonical_id.clone()).starts_with("local:"));

        let other = scratch.0.join("games").join("steamed");
        std::fs::create_dir_all(&other)?;
        let game = add_local(&engine, input("Steamed", &other, Some("steam:1740300"))).await?;
        assert_eq!(String::from(game.canonical_id), "steam:1740300");
        Ok::<(), Box<dyn Error>>(())
    }
    .await;
    engine.shutdown().await;
    outcome
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_input_is_refused_with_stable_codes() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    let outcome = async {
        let dir = scratch.game_dir()?;
        let staging = scratch.0.join("games").join(".lapis-staging").join("job");
        std::fs::create_dir_all(&staging)?;
        assert_eq!(
            code(add_local(&engine, input("X", &staging, None)).await)?,
            "game.invalidInstallDir"
        );
        assert_eq!(
            code(
                add_local(
                    &engine,
                    input("X", std::path::Path::new("games/demo"), None)
                )
                .await
            )?,
            "game.invalidInstallDir"
        );
        assert_eq!(
            code(add_local(&engine, input("  ", &dir, None)).await)?,
            "library.invalidTitle"
        );
        assert_eq!(
            code(add_local(&engine, input("X", &dir, Some("nonsense"))).await)?,
            "library.invalidCanonicalId"
        );
        Ok::<(), Box<dyn Error>>(())
    }
    .await;
    engine.shutdown().await;
    outcome
}

#[tokio::test(flavor = "multi_thread")]
async fn actions_and_save_rules_round_trip() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    let outcome = async {
        let dir = scratch.game_dir()?;
        let added = add_local(&engine, input("Demo", &dir, None)).await?;

        let mut tool = LaunchAction::primary("Play", "game.exe");
        tool.os = vec![Os::Windows];
        tool.arch = Some(Arch::X64);
        let mut editor = LaunchAction::primary("Editor", "editor.exe");
        editor.is_primary = false;
        editor.kind = ActionKind::Editor;
        let set = set_actions(&engine, added.id, vec![tool, editor]).await?;
        assert_eq!(set.actions.len(), 2);
        let stored = engine.game(added.id).await?.ok_or("game missing")?;
        assert_eq!(stored.state, GameState::Installed);
        assert!(stored.actions[0].is_primary && stored.actions[0].arch == Some(Arch::X64));
        assert_eq!(stored.actions[1].kind, ActionKind::Editor);

        let blank = LaunchAction::primary("Play", "");
        assert!(!code(set_actions(&engine, added.id, vec![blank]).await)?.is_empty());

        let mut rule = SavePathRule::file("{InstallDir}/saves", vec![Os::Windows]);
        rule.include = vec!["*.sav".to_owned(), "slot?.dat".to_owned()];
        rule.recursive = true;
        let set = set_save_paths(&engine, added.id, vec![rule.clone()]).await?;
        assert_eq!(set.save_paths, vec![rule.clone()]);

        rule.include = vec!["a/b.sav".to_owned()];
        assert_eq!(
            code(set_save_paths(&engine, added.id, vec![rule]).await)?,
            "library.invalidSavePath"
        );
        Ok::<(), Box<dyn Error>>(())
    }
    .await;
    engine.shutdown().await;
    outcome
}

#[tokio::test(flavor = "multi_thread")]
async fn refresh_without_a_provider_and_cancel_with_nothing_running() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    let outcome = async {
        let dir = scratch.game_dir()?;
        let added = add_local(&engine, input("Demo", &dir, None)).await?;
        assert_eq!(
            code(refresh(&engine, added.id, false).await)?,
            "metadata.noProvider"
        );
        assert!(!cancel_refresh(&engine, added.id).await?);
        Ok::<(), Box<dyn Error>>(())
    }
    .await;
    engine.shutdown().await;
    outcome
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rule_taking_in_far_more_than_one_game_is_too_wide() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    let outcome = async {
        let dir = scratch.game_dir()?;
        let added = add_local(&engine, input("Demo", &dir, None)).await?;
        for wide in ["%APPDATA%", "%DOCUMENTS%/My Games"] {
            let rule = SavePathRule::file(wide, vec![Os::Windows]);
            assert_eq!(
                code(set_save_paths(&engine, added.id, vec![rule]).await)?,
                "rules.tooWide"
            );
        }
        let narrow = SavePathRule::file("%APPDATA%/SomeGame", vec![Os::Windows]);
        let set = set_save_paths(&engine, added.id, vec![narrow.clone()]).await?;
        assert_eq!(set.save_paths, vec![narrow]);
        Ok::<(), Box<dyn Error>>(())
    }
    .await;
    engine.shutdown().await;
    outcome
}
