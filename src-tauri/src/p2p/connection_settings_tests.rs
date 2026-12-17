use std::error::Error;

use super::*;
use crate::p2p::baseline::settings_path;
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn Error>>;

#[test]
fn the_defaults_are_the_documented_ones() {
    let d = ConnectionSettings::defaults();
    assert_eq!(
        d.stun_servers,
        [
            "stun.cloudflare.com:3478",
            "stun.l.google.com:19302",
            "global.stun.twilio.com:3478"
        ]
    );
    assert!(d.ipv6);
    assert!(!d.help_devices && !d.help_friends);
    assert_eq!(d.relay_max_bytes_per_sec, 1_000_000);
    assert!(d.discovery_servers.is_empty() && d.relays.is_empty());
}

#[test]
fn a_missing_empty_or_garbage_file_loads_as_the_defaults() -> Test {
    let scratch = Scratch::new()?;
    let path = connection_path(&scratch.0);
    assert_eq!(load(&path), ConnectionSettings::defaults());
    std::fs::create_dir_all(path.parent().ok_or("no parent")?)?;
    for text in ["", "not json", "[1,2]", r#"{"ipv6":"maybe"}"#] {
        std::fs::write(&path, text)?;
        assert_eq!(load(&path), ConnectionSettings::defaults(), "{text}");
    }
    std::fs::write(&path, r#"{"v":1}"#)?;
    assert_eq!(load(&path), ConnectionSettings::defaults());
    Ok(())
}

#[test]
fn an_emptied_stun_list_stays_empty_and_a_missing_one_means_defaults() -> Test {
    let scratch = Scratch::new()?;
    let path = connection_path(&scratch.0);
    std::fs::create_dir_all(path.parent().ok_or("no parent")?)?;
    std::fs::write(&path, r#"{"v":1,"stunServers":[],"helpDevices":true}"#)?;
    let loaded = load(&path);
    assert!(loaded.stun_servers.is_empty());
    assert!(loaded.help_devices && loaded.ipv6);
    std::fs::write(&path, r#"{"v":1,"helpDevices":true}"#)?;
    assert_eq!(load(&path).stun_servers.len(), 3);
    Ok(())
}

#[test]
fn a_save_round_trips_and_leaves_the_device_name_file_alone() -> Test {
    let scratch = Scratch::new()?;
    let path = connection_path(&scratch.0);
    let names = settings_path(&scratch.0);
    let mut settings = ConnectionSettings::defaults();
    settings.stun_servers.clear();
    settings.help_devices = true;
    settings.relays = vec!["dynamic+https://relays.example.org/endpoint".to_owned()];
    save(&path, &settings)?;
    assert_eq!(load(&path), settings);
    let stored: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    assert_eq!(stored["v"], 1);
    assert_eq!(stored["stunServers"], serde_json::json!([]));
    assert!(!names.exists(), "p2p-settings.json is never written here");
    Ok(())
}

#[test]
fn friends_are_helped_only_while_devices_are() {
    let mut s = ConnectionSettings::defaults();
    s.help_friends = true;
    assert!(!s.effective_help_friends());
    s.help_devices = true;
    assert!(s.effective_help_friends());
    s.help_friends = false;
    assert!(!s.effective_help_friends());
}
