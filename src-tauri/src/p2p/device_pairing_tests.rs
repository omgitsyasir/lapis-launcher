use super::*;
use crate::p2p::device_pairing_fakes::{peer, ScriptLink, Test, NOW};
use crate::p2p::Scratch;
use serde_json::json;
use std::sync::atomic::Ordering;

#[tokio::test]
async fn starting_marks_the_code_and_the_link_and_records_the_session() -> Test {
    let scratch = Scratch::new()?;
    let (store, link) = (DeviceStore::new(&scratch.0), ScriptLink::new(json!([])));
    let info = start(&link, &store, "code", NOW).await?;
    assert_eq!(info.code.as_deref(), Some("D-K7Q2-9XPM"));
    assert!(store.read(NOW).sessions.contains_key("S1"));
    let invite = start(&link, &store, "invite", NOW).await?;
    assert_eq!(
        invite.uri.as_deref(),
        Some("lapis://pair?v=1&id=x&kind=device")
    );
    assert!(start(&link, &store, "other", NOW).await.is_err());
    assert!(link.roles().is_empty(), "starting sends no role");
    Ok(())
}

#[tokio::test]
async fn a_friend_code_is_refused_in_the_device_flow_without_asking_the_daemon() -> Test {
    let scratch = Scratch::new()?;
    let (store, link) = (DeviceStore::new(&scratch.0), ScriptLink::new(json!([])));
    let refused = accept(&link, &store, "K7Q2-9XPM", None, NOW).await.err();
    assert_eq!(refused.map(|e| e.code), Some("p2p.notADeviceCode"));
    assert!(link.calls().is_empty());
    Ok(())
}

#[tokio::test]
async fn a_device_code_is_refused_in_the_friend_flow_without_asking_the_daemon() {
    let link = ScriptLink::new(json!([]));
    for code in ["D-K7Q2-9XPM", "lapis://pair?v=1&kind=device"] {
        let refused = pairing::accept(&link, code, None).await.err();
        assert_eq!(refused.map(|e| e.code), Some("p2p.deviceCode"), "{code}");
    }
    assert!(link.calls().is_empty());
}

#[tokio::test]
async fn the_acceptor_promotes_to_full_after_a_marked_code_and_only_that() -> Test {
    let scratch = Scratch::new()?;
    let (store, link) = (DeviceStore::new(&scratch.0), ScriptLink::new(json!([])));
    let linked = accept(&link, &store, "D-K7Q2-9XPM", None, NOW).await?;
    assert!(linked.promoted);
    assert_eq!(linked.device.role, "full");
    assert_eq!(link.roles(), [("PEER-1".to_owned(), "full".to_owned())]);
    let accepted = link
        .calls()
        .into_iter()
        .find(|(m, _)| m == "v1.pair.accept");
    assert_eq!(
        accepted.map(|(_, p)| p["code"].clone()),
        Some(json!("K7Q2-9XPM"))
    );
    // The remote name is kept as the peer's own name.
    assert!(link
        .calls()
        .iter()
        .any(|(m, p)| m == "v1.peer.set" && p["name"] == "Deck"));
    assert!(store.read(NOW).unfinished.is_empty());
    Ok(())
}

#[tokio::test]
async fn a_failed_promotion_leaves_the_peer_restricted_and_listed_as_unfinished() -> Test {
    let scratch = Scratch::new()?;
    let (store, link) = (DeviceStore::new(&scratch.0), ScriptLink::new(json!([])));
    link.role_fails.store(true, Ordering::SeqCst);
    let linked = accept(&link, &store, "D-K7Q2-9XPM", None, NOW).await?;
    assert!(!linked.promoted);
    assert_eq!(linked.device.role, "restricted");
    assert_eq!(store.read(NOW).unfinished, ["PEER-1"]);
    Ok(())
}

#[tokio::test]
async fn finish_linking_retries_only_for_a_device_listed_as_unfinished() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([
        peer("PEER-1", "restricted"),
        peer("FRIEND-9", "restricted")
    ]));
    store.add_unfinished("PEER-1", NOW)?;
    for id in ["FRIEND-9", "UNKNOWN", "bad id!"] {
        let refused = finish_linking(&link, &store, id, NOW)
            .await
            .err()
            .map(|e| e.code);
        assert!(
            matches!(refused, Some("p2p.notADevicePair" | "p2p.not-friend")),
            "{id}"
        );
    }
    assert!(link.roles().is_empty(), "nothing was promoted for a friend");
    let linked = finish_linking(&link, &store, "PEER-1", NOW).await?;
    assert!(linked.promoted);
    assert_eq!(link.roles(), [("PEER-1".to_owned(), "full".to_owned())]);
    assert!(store.read(NOW).unfinished.is_empty());
    Ok(())
}

#[tokio::test]
async fn finish_linking_that_fails_again_stays_unfinished() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([peer("PEER-1", "restricted")]));
    link.role_fails.store(true, Ordering::SeqCst);
    store.add_unfinished("PEER-1", NOW)?;
    assert!(finish_linking(&link, &store, "PEER-1", NOW).await.is_err());
    assert_eq!(store.read(NOW).unfinished, ["PEER-1"]);
    Ok(())
}
