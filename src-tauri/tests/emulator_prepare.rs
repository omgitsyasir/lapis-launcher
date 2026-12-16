//! Emulator packs that do not prepare their own settings, and stale files of ones that do.

mod support;

use lapis_engine::{OverlayBinding, OverlayTextFile};
use lapis_launcher_lib::emulator_binding::{bind, candidates};
use lapis_launcher_lib::emulator_build::refresh;
use support::bed::{code, Bed};
use support::{install_emulator, install_old_emulator, Test, EMU_ID};

#[tokio::test(flavor = "multi_thread")]
async fn a_pack_that_does_not_prepare_is_too_old_to_bind_or_launch() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("old", &["steam_api64.dll"]).await?;
        install_old_emulator(&bed.engine, &bed.scratch).await?;
        let found = candidates(
            &bed.engine.extensions().await?,
            &bed.engine.registry().await?,
        );
        assert_eq!(found.len(), 1);
        assert!(!found[0].usable && !found[0].prepare);
        assert!(found[0]
            .problem
            .as_deref()
            .is_some_and(|p| p.contains("too old")));
        let refused = bind(&bed.engine, game.id, EMU_ID, "480", true, false).await;
        assert_eq!(code(refused)?, "emulator.packageTooOld");
        assert!(bed.engine.game_overlays(game.id).await?.is_empty());

        // A binding left over from before: launching is refused, nothing is rewritten.
        let old = OverlayBinding {
            extension_id: EMU_ID.to_owned(),
            confirmed: true,
            extra_files: Vec::new(),
        };
        bed.engine
            .set_game_overlays(game.id, vec![old.clone()])
            .await?;
        assert_eq!(
            code(refresh(&bed.engine, game.id).await)?,
            "emulator.packageTooOld"
        );
        assert_eq!(bed.engine.game_overlays(game.id).await?, vec![old]);
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

#[tokio::test(flavor = "multi_thread")]
async fn stale_files_of_a_prepare_binding_are_stripped_once() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("stale", &["steam_api64.dll"]).await?;
        install_emulator(&bed.engine, &bed.scratch, true).await?;
        let stale = OverlayBinding {
            extension_id: EMU_ID.to_owned(),
            confirmed: true,
            extra_files: vec![OverlayTextFile {
                path: "steam_settings/steam_appid.txt".to_owned(),
                text: "480".to_owned(),
            }],
        };
        bed.engine.set_game_overlays(game.id, vec![stale]).await?;
        refresh(&bed.engine, game.id).await?;
        let stored = bed.engine.game_overlays(game.id).await?;
        assert_eq!(stored.len(), 1);
        assert!(stored[0].confirmed && stored[0].extra_files.is_empty());
        refresh(&bed.engine, game.id).await?;
        assert_eq!(bed.engine.game_overlays(game.id).await?, stored);
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

fn stale_binding(app_id: &str) -> OverlayBinding {
    OverlayBinding {
        extension_id: EMU_ID.to_owned(),
        confirmed: true,
        extra_files: vec![OverlayTextFile {
            path: "steam_settings/steam_appid.txt".to_owned(),
            text: app_id.to_owned(),
        }],
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_game_keeps_the_app_id_its_stale_files_held() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("repack", &["steam_api64.dll"]).await?;
        // A hand-added repack: no store id, the app id lived only in steam_appid.txt.
        bed.engine
            .relink_game(game.id, "local:my-repack".to_owned())
            .await?;
        install_emulator(&bed.engine, &bed.scratch, true).await?;
        bed.engine
            .set_game_overlays(game.id, vec![stale_binding("1145360")])
            .await?;
        refresh(&bed.engine, game.id).await?;
        let relinked = bed
            .engine
            .game(game.id)
            .await?
            .map(|g| g.canonical_id.to_string());
        assert_eq!(relinked.as_deref(), Some("steam:1145360"));
        let stored = bed.engine.game_overlays(game.id).await?;
        assert!(stored.len() == 1 && stored[0].extra_files.is_empty());
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}

#[tokio::test(flavor = "multi_thread")]
async fn stale_files_with_another_app_id_refuse_the_launch_and_change_nothing() -> Test {
    let bed = Bed::new().await?;
    let outcome = async {
        let game = bed.game("other", &["steam_api64.dll"]).await?;
        install_emulator(&bed.engine, &bed.scratch, true).await?;
        let stale = stale_binding("1145360");
        bed.engine
            .set_game_overlays(game.id, vec![stale.clone()])
            .await?;
        let refused = refresh(&bed.engine, game.id).await;
        assert_eq!(code(refused)?, "emulator.appIdConflict");
        let kept = bed
            .engine
            .game(game.id)
            .await?
            .map(|g| g.canonical_id.to_string());
        assert_eq!(kept.as_deref(), Some("steam:480"));
        assert_eq!(bed.engine.game_overlays(game.id).await?, vec![stale]);
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}
