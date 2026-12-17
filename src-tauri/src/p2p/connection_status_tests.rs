use serde_json::json;

use super::*;
use crate::p2p::connection_ipv6::Ipv6Unavailable;

fn fixture() -> Value {
    json!({
        "listen": ["quic://0.0.0.0:31337", "tcp://0.0.0.0:31337", "quic://[::]:31337", "tcp://[::]:31337"],
        "externalAddresses": ["203.0.113.7:31337"],
        "natMappings": [{"method": "upnp", "protocol": "udp", "internal": "192.168.1.20:31337",
            "external": "203.0.113.7:31337"}],
        "globalDiscovery": [{"url": "https://d.example.net/?id=X", "announce": true, "lookup": true}],
        "lanDiscovery": true,
        "somethingNew": {"ignored": 1}
    })
}

fn probed() -> Ipv6Runtime {
    Ipv6Runtime::Probed(
        "2001:db8::1"
            .parse()
            .unwrap_or(std::net::Ipv6Addr::UNSPECIFIED),
    )
}

#[test]
fn a_full_status_maps_and_ipv6_is_listening() {
    let s = ConnectionSettings::defaults();
    let m = map_status(Some(&fixture()), &s, probed(), None);
    assert!(m.running && m.lan_discovery);
    assert_eq!(m.listen.len(), 4);
    assert_eq!(m.external_addresses, ["203.0.113.7:31337"]);
    assert_eq!(m.nat_mappings[0].method, "upnp");
    assert_eq!(m.nat_mappings[0].expires_at, None);
    assert_eq!(m.global_discovery[0].url, "https://d.example.net/?id=X");
    assert_eq!(m.ipv6.state, "listening");
    assert_eq!(m.ipv6.address.as_deref(), Some("2001:db8::1"));
    assert!(m.listen_errors.is_empty());
    assert!(!m.restart_needed);
}

#[test]
fn without_v6_listeners_the_runtime_reason_shows() {
    let mut status = fixture();
    status["listen"] = json!(["quic://0.0.0.0:31337", "tcp://0.0.0.0:31337"]);
    let s = ConnectionSettings::defaults();
    let m = map_status(
        Some(&status),
        &s,
        Ipv6Runtime::Unavailable(Ipv6Unavailable::NoAddress),
        None,
    );
    assert_eq!(
        (m.ipv6.state, m.ipv6.reason),
        ("unavailable", Some("no-address"))
    );
    let mut off = s;
    off.ipv6 = false;
    let m = map_status(Some(&status), &off, Ipv6Runtime::Off, None);
    assert_eq!((m.ipv6.state, m.ipv6.setting), ("off", false));
}

#[test]
fn a_status_missing_every_optional_field_still_maps() {
    let s = ConnectionSettings::defaults();
    let m = map_status(Some(&json!({})), &s, Ipv6Runtime::Off, None);
    assert!(m.running && m.listen.is_empty() && m.relay.is_none());
    assert!(m.nat_mappings.is_empty() && m.global_discovery.is_empty());
    assert!(m.listen_errors.is_empty());
    let m = map_status(Some(&json!("odd")), &s, Ipv6Runtime::Off, None);
    assert!(m.running);
}

#[test]
fn a_stopped_daemon_is_not_running_and_never_needs_a_restart() {
    let mut s = ConnectionSettings::defaults();
    let applied = StartSignature::from_settings(&s, Vec::new());
    s.stun_servers.clear();
    let m = map_status(None, &s, Ipv6Runtime::Off, Some(&applied));
    assert!(!m.running && m.listen.is_empty() && !m.restart_needed);
    assert!(!m.helping.devices);
}

#[test]
fn a_different_saved_list_needs_a_restart_only_while_running() {
    let mut s = ConnectionSettings::defaults();
    let applied = StartSignature::from_settings(&s, Vec::new());
    let now = map_status(Some(&fixture()), &s, probed(), Some(&applied));
    assert!(!now.restart_needed, "right after a start");
    s.stun_servers = vec!["stun.example.org:3478".to_owned()];
    let later = map_status(Some(&fixture()), &s, probed(), Some(&applied));
    assert!(later.restart_needed);
}

#[test]
fn helping_friends_needs_both_toggles() {
    let mut s = ConnectionSettings::defaults();
    s.help_friends = true;
    let m = map_status(None, &s, Ipv6Runtime::Off, None);
    assert_eq!((m.helping.devices, m.helping.friends), (false, false));
    s.help_devices = true;
    let m = map_status(None, &s, Ipv6Runtime::Off, None);
    assert_eq!((m.helping.devices, m.helping.friends), (true, true));
}
