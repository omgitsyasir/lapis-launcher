//! Unit tests for [`MockBackend`] fixtures, state mutations, and [`EngineEvent`] emissions.

use std::collections::BTreeMap;
use std::path::PathBuf;

use lapis_domain::{
    CanonicalId, GameSource, GameSourceKind, GameState, TransferKind, TransferState,
};
use lapis_engine::{
    ConflictChoice, EngineEvent, LaunchRequestDto, SyncEventState, TransferRequestDto,
};

use super::MockBackend;
use crate::library_edit::AddGameInput;
use crate::uninstall_options::UninstallChoice;

fn drain(rx: &async_channel::Receiver<EngineEvent>) -> Vec<EngineEvent> {
    let mut out = Vec::new();
    while let Ok(ev) = rx.try_recv() {
        out.push(ev);
    }
    out
}

#[tokio::test]
async fn seeded_fixtures_are_populated_and_empty_is_clean() {
    let mock = MockBackend::new();
    let games = mock.list_games().await.unwrap_or_default();
    assert_eq!(games.len(), 5);
    assert_eq!(mock.list_transfers(10).await.unwrap_or_default().len(), 2);
    assert_eq!(mock.list_conflicts(None).await.unwrap_or_default().len(), 1);
    assert_eq!(mock.devices().await.unwrap_or_default().len(), 2);
    assert_eq!(mock.remotes().await.unwrap_or_default().len(), 2);
    assert_eq!(
        mock.list_extensions()
            .await
            .map(|o| o.extensions.len())
            .unwrap_or(0),
        5
    );
    let details = mock
        .game_details("steam:504230".into())
        .await
        .ok()
        .flatten();
    assert!(details.is_some_and(|d| !d.achievements.is_empty() && !d.dlc.is_empty()));

    let empty = MockBackend::empty();
    assert!(empty.list_games().await.unwrap_or_default().is_empty());
    assert!(
        empty
            .list_transfers(10)
            .await
            .unwrap_or_default()
            .is_empty()
    );
    assert!(
        empty
            .list_conflicts(None)
            .await
            .unwrap_or_default()
            .is_empty()
    );
    assert!(empty.get_engine_status().await.is_ok_and(|s| s.connected));
}

#[tokio::test]
async fn launch_attributes_suspend_resume_and_stop_emit_events() {
    let mock = MockBackend::new();
    let rx = mock.subscribe_events();
    let games = mock.list_games().await.unwrap_or_default();
    let Some(celeste) = games.iter().find(|g| g.title == "Celeste") else {
        panic!("seeded Celeste game missing");
    };

    let req = LaunchRequestDto {
        game_id: celeste.id,
        attributes: BTreeMap::from([
            ("private".into(), "true".into()),
            ("ignored".into(), "nope".into()),
        ]),
        ..Default::default()
    };
    let res = mock.launch_game(req).await;
    assert!(res.is_ok_and(|r| r.pid.is_some() && r.session_id.is_some()));
    let attrs = mock.run_attributes(celeste.id).await.unwrap_or_default();
    assert_eq!(attrs, BTreeMap::from([("private".into(), "true".into())]));

    let updated = mock
        .set_run_attributes(
            celeste.id,
            BTreeMap::from([("level".into(), Some("ch2".into()))]),
        )
        .await
        .unwrap_or_default();
    assert_eq!(updated.get("level").map(String::as_str), Some("ch2"));

    assert!(mock.suspend_game(celeste.id).await.is_ok());
    assert!(mock.resume_game(celeste.id).await.is_ok());
    assert!(mock.stop_game(celeste.id).await.is_ok());
    assert_eq!(
        mock.get_game(celeste.id)
            .await
            .ok()
            .flatten()
            .map(|g| g.state),
        Some(GameState::Installed)
    );

    let events = drain(&rx);
    assert!(
        events.iter().any(
            |e| matches!(e, EngineEvent::GameStarted { game_id, .. } if *game_id == celeste.id)
        )
    );
    assert!(events.iter().any(
        |e| matches!(e, EngineEvent::RunAttributesChanged { game_id, .. } if *game_id == celeste.id)
    ));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EngineEvent::GameSuspended { game_id } if *game_id == celeste.id))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EngineEvent::GameResumed { game_id } if *game_id == celeste.id))
    );
    assert!(
        events.iter().any(
            |e| matches!(e, EngineEvent::GameExited { game_id, .. } if *game_id == celeste.id)
        )
    );
}

#[tokio::test]
async fn enqueue_pause_resume_cancel_and_discard_transfer_emit_events() {
    let mock = MockBackend::new();
    let rx = mock.subscribe_events();
    let Ok(cid) = CanonicalId::parse("steam:413150") else {
        panic!("valid canonical id");
    };
    let req = TransferRequestDto {
        canonical_id: cid,
        title: "Stardew Valley".into(),
        source: GameSource::new(GameSourceKind::Server, "lapis-remote-server", "413150"),
        driver_key: "lapis-remote-server".into(),
        kind: TransferKind::ServerDownload,
        destination: PathBuf::from("/mock/games/Stardew Valley"),
        expected_tree_hash: None,
        driver_state: None,
        metadata: Default::default(),
    };
    let Ok(enq) = mock.enqueue_transfer(req).await else {
        panic!("enqueue failed");
    };
    assert!(!enq.already_active);
    assert_eq!(enq.job.state, TransferState::Queued);

    let paused = mock.pause_transfer(enq.job.id).await;
    assert_eq!(paused.ok().map(|j| j.state), Some(TransferState::Paused));
    let resumed = mock.resume_transfer(enq.job.id).await;
    assert_eq!(resumed.ok().map(|j| j.state), Some(TransferState::Running));
    let cancelled = mock.cancel_transfer(enq.job.id).await;
    assert_eq!(
        cancelled.ok().map(|j| j.state),
        Some(TransferState::Cancelled)
    );
    assert!(mock.discard_transfer(enq.job.id).await.is_ok());

    let events = drain(&rx);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EngineEvent::TransferChanged { job } if job.id == enq.job.id))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EngineEvent::TransferRemoved { id } if *id == enq.job.id))
    );
}

#[tokio::test]
async fn sync_now_and_resolve_conflict_update_state_and_emit_events() {
    let mock = MockBackend::new();
    let rx = mock.subscribe_events();
    let Ok(pass) = mock.sync_now(None).await else {
        panic!("sync_now failed");
    };
    assert_eq!(pass.remotes.len(), 2);

    let conflicts = mock.list_conflicts(None).await.unwrap_or_default();
    let Some(conflict) = conflicts.first() else {
        panic!("expected seeded conflict");
    };
    let resolved = mock
        .resolve_conflict(conflict.id.clone(), ConflictChoice::KeepLocal)
        .await;
    assert!(resolved.is_ok());
    assert!(
        mock.list_conflicts(None)
            .await
            .unwrap_or_default()
            .is_empty()
    );

    let events = drain(&rx);
    assert!(events.iter().any(|e| matches!(
        e,
        EngineEvent::SyncStateChanged {
            state: SyncEventState::Syncing,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        EngineEvent::SyncStateChanged {
            state: SyncEventState::Synced,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(e, EngineEvent::ConflictResolved { conflict_id, .. } if *conflict_id == conflict.id)));
}

#[tokio::test]
async fn snapshot_saves_and_fetch_save_emit_events() {
    let mock = MockBackend::new();
    let rx = mock.subscribe_events();
    let games = mock.list_games().await.unwrap_or_default();
    let Some(hk) = games.iter().find(|g| g.title == "Hollow Knight") else {
        panic!("seeded Hollow Knight missing");
    };

    let snap = mock
        .snapshot_saves(LaunchRequestDto {
            game_id: hk.id,
            ..Default::default()
        })
        .await;
    assert!(snap.is_ok_and(|s| s.fingerprint.is_some()));
    assert!(mock.fetch_save(hk.id, "save-hk-deck".into()).await.is_ok());
    let nodes = mock.save_nodes(hk.id).await.unwrap_or_default();
    assert!(
        nodes
            .iter()
            .any(|n| n.save_id == "save-hk-deck" && n.blobs_local)
    );

    let events = drain(&rx);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EngineEvent::GameChanged { game_id } if *game_id == hk.id))
    );
    assert!(events.iter().any(|e| matches!(e, EngineEvent::SaveFetchProgress { game_id, save_id, .. } if *game_id == hk.id && save_id == "save-hk-deck")));
}

#[tokio::test]
async fn validation_and_mutating_helpers_behave_accurately() {
    let mock = MockBackend::new();
    let rx = mock.subscribe_events();

    assert_eq!(
        mock.open_external_url("http://insecure.invalid".into())
            .await
            .err()
            .map(|e| e.code),
        Some("url.invalid")
    );
    assert!(
        mock.open_external_url("https://example.com/auth".into())
            .await
            .is_ok()
    );
    assert_eq!(
        mock.set_discord_app_id(Some("bad".into()))
            .await
            .err()
            .map(|e| e.code),
        Some("discord.invalidAppId")
    );
    assert_eq!(
        mock.uninstall_extension("lapis-discord".into())
            .await
            .err()
            .map(|e| e.code),
        Some("extension.bundled")
    );
    assert_eq!(
        mock.forget_device("dev-mock-local".into())
            .await
            .err()
            .map(|e| e.code),
        Some("sync.thisDevice")
    );

    let Ok(added) = mock
        .add_local_game(AddGameInput {
            title: "Hades".into(),
            install_dir: "/mock/games/Hades".into(),
            canonical_id: Some("steam:1145360".into()),
            executable: None,
        })
        .await
    else {
        panic!("add_local_game failed");
    };
    assert!(
        mock.uninstall_game(
            added.id,
            UninstallChoice {
                remove_record: true,
                ..Default::default()
            }
        )
        .await
        .is_ok()
    );
    assert!(mock.get_game(added.id).await.ok().flatten().is_none());

    mock.shutdown().await;
    let events = drain(&rx);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EngineEvent::GameChanged { game_id } if *game_id == added.id))
    );
    assert!(events.iter().any(|e| matches!(e, EngineEvent::GameStateChanged { game_id, state: None } if *game_id == added.id)));
    assert!(events.iter().any(|e| matches!(e, EngineEvent::ShutDown)));
}
