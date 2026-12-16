use super::*;
use crate::p2p::device_pairing_fakes::{peer, ScriptLink, Test, NOW};
use crate::p2p::Scratch;
use serde_json::json;
use std::sync::atomic::Ordering;

#[tokio::test]
async fn the_inviter_promotes_only_for_a_session_started_as_a_device_pair() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([peer("PEER-1", "restricted")]));
    let event = json!({"sessionId": "S1", "deviceId": "PEER-1", "name": "Deck"});
    // A friend session, or no session at all, is never promoted.
    assert!(on_pair_succeeded(&link, &store, &event, NOW)
        .await
        .is_none());
    assert!(
        on_pair_succeeded(&link, &store, &json!({"deviceId": "PEER-1"}), NOW)
            .await
            .is_none()
    );
    assert!(link.roles().is_empty());
    start(&link, &store, "code", NOW).await?;
    let linked = on_pair_succeeded(&link, &store, &event, NOW).await;
    assert_eq!(linked.map(|l| l.promoted), Some(true));
    assert_eq!(link.roles(), [("PEER-1".to_owned(), "full".to_owned())]);
    // The session is used up: the same event again promotes nothing more.
    assert!(on_pair_succeeded(&link, &store, &event, NOW)
        .await
        .is_none());
    assert_eq!(link.roles().len(), 1);
    Ok(())
}

#[tokio::test]
async fn an_expired_cancelled_or_failed_device_session_never_promotes() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([peer("PEER-1", "restricted")]));
    let event = json!({"sessionId": "S1", "deviceId": "PEER-1"});
    start(&link, &store, "code", NOW).await?;
    let late = on_pair_succeeded(&link, &store, &event, 4_000_000_000_000).await;
    assert!(late.is_none(), "expired");
    start(&link, &store, "code", NOW).await?;
    cancel(&link, &store, "S1", NOW).await?;
    assert!(
        on_pair_succeeded(&link, &store, &event, NOW)
            .await
            .is_none(),
        "cancelled"
    );
    start(&link, &store, "code", NOW).await?;
    on_pair_failed(&store, &json!({"sessionId": "S1"}), NOW);
    assert!(
        on_pair_succeeded(&link, &store, &event, NOW)
            .await
            .is_none(),
        "failed"
    );
    assert!(link.roles().is_empty());
    Ok(())
}

#[tokio::test]
async fn an_inviter_promotion_that_fails_is_listed_as_unfinished() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([peer("PEER-1", "restricted")]));
    start(&link, &store, "code", NOW).await?;
    link.role_fails.store(true, Ordering::SeqCst);
    let event = json!({"sessionId": "S1", "deviceId": "PEER-1"});
    let linked = on_pair_succeeded(&link, &store, &event, NOW).await;
    assert_eq!(linked.map(|l| l.promoted), Some(false));
    assert_eq!(store.read(NOW).unfinished, ["PEER-1"]);
    Ok(())
}

#[tokio::test]
async fn devices_are_the_full_and_admin_peers_and_the_unfinished_ones() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let peers = json!([
        peer("A", "full"),
        peer("B", "restricted"),
        peer("C", "admin"),
        peer("D", "restricted")
    ]);
    let link = ScriptLink::new(peers);
    store.add_unfinished("D", NOW)?;
    let all = devices(&link, &store, NOW).await?;
    let view: Vec<_> = all
        .iter()
        .map(|d| (d.friend.device_id.as_str(), d.linking))
        .collect();
    assert_eq!(view, [("A", false), ("C", false), ("D", true)]);
    let friends: Vec<_> = pairing::friends(&link)
        .await?
        .into_iter()
        .map(|f| f.device_id)
        .collect();
    assert_eq!(friends, ["B", "D"], "friends are only the restricted peers");
    Ok(())
}

#[tokio::test]
async fn unlinking_demotes_to_restricted_and_forgets_the_unfinished_mark() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([]));
    store.add_unfinished("A", NOW)?;
    unlink(&link, &store, "A", NOW).await?;
    assert_eq!(link.roles(), [("A".to_owned(), "restricted".to_owned())]);
    assert!(store.read(NOW).unfinished.is_empty());
    assert!(unlink(&link, &store, "bad id!", NOW).await.is_err());
    assert_eq!(
        link.names().iter().filter(|m| *m == "v1.peer.role").count(),
        1
    );
    Ok(())
}

#[tokio::test]
async fn no_flow_ever_sends_admin() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([peer("PEER-1", "restricted"), peer("A", "admin")]));
    accept(&link, &store, "D-K7Q2-9XPM", None, NOW).await?;
    start(&link, &store, "code", NOW).await?;
    let event = json!({"sessionId": "S1", "deviceId": "PEER-1"});
    on_pair_succeeded(&link, &store, &event, NOW).await;
    unlink(&link, &store, "A", NOW).await?;
    assert!(link
        .roles()
        .iter()
        .all(|(_, role)| role == "full" || role == "restricted"));
    Ok(())
}

#[tokio::test]
async fn an_unfinished_id_removed_as_a_friend_can_no_longer_be_finished() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([peer("PEER-1", "restricted")]));
    store.add_unfinished("PEER-1", NOW)?;
    forget_peer(&store, "PEER-1", NOW);
    let refused = finish_linking(&link, &store, "PEER-1", NOW).await.err();
    assert_eq!(refused.map(|e| e.code), Some("p2p.notADevicePair"));
    assert!(link.roles().is_empty());
    Ok(())
}

#[tokio::test]
async fn an_unfinished_id_paired_again_as_a_friend_can_no_longer_be_finished() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let link = ScriptLink::new(json!([peer("PEER-1", "restricted")]));
    // The acceptor of a friend code.
    store.add_unfinished("PEER-1", NOW)?;
    accept_friend(&link, &store, "K7Q2-9XPM", None, NOW).await?;
    assert!(store.read(NOW).unfinished.is_empty());
    let refused = finish_linking(&link, &store, "PEER-1", NOW).await.err();
    assert_eq!(refused.map(|e| e.code), Some("p2p.notADevicePair"));
    // The inviter of a friend session: its pair.succeeded clears the mark and promotes nothing.
    store.add_unfinished("PEER-1", NOW)?;
    let event = json!({"sessionId": "FRIEND-S", "deviceId": "PEER-1"});
    assert!(on_pair_succeeded(&link, &store, &event, NOW)
        .await
        .is_none());
    assert!(store.read(NOW).unfinished.is_empty());
    assert!(link.roles().is_empty());
    // An event without a session (the other side of a pair) leaves the mark alone.
    store.add_unfinished("PEER-1", NOW)?;
    let bare = json!({"deviceId": "PEER-1"});
    assert!(on_pair_succeeded(&link, &store, &bare, NOW).await.is_none());
    assert_eq!(store.read(NOW).unfinished, ["PEER-1"]);
    Ok(())
}

#[tokio::test]
async fn only_devices_and_unfinished_links_can_be_removed_as_devices() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    let peers = json!([
        peer("A", "full"),
        peer("B", "admin"),
        peer("F", "restricted"),
        peer("U", "restricted")
    ]);
    let link = ScriptLink::new(peers);
    store.add_unfinished("U", NOW)?;
    for ok in ["A", "B", "U"] {
        assert!(
            check_removable(&link, &store, ok, NOW).await.is_ok(),
            "{ok}"
        );
    }
    for no in ["F", "nobody", "bad id!"] {
        let refused = check_removable(&link, &store, no, NOW).await.err();
        assert!(refused.is_some(), "{no}");
    }
    let friend = check_removable(&link, &store, "F", NOW).await.err();
    assert_eq!(friend.map(|e| e.code), Some("p2p.notADevicePair"));
    assert!(!link.names().iter().any(|m| m == "v1.peers.remove"));
    Ok(())
}
