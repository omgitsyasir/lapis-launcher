use std::error::Error;
use std::sync::{Arc, Mutex};

use lapis_engine::{EngineConfig, LapisEngine};

use super::*;
use crate::p2p::host::Options;
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn Error>>;

async fn host(scratch: &Scratch) -> Result<(P2pHost, Arc<Mutex<Vec<P2pEvent>>>), Box<dyn Error>> {
    let data = scratch.0.join("data");
    let (engine, _) = LapisEngine::open(EngineConfig::new(data.clone())).await?;
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&events);
    let emit = Arc::new(move |event: P2pEvent| {
        if let Ok(mut all) = sink.lock() {
            all.push(event);
        }
    });
    Ok((
        P2pHost::start(engine, data, Options::default(), emit),
        events,
    ))
}

fn changed(events: &Arc<Mutex<Vec<P2pEvent>>>) -> usize {
    let all = events.lock().map(|e| e.clone()).unwrap_or_default();
    all.iter()
        .filter(|e| **e == P2pEvent::ConnectionChanged)
        .count()
}

#[tokio::test]
async fn an_invalid_entry_is_refused_and_nothing_is_saved() -> Test {
    let scratch = Scratch::new()?;
    let (host, events) = host(&scratch).await?;
    let mut bad = ConnectionSettings::defaults();
    bad.stun_servers = vec!["no-port.example.org".to_owned()];
    let refused = host.set_connection_settings(bad).await.err();
    assert_eq!(refused.map(|e| e.code), Some("p2p.connection-invalid"));
    assert!(!connection_path(&host.paths.data_dir).exists());
    assert_eq!(changed(&events), 0);
    Ok(())
}

#[tokio::test]
async fn a_valid_save_while_stopped_saves_emits_and_needs_no_restart() -> Test {
    let scratch = Scratch::new()?;
    let (host, events) = host(&scratch).await?;
    let mut s = ConnectionSettings::defaults();
    s.help_devices = true;
    s.stun_servers = vec!["  stun.example.org:3478 ".to_owned()];
    let saved = host.set_connection_settings(s).await?;
    assert!(!saved.restart_needed);
    assert_eq!(saved.settings.stun_servers, ["stun.example.org:3478"]);
    assert_eq!(host.connection_settings().settings, saved.settings);
    assert_eq!(
        host.connection_settings().defaults,
        ConnectionSettings::defaults()
    );
    assert_eq!(changed(&events), 1);
    Ok(())
}

#[tokio::test]
async fn the_status_of_a_stopped_daemon_is_running_false_without_an_error() -> Test {
    let scratch = Scratch::new()?;
    let (host, _) = host(&scratch).await?;
    let status = host.connection_status().await;
    assert!(!status.running && !status.restart_needed && status.listen.is_empty());
    Ok(())
}

#[test]
fn the_baseline_gains_the_live_keys_and_the_base_calls_are_unchanged() {
    let dir = Path::new("inbox");
    let base = config_calls(dir, "PC", &[]);
    let off = baseline_calls(dir, "PC", &[], &ConnectionSettings::defaults());
    assert_eq!(&off[..base.len()], &base[..]);
    let mut on = ConnectionSettings::defaults();
    on.help_devices = true;
    let calls = baseline_calls(dir, "PC", &[], &on);
    let find = |p: &str| calls.iter().find(|(k, _)| k == p).map(|(_, v)| v.clone());
    assert_eq!(find("discoveryServer.enabled"), Some(json!(true)));
    assert_eq!(find("relayServer.enabled"), Some(json!(true)));
    assert_eq!(find("relayServer.maxBytesPerSec"), Some(json!(1_000_000)));
    assert_eq!(
        config_calls(dir, "PC", &[]),
        base,
        "the base output does not change"
    );
}

#[test]
fn a_hand_edited_invalid_file_falls_back_to_the_defaults_at_start() -> Test {
    let scratch = Scratch::new()?;
    let path = connection_path(&scratch.0);
    std::fs::create_dir_all(path.parent().ok_or("no parent")?)?;
    std::fs::write(&path, r#"{"relays":["https://not-a-relay"]}"#)?;
    assert_eq!(start_settings(&scratch.0), ConnectionSettings::defaults());
    Ok(())
}

#[test]
fn a_refused_v6_start_drops_the_v6_listeners_from_what_is_applied() {
    let runtime = ConnectionRuntime::default();
    let s = ConnectionSettings::defaults();
    runtime.set_ipv6(Ipv6Runtime::Off);
    let plan = StartPlan {
        ipv6_listeners: true,
        port: Some(1),
        signature: StartSignature::from_settings(&s, listen_addresses(1, true)),
        warnings: Vec::new(),
        ipv6: Ipv6Runtime::Off,
    };
    runtime.record(&plan);
    runtime.refused_ipv6();
    assert_eq!(runtime.applied().map(|a| a.listen.len()), Some(2));
    assert_eq!(
        runtime.ipv6(),
        Ipv6Runtime::Unavailable(Ipv6Unavailable::DaemonRefused)
    );
}
