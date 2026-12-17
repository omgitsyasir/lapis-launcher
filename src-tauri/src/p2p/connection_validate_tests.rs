use serde_json::Value;

use super::*;

/// Shared with the TypeScript validator in plan 02b: `{stun|discovery|relays: {valid, invalid}}`.
const FIXTURE: &str = include_str!("../../../scripts/tests/fixtures/connection-entries.json");

fn entries(kind: &str, which: &str) -> Vec<String> {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap_or_default();
    fixture[kind][which]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Settings with nothing but `entry` in the list for `kind`.
fn only(kind: &str, entry: &str) -> ConnectionSettings {
    let mut s = ConnectionSettings::defaults();
    s.stun_servers.clear();
    let one = vec![entry.to_owned()];
    match kind {
        "stun" => s.stun_servers = one,
        "discovery" => s.discovery_servers = one,
        _ => s.relays = one,
    }
    s
}

#[test]
fn every_valid_fixture_entry_passes_and_every_invalid_one_names_itself() {
    for kind in ["stun", "discovery", "relays"] {
        let (good, bad) = (entries(kind, "valid"), entries(kind, "invalid"));
        assert!(
            good.len() >= 6 && bad.len() >= 10,
            "{kind} fixture too small"
        );
        for entry in good {
            let checked = validate(&only(kind, &entry));
            assert!(checked.is_ok(), "{kind} {entry}: {checked:?}");
        }
        for entry in bad {
            let Err(e) = validate(&only(kind, &entry)) else {
                panic!("{kind} {entry} should be refused");
            };
            assert_eq!(e.code, "p2p.connection-invalid", "{entry}");
            assert!(
                e.message.contains(&masked(&entry)),
                "{entry}: {}",
                e.message
            );
        }
    }
}

#[test]
fn lists_are_trimmed_deduplicated_and_blanks_dropped() -> Result<(), EngineError> {
    let mut s = ConnectionSettings::defaults();
    s.stun_servers = [
        "  a.example.org:3478 ",
        "",
        "A.EXAMPLE.ORG:3478",
        "b.example.org:1",
    ]
    .map(str::to_owned)
    .to_vec();
    let clean = validate(&s)?;
    assert_eq!(
        clean.stun_servers,
        ["a.example.org:3478", "b.example.org:1"]
    );
    Ok(())
}

#[test]
fn a_list_is_capped_at_eight_and_an_entry_at_three_hundred_characters() {
    let mut s = ConnectionSettings::defaults();
    s.stun_servers = (0..9).map(|i| format!("s{i}.example.org:3478")).collect();
    assert!(validate(&s).is_err());
    s.stun_servers.truncate(8);
    assert!(validate(&s).is_ok());
    let long = format!("{}.example.org:3478", "a".repeat(300));
    assert!(validate(&only("stun", &long)).is_err());
}

#[test]
fn syncthing_hosts_and_subdomains_are_refused_for_discovery_and_relays() {
    for entry in [
        "https://discovery.syncthing.net/?id=X",
        "https://a.b.syncthing.net:8443/?id=X",
    ] {
        assert!(validate(&only("discovery", entry)).is_err(), "{entry}");
    }
    for entry in [
        "relay://relays.syncthing.net:22067/?id=X",
        "dynamic+https://relays.syncthing.net/endpoint",
    ] {
        assert!(validate(&only("relays", entry)).is_err(), "{entry}");
    }
    assert!(validate(&only("relays", "relay://notsyncthing.net:22067/?id=X")).is_ok());
}

#[test]
fn an_error_never_carries_a_token_value() {
    let entry = "relay://relay.example.net:22067/?token=hunter2-secret";
    let message = validate(&only("relays", entry)).err().map(|e| e.message);
    let message = message.unwrap_or_default();
    assert!(message.contains("token=..."), "{message}");
    assert!(!message.contains("hunter2"), "{message}");
    let long = format!(
        "relay://r.example.org:1/?id=X&token=topsecret&{}",
        "a".repeat(300)
    );
    let message = validate(&only("relays", &long)).err().map(|e| e.message);
    assert!(!message.unwrap_or_default().contains("topsecret"));
    assert_eq!(masked("a?id=1&token=zz&x=2"), "a?id=1&token=...&x=2");
    assert_eq!(
        masked("bad relay \"relay://h:22067/?token=s3cret\" refused"),
        "bad relay \"relay://h:22067/?token=...\" refused"
    );
    assert_eq!(masked("token=s3cret is wrong"), "token=... is wrong");
}

#[test]
fn the_relay_cap_is_zero_or_up_to_a_billion() {
    let mut s = ConnectionSettings::defaults();
    for ok in [0, 1, 1_000_000, 1_000_000_000] {
        s.relay_max_bytes_per_sec = ok;
        assert!(validate(&s).is_ok(), "{ok}");
    }
    s.relay_max_bytes_per_sec = 1_000_000_001;
    assert_eq!(
        validate(&s).err().map(|e| e.code),
        Some("p2p.connection-invalid")
    );
}
