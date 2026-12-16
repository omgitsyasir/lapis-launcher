use std::error::Error;

use super::*;
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn Error>>;

const SESSION: Session = Session {
    started_at: 100,
    expires_at: 200,
};

#[test]
fn a_session_is_taken_once_and_only_before_it_expires() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    store.add_session("s1", SESSION, 100)?;
    store.add_session("s2", SESSION, 100)?;
    assert!(store.take_session("s1", 150)?);
    assert!(!store.take_session("s1", 150)?, "taken sessions are gone");
    assert!(!store.take_session("s2", 200)?, "expired at its expiry");
    assert!(!store.take_session("never", 150)?);
    Ok(())
}

#[test]
fn expired_sessions_are_dropped_on_read_and_the_rest_survive() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    store.add_session("old", SESSION, 100)?;
    store.add_session(
        "new",
        Session {
            started_at: 250,
            expires_at: 900,
        },
        250,
    )?;
    let data = store.read(300);
    assert_eq!(data.sessions.keys().collect::<Vec<_>>(), ["new"]);
    // The write at 250 already dropped the expired one from the file itself.
    assert_eq!(store.read(0).sessions.len(), 1);
    Ok(())
}

#[test]
fn unfinished_devices_are_listed_once_and_removed_by_id() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    store.add_unfinished("DEV-1", 0)?;
    store.add_unfinished("DEV-1", 0)?;
    assert_eq!(store.read(0).unfinished, ["DEV-1"]);
    assert!(!store.remove_unfinished("DEV-2", 0)?);
    assert!(store.remove_unfinished("DEV-1", 0)?);
    assert!(store.read(0).unfinished.is_empty());
    Ok(())
}

#[test]
fn writes_go_through_a_rename_and_leave_only_the_file() -> Test {
    let scratch = Scratch::new()?;
    let store = DeviceStore::new(&scratch.0);
    store.add_session("s1", SESSION, 100)?;
    let dir = scratch.0.join("launcher").join("p2p");
    let names: Vec<_> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["device-pairing.json"]);
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("device-pairing.json"))?)?;
    assert_eq!(value["sessions"]["s1"]["expiresAt"], 200);
    std::fs::write(dir.join("device-pairing.json"), b"not json")?;
    assert_eq!(store.read(0), Data::default());
    Ok(())
}

#[test]
fn rfc3339_reads_what_the_daemon_writes() {
    assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(parse_rfc3339("2024-02-29T12:34:56Z"), Some(1_709_210_096));
    assert_eq!(
        parse_rfc3339("2024-02-29T12:34:56.789Z"),
        Some(1_709_210_096)
    );
    for bad in [
        "",
        "tomorrow",
        "2024-13-01T00:00:00Z",
        "2024-01-01T00:00:00+02:00",
    ] {
        assert_eq!(parse_rfc3339(bad), None, "{bad}");
    }
}
