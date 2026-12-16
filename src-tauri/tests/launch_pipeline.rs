//! The launch pipeline against a real engine in a temp folder: emulator binding, identity,
//! uninstall and suspend. Nothing here reads the real Lapis data folder or a real game.

mod support;

use lapis_engine::GameState;
use lapis_launcher_lib::emulator_binding::{app_id_from_canonical, bind, candidates, clear};
use lapis_launcher_lib::emulator_build::refresh;
use lapis_launcher_lib::emulator_targets::{probe_libraries, target_dirs};
use lapis_launcher_lib::identity::account_of;
use lapis_launcher_lib::identity_store::load_or_create;
use lapis_launcher_lib::uninstall_options::{to_options, UninstallChoice};
use support::bed::{code, Bed};
use support::{install_emulator, Test, EMU_ID};
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread")]
async fn an_emulator_binds_writes_its_files_and_clears() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("emu", &["bin/steam_api64.dll"]).await?;
        install_emulator(&bed.engine, &bed.scratch, true).await?;

        let unconfirmed = bind(&bed.engine, game.id, EMU_ID, "480", false, false).await;
        assert_eq!(code(unconfirmed)?, "emulator.notConfirmed");
        for typed in ["abc", "0", "12345678901", ""] {
            let bad = bind(&bed.engine, game.id, EMU_ID, typed, true, false).await;
            assert_eq!(code(bad)?, "game.invalidId", "{typed}");
        }
        let unchanged = bed.engine.game(game.id).await?.ok_or("no game")?;
        assert_eq!(unchanged.canonical_id.to_string(), "steam:480");

        bind(&bed.engine, game.id, EMU_ID, "480", true, false).await?;
        let stored = bed.engine.game_overlays(game.id).await?;
        assert_eq!(stored.len(), 1);
        assert!(stored[0].confirmed && stored[0].extra_files.is_empty());
        let linked = bed.engine.game(game.id).await?.ok_or("no game")?;
        let canonical = linked.canonical_id.to_string();
        assert_eq!(
            app_id_from_canonical(&canonical, "steam").as_deref(),
            Some("480")
        );
        let probed = bed.engine.game(game.id).await?.ok_or("no game")?;
        let libraries = probe_libraries(&bed.engine, &probed).await?;
        let dirs = target_dirs(&libraries, &["steam_api64.dll".to_owned()])?;
        assert_eq!(dirs, vec!["bin".to_owned()]);
        let found = candidates(
            &bed.engine.extensions().await?,
            &bed.engine.registry().await?,
        );
        assert!(!found.is_empty() && found.iter().all(|c| c.usable && c.prepare));
        assert_eq!(found[0].emulates.as_deref(), Some("steam"));
        refresh(&bed.engine, game.id).await?;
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
        install_emulator(&bed.engine, &bed.scratch, false).await?;
        let disabled = bind(&bed.engine, with_dll.id, EMU_ID, "480", true, false).await;
        assert_eq!(code(disabled)?, "extension.notUsable");
        let missing = bind(&bed.engine, with_dll.id, "nope", "480", true, false).await;
        assert_eq!(code(missing)?, "extension.notFound");

        bed.engine.set_enabled(EMU_ID, true).await?;
        std::fs::remove_file(bed.scratch.0.join("games/dll/steam_api64.dll"))?;
        let none = bind(&bed.engine, with_dll.id, EMU_ID, "480", true, false).await;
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
        let refused = bind(&bed.engine, game.id, EMU_ID, "480", true, false).await;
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
