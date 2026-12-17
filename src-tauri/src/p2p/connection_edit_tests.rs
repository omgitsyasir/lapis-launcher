use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use crate::p2p::rpc::RpcError;
use crate::p2p::supervisor_types::Fut;

type Calls = Arc<Mutex<Vec<(String, Value)>>>;

/// A daemon with a peer list and a failing path, logging every call.
struct Daemon {
    peers: Value,
    calls: Calls,
    fail_path: Option<&'static str>,
}

impl Link for Daemon {
    fn call<'a>(
        &'a self,
        method: &'a str,
        params: Value,
        _: Duration,
    ) -> Fut<'a, Result<Value, RpcError>> {
        if let Ok(mut all) = self.calls.lock() {
            all.push((method.to_owned(), params.clone()));
        }
        let path = params.get("path").and_then(Value::as_str);
        let result = match method {
            "v1.config.set" if path == self.fail_path && path.is_some() => {
                Err(RpcError::unavailable("refused"))
            }
            "v1.peers.list" => Ok(self.peers.clone()),
            "v1.config.get" => Ok(self.peers.clone()),
            _ => Ok(json!({"ok": true})),
        };
        Box::pin(async move { result })
    }
}

fn daemon(peers: Value) -> (Daemon, Calls) {
    let calls = Calls::default();
    let d = Daemon {
        peers,
        calls: Arc::clone(&calls),
        fail_path: None,
    };
    (d, calls)
}

fn sent(calls: &Calls, method: &str) -> Vec<Value> {
    let all = calls.lock().map(|c| c.clone()).unwrap_or_default();
    all.into_iter()
        .filter(|(m, _)| m == method)
        .map(|(_, p)| p)
        .collect()
}

fn helping(friends: bool) -> ConnectionSettings {
    let mut s = ConnectionSettings::defaults();
    s.help_devices = true;
    s.help_friends = friends;
    s
}

/// The shape of `v1.peers.list` and of `config get peers` merged: both read `deviceId`.
fn peers() -> Value {
    json!([
        {"deviceId": "FRIEND-A", "name": "A"},
        {"deviceId": "FRIEND-B", "role": "restricted", "overrides": {"canDiscover": true, "canRelay": true}},
        {"deviceId": "DEVICE-1", "role": "full"},
        {"deviceId": "DEVICE-2", "role": "admin"},
        {"deviceId": "INTRO-1", "introducedBy": "FRIEND-B"}
    ])
}

#[tokio::test]
async fn edits_are_sent_in_order_and_stop_at_the_first_error() {
    let (mut d, calls) = daemon(json!([]));
    d.fail_path = Some("b");
    let edits: Vec<(String, Value)> = ["a", "b", "c"]
        .iter()
        .map(|p| ((*p).to_owned(), json!(1)))
        .collect();
    let result = edit_config(&d, &edits).await;
    let sets = sent(&calls, "v1.config.set");
    assert_eq!(sets.len(), 2, "c is never sent");
    assert_eq!(sets[0]["path"], "a");
    let message = result.err().map(|e| e.message).unwrap_or_default();
    assert!(message.contains("Could not set b"), "{message}");
}

#[test]
fn the_live_keys_are_always_the_same_three_and_follow_the_toggle() {
    let on = live_calls(&helping(false));
    let paths: Vec<&str> = on.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        [
            "discoveryServer.enabled",
            "relayServer.enabled",
            "relayServer.maxBytesPerSec"
        ]
    );
    assert_eq!(on[0].1, json!(true));
    assert_eq!(on[2].1, json!(1_000_000));
    let off = live_calls(&ConnectionSettings::defaults());
    assert_eq!(
        (off[0].1.clone(), off[1].1.clone()),
        (json!(false), json!(false))
    );
}

#[test]
fn the_start_time_keys_are_the_four_the_daemon_reads_at_start() {
    let edits = start_time_edits(
        &ConnectionSettings::defaults(),
        &["quic://0.0.0.0:1".into()],
    );
    let paths: Vec<&str> = edits.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        [
            "listen.addresses",
            "nat.stunServers",
            "discovery.global",
            "relays"
        ]
    );
    assert_eq!(edits[0].1, json!(["quic://0.0.0.0:1"]));
}

#[tokio::test]
async fn a_restricted_friend_gets_exactly_the_two_overrides_once() {
    let (d, calls) = daemon(peers());
    let both = helping(true);
    assert!(reconcile_friend_grants(&d, &both).await.is_ok());
    let sets = sent(&calls, "v1.peer.set");
    assert_eq!(
        sets,
        [json!({"peer": "FRIEND-A", "overrides": {"canDiscover": true, "canRelay": true}})]
    );
}

#[tokio::test]
async fn an_already_granted_friend_makes_no_call() {
    let (d, calls) = daemon(json!([
        {"deviceId": "F", "overrides": {"canDiscover": true, "canRelay": true}}
    ]));
    assert!(reconcile_friend_grants(&d, &helping(true)).await.is_ok());
    assert!(sent(&calls, "v1.peer.set").is_empty());
}

#[tokio::test]
async fn turning_a_toggle_off_removes_the_overrides_and_only_where_they_exist() {
    for settings in [helping(false), ConnectionSettings::defaults()] {
        let (d, calls) = daemon(peers());
        assert!(reconcile_friend_grants(&d, &settings).await.is_ok());
        assert_eq!(
            sent(&calls, "v1.peer.set"),
            [json!({"peer": "FRIEND-B", "overrides": {"canDiscover": null, "canRelay": null}})]
        );
    }
}

#[tokio::test]
async fn no_grant_call_names_a_role_or_any_other_override() {
    for settings in [helping(true), helping(false)] {
        let (d, calls) = daemon(peers());
        assert!(reconcile_friend_grants(&d, &settings).await.is_ok());
        for params in sent(&calls, "v1.peer.set") {
            let keys: Vec<&String> = params["overrides"]
                .as_object()
                .map(|o| o.keys().collect())
                .unwrap_or_default();
            assert_eq!(keys, ["canDiscover", "canRelay"]);
            assert!(params.get("role").is_none());
            let top: Vec<&String> = params
                .as_object()
                .map(|o| o.keys().collect())
                .unwrap_or_default();
            assert_eq!(top, ["overrides", "peer"]);
        }
        assert_eq!(sent(&calls, "v1.peer.role").len(), 0);
    }
}
