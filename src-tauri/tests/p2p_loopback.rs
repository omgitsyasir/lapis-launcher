//! Two real daemons pair on loopback; a game and an extension travel between two engines.
//! Run with `LAPIS_P2P_BIN` and `LAPIS_P2P_ACQUIRE_BIN` set and `--ignored`.

mod support;

use std::time::Duration;

use lapis_engine::{ApprovalState, GameSourceKind, GameState, TransferKind, TransferRequestDto};
use lapis_engine::{CanonicalId, GameMetadata, GameSource, TransferState};
use lapis_launcher_lib::p2p::inbox::{OfferKind, OfferState};
use lapis_launcher_lib::p2p::pairing;
use lapis_launcher_lib::p2p::supervisor_types::State;
use serde_json::json;
use support::p2p::*;
use support::{pack_zip, Scratch, EXT_ID};

const LONG: Duration = Duration::from_secs(60);

async fn running(node: &Node) -> Result<String, Box<dyn std::error::Error>> {
    until("the daemon to run", Duration::from_secs(40), || async {
        let status = node.host.supervisor().status();
        match status.state {
            State::Running => status.device_id,
            State::Failed | State::Incompatible => None,
            _ => None,
        }
    })
    .await
}

async fn first_offer(
    node: &Node,
    kind: OfferKind,
    state: OfferState,
) -> Result<String, Box<dyn std::error::Error>> {
    until("an offer", LONG, || async {
        node.host
            .incoming_list()
            .await
            .into_iter()
            .find(|o| o.kind == kind && o.state == state)
            .map(|o| o.offer_id)
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs LAPIS_P2P_BIN and LAPIS_P2P_ACQUIRE_BIN"]
async fn two_daemons_pair_and_exchange_a_game_and_an_extension() -> Test {
    let Some((daemon, acquire)) = binaries() else {
        return Ok(());
    };
    let work = Scratch::new()?;
    let zip = pack_p2p(&work.0, &daemon, &acquire)?;

    // A's game: a nested folder, an empty file and game.exe.
    let fixture = work.0.join("fixture");
    std::fs::create_dir_all(fixture.join("data").join("deep"))?;
    std::fs::write(fixture.join("game.exe"), b"MZ-game")?;
    std::fs::write(
        fixture.join("data").join("deep").join("a.bin"),
        vec![7u8; 300_000],
    )?;
    std::fs::write(fixture.join("data").join("empty.txt"), b"")?;

    let a = node(&zip, Some(LocalCopy(fixture.clone()))).await?;
    let b = node(&zip, None).await?;
    let (a_id, b_id) = (running(&a).await?, running(&b).await?);
    assert_ne!(a_id, b_id);
    let (a_json, b_json) = (
        daemon_json(&a).ok_or("no daemon.json on A")?,
        daemon_json(&b).ok_or("no daemon.json on B")?,
    );
    assert_eq!(a_json["deviceId"], json!(a_id));
    let pids: Vec<u64> = [&a_json, &b_json]
        .iter()
        .filter_map(|j| j["pid"].as_u64())
        .collect();
    assert_eq!(pids.len(), 2);

    // A installs its game through the test provider.
    let source = GameSource::new(GameSourceKind::Local, "local", "fixture");
    let request = TransferRequestDto {
        canonical_id: CanonicalId::parse("local:loopback-game")?,
        title: "Loopback Game".to_owned(),
        source,
        driver_key: "local".to_owned(),
        kind: TransferKind::Depot,
        destination: a.scratch.0.join("games").join("loopback"),
        expected_tree_hash: None,
        driver_state: None,
        metadata: GameMetadata::default(),
    };
    a.engine.enqueue(request).await?;
    let game = until("A's game to install", LONG, || async {
        let game = a
            .engine
            .games()
            .await
            .ok()?
            .into_iter()
            .find(|g| g.title == "Loopback Game")?;
        (game.state == GameState::Installed && game.capabilities.can_share_p2p).then_some(game)
    })
    .await?;
    let tree = game.tree_hash.clone().ok_or("no tree hash")?;

    // Pair B with A's invite.
    let (link_a, link_b) = (a.host.link()?, b.host.link()?);
    let invite = pairing::start(&*link_a, "invite").await?;
    pairing::accept(&*link_b, &invite.uri.ok_or("no invite uri")?, None).await?;
    for (link, other) in [(&link_a, &b_id), (&link_b, &a_id)] {
        let friend = until("the friend to appear", Duration::from_secs(20), || async {
            pairing::friends(&**link)
                .await
                .ok()?
                .into_iter()
                .find(|f| &f.device_id == other)
        })
        .await?;
        assert_eq!(friend.role, "restricted");
    }

    // The game: pending (never auto-accepted), accept, ready, install.
    a.host.offer_game(game.id, vec![b_id.clone()]).await?;
    let offer = first_offer(&b, OfferKind::Game, OfferState::Pending).await?;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let still = b
        .host
        .incoming_list()
        .await
        .into_iter()
        .find(|o| o.offer_id == offer);
    assert_eq!(still.map(|o| o.state), Some(OfferState::Pending));
    b.host.accept(&offer).await?;
    first_offer(&b, OfferKind::Game, OfferState::Ready).await?;
    let library = b.scratch.0.join("library");
    std::fs::create_dir_all(&library)?;
    b.host
        .install_game(&offer, &library.to_string_lossy())
        .await?;
    let installed = until("B's game to install", Duration::from_secs(120), || async {
        let jobs = b.engine.jobs(50).await.ok()?;
        // A failed job will not recover by waiting: report its error instead of timing out.
        if let Some(failed) = jobs.iter().find(|j| j.state == TransferState::Failed) {
            return Some(Err(format!("B's install job failed: {failed:?}")));
        }
        let game = b
            .engine
            .games()
            .await
            .ok()?
            .into_iter()
            .find(|g| g.title == "Loopback Game")?;
        (game.state == GameState::Installed).then_some(Ok(game))
    })
    .await??;
    assert_eq!(installed.tree_hash.as_deref(), Some(tree.as_str()));
    assert!(installed
        .sources
        .iter()
        .any(|s| s.kind == GameSourceKind::Peer && s.driver_key == "p2p"));

    // The extension: installed only on A, sent to B, lands disabled and unapproved.
    let ext_zip = work.0.join("test-ext.zip");
    std::fs::write(&ext_zip, pack_zip("1.0.0")?)?;
    let record = a.engine.install_extension_file(&ext_zip).await?;
    a.engine
        .trust_publisher(
            &record.publisher_key.clone().ok_or("no key")?,
            "Test publisher",
        )
        .await?;
    a.engine.approve(EXT_ID, &record.version).await?;
    a.host.offer_extension(EXT_ID, vec![b_id.clone()]).await?;
    let offer = first_offer(&b, OfferKind::Extension, OfferState::Pending).await?;
    b.host.accept(&offer).await?;
    first_offer(&b, OfferKind::Extension, OfferState::Ready).await?;
    let received = b.host.install_extension(&offer).await?;
    assert_eq!(received.id, EXT_ID);
    assert!(!received.enabled);
    assert_ne!(received.approval, ApprovalState::Approved);
    assert_eq!(received.source_key, "folder");
    assert!(b
        .host
        .incoming_list()
        .await
        .iter()
        .any(|o| o.state == OfferState::Done));
    assert!(!b
        .data_dir
        .join("extension-data")
        .join(P2P_ID)
        .join("p2p")
        .join("lapis")
        .join("inbox")
        .join(format!("{offer}-x"))
        .exists());

    // Shutdown leaves no daemon and no daemon.json.
    let (ja, jb) = (daemon_json(&a), daemon_json(&b));
    assert!(ja.is_some() && jb.is_some());
    a.host.shutdown().await;
    b.host.shutdown().await;
    assert!(daemon_json(&a).is_none() && daemon_json(&b).is_none());
    until("the daemons to be gone", Duration::from_secs(5), || async {
        pids.iter().all(|p| !alive(*p)).then_some(())
    })
    .await?;
    a.engine.shutdown().await;
    b.engine.shutdown().await;
    Ok(())
}
