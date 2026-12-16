//! The launch pipeline against a real engine in a temp folder: emulator binding, identity,
//! uninstall and suspend. Nothing here reads the real Lapis data folder or a real game.

mod support;

use std::path::PathBuf;
use std::sync::Arc;

use lapis_engine::{EngineError, GameEntity, GameMetadata, GameState, LapisEngine, LaunchAction};
use lapis_launcher_lib::emulator_binding::{bind, candidates, clear};
use lapis_launcher_lib::emulator_build::refresh;
use lapis_launcher_lib::emulator_files::app_id_of;
use lapis_launcher_lib::emulator_targets::{probe_libraries, target_dirs};
use lapis_launcher_lib::identity::account_of;
use lapis_launcher_lib::identity_store::load_or_create;
use lapis_launcher_lib::library_edit::{add_local, set_actions, AddGameInput};
use lapis_launcher_lib::uninstall_options::{to_options, UninstallChoice};
use support::{install_emulator, open, FakeReleases, Scratch, Test, EMU_ID};
use uuid::Uuid;

struct Bed {
    scratch: Scratch,
    engine: LapisEngine,
}

impl Bed {
    async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let scratch = Scratch::new()?;
        let engine = open(&scratch, &Arc::new(FakeReleases::default())).await?;
        Ok(Self { scratch, engine })
    }

    fn data(&self) -> PathBuf {
        self.scratch.data()
    }

    /// An adopted game in a temp folder, installed through one launch action.
    async fn game(
        &self,
        name: &str,
        files: &[&str],
    ) -> Result<GameEntity, Box<dyn std::error::Error>> {
        self.game_with(name, files, None).await
    }

    /// `drm` is recorded as the title's protection, as a metadata provider would.
    async fn game_with(
        &self,
        name: &str,
        files: &[&str],
        drm: Option<&str>,
    ) -> Result<GameEntity, Box<dyn std::error::Error>> {
        let dir = self.scratch.0.join("games").join(name);
        for file in files.iter().chain(&["game.exe"]) {
            let path = dir.join(file);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(path, b"x")?;
        }
        let input = AddGameInput {
            title: name.to_owned(),
            install_dir: dir.to_string_lossy().into_owned(),
            canonical_id: Some("steam:480".to_owned()),
        };
        let added = add_local(&self.engine, input).await?;
        if let Some(drm) = drm {
            let mut metadata = GameMetadata::default();
            metadata.protection.drm = vec![drm.to_owned()];
            self.engine.set_metadata(added.id, metadata).await?;
        }
        let action = LaunchAction::primary("Play", "game.exe");
        Ok(set_actions(&self.engine, added.id, vec![action]).await?)
    }

    async fn finish(self, outcome: Test) -> Test {
        self.engine.shutdown().await;
        outcome
    }
}

fn code<T>(result: Result<T, EngineError>) -> Result<&'static str, Box<dyn std::error::Error>> {
    match result {
        Err(error) => Ok(error.code),
        Ok(_) => Err("expected an error".into()),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_emulator_binds_writes_its_files_and_clears() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("emu", &["bin/steam_api64.dll"]).await?;
        let data = bed.data();
        install_emulator(&bed.engine, &bed.scratch, true).await?;

        let unconfirmed = bind(&bed.engine, &data, game.id, EMU_ID, "480", false, false).await;
        assert_eq!(code(unconfirmed)?, "emulator.notConfirmed");
        let bad = bind(&bed.engine, &data, game.id, EMU_ID, "abc", true, false).await;
        assert_eq!(code(bad)?, "emulator.invalidAppId");

        bind(&bed.engine, &data, game.id, EMU_ID, "480", true, false).await?;
        let stored = bed.engine.game_overlays(game.id).await?;
        assert_eq!(stored.len(), 1);
        assert!(stored[0].confirmed);
        let paths: Vec<&str> = stored[0]
            .extra_files
            .iter()
            .map(|f| f.path.as_str())
            .collect();
        for expected in ["steam_appid.txt", "configs.user.ini", "configs.app.ini"] {
            assert!(
                paths.contains(&format!("bin/steam_settings/{expected}").as_str()),
                "{paths:?}"
            );
        }
        let identity = load_or_create(&bed.engine, &data).await?;
        let user = stored[0]
            .extra_files
            .iter()
            .find(|f| f.path.ends_with("configs.user.ini"));
        assert!(user
            .ok_or("no user ini")?
            .text
            .contains(&identity.steam_id64));

        assert_eq!(app_id_of(&stored[0]).as_deref(), Some("480"));
        let probed = bed.engine.game(game.id).await?.ok_or("no game")?;
        let libraries = probe_libraries(&bed.engine, &probed).await?;
        let dirs = target_dirs(&libraries, &["steam_api64.dll".to_owned()])?;
        assert_eq!(dirs, vec!["bin".to_owned()]);
        let found = candidates(
            &bed.engine.extensions().await?,
            &bed.engine.registry().await?,
        );
        assert!(!found.is_empty() && found.iter().all(|c| c.usable));
        assert_eq!(found[0].emulates.as_deref(), Some("steam"));
        refresh(&bed.engine, &data, game.id).await?;
        assert_eq!(bed.engine.game_overlays(game.id).await?, stored);

        clear(&bed.engine, game.id).await?;
        assert!(bed.engine.game_overlays(game.id).await?.is_empty());
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unusable_emulator_or_a_game_without_the_library_is_refused() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let with_dll = bed.game("dll", &["steam_api64.dll"]).await?;
        let data = bed.data();
        install_emulator(&bed.engine, &bed.scratch, false).await?;
        let disabled = bind(&bed.engine, &data, with_dll.id, EMU_ID, "480", true, false).await;
        assert_eq!(code(disabled)?, "extension.notUsable");
        let missing = bind(&bed.engine, &data, with_dll.id, "nope", "480", true, false).await;
        assert_eq!(code(missing)?, "extension.notFound");

        bed.engine.set_enabled(EMU_ID, true).await?;
        std::fs::remove_file(bed.scratch.0.join("games/dll/steam_api64.dll"))?;
        let none = bind(&bed.engine, &data, with_dll.id, EMU_ID, "480", true, false).await;
        assert_eq!(code(none)?, "emulator.noTarget");
        assert!(bed.engine.game_overlays(with_dll.id).await?.is_empty());
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_title_with_invasive_drm_is_refused() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed
            .game_with("drm", &["steam_api64.dll"], Some("Denuvo"))
            .await?;
        install_emulator(&bed.engine, &bed.scratch, true).await?;
        let refused = bind(
            &bed.engine,
            &bed.data(),
            game.id,
            EMU_ID,
            "480",
            true,
            false,
        )
        .await;
        assert_eq!(code(refused)?, "emulator.protected");
        assert!(bed.engine.game_overlays(game.id).await?.is_empty());
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_identity_is_stable_and_the_engine_accepts_it() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let first = load_or_create(&bed.engine, &bed.data()).await?;
        let second = load_or_create(&bed.engine, &bed.data()).await?;
        assert!(first.generated);
        assert_eq!(first, second);
        assert!(account_of(first.steam_id64.parse()?).is_some());
        let stored = bed.engine.store_identity("steam").await?;
        assert_eq!(stored.map(|s| s.user_id), Some(first.steam_id64));
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

#[tokio::test(flavor = "multi_thread")]
async fn uninstalling_an_adopted_folder_needs_the_extra_say_so() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("adopted", &[]).await?;
        let folder = bed.scratch.0.join("games/adopted");
        let files = UninstallChoice {
            files: true,
            ..Default::default()
        };
        // The engine refuses to even plan it until the player agrees.
        let unplanned = bed.engine.uninstall_plan(game.id, to_options(&files)).await;
        assert_eq!(code(unplanned)?, "uninstall.adoptedInstall");
        let agreed = UninstallChoice {
            allow_adopted: true,
            ..files.clone()
        };
        let plan = bed
            .engine
            .uninstall_plan(game.id, to_options(&agreed))
            .await?;
        assert!(plan
            .items
            .iter()
            .any(|i| i.folder && i.path.ends_with("adopted")));

        let refused = bed.engine.uninstall_game(game.id, to_options(&files)).await;
        assert_eq!(code(refused)?, "uninstall.adoptedInstall");
        assert!(folder.join("game.exe").exists());

        let allowed = UninstallChoice {
            allow_adopted: true,
            ..files.clone()
        };
        bed.engine
            .uninstall_game(game.id, to_options(&allowed))
            .await?;
        assert!(!folder.exists());
        let kept = bed
            .engine
            .game(game.id)
            .await?
            .ok_or("the record is gone")?;
        assert_ne!(kept.state, GameState::Installed);

        let everything = UninstallChoice {
            remove_record: true,
            allow_adopted: true,
            ..files
        };
        bed.engine
            .uninstall_game(game.id, to_options(&everything))
            .await?;
        assert!(bed.engine.game(game.id).await?.is_none());
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

#[tokio::test(flavor = "multi_thread")]
async fn suspending_a_game_that_is_not_running_is_refused() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("idle", &[]).await?;
        assert_eq!(
            code(bed.engine.suspend_game(game.id).await)?,
            "game.notRunning"
        );
        assert_eq!(
            code(bed.engine.resume_game(game.id).await)?,
            "game.notRunning"
        );
        assert_eq!(
            code(bed.engine.suspend_game(Uuid::new_v4()).await)?,
            "game.notRunning"
        );
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}
