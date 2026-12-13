use std::error::Error;

use lapis_engine::{CapabilityDto, ConflictDto, ExtensionKind, InstalledExtension};
use serde_json::json;

use super::*;
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn Error>>;

fn record(enabled: bool, approval: ApprovalState, problem: Option<&str>) -> InstalledExtension {
    InstalledExtension {
        id: EXTENSION_ID.to_owned(),
        version: "0.1.0".to_owned(),
        kind: ExtensionKind::Acquisition,
        display_name: "P2P".to_owned(),
        enabled,
        is_executable: true,
        folder: "f".to_owned(),
        source_key: "github".to_owned(),
        publisher_key: None,
        installed_at: Default::default(),
        provides: vec![CAPABILITY.to_owned()],
        permissions: Vec::new(),
        approval,
        problem: problem.map(str::to_owned),
    }
}

fn overview(record: InstalledExtension) -> ExtensionsOverview {
    ExtensionsOverview {
        extensions: vec![record],
        errors: Vec::new(),
        publishers: Vec::new(),
    }
}

fn capability(id: &str) -> CapabilityDto {
    CapabilityDto {
        extension_id: id.to_owned(),
        version: "0.1.0".to_owned(),
        folder: PathBuf::from("ext/lapis-p2p/0.1.0"),
        key: CAPABILITY.to_owned(),
        permissions: Vec::new(),
        entry_points: Vec::new(),
    }
}

fn registry(id: &str) -> RegistryDto {
    RegistryDto {
        acquisition: vec![capability(id)],
        ..RegistryDto::default()
    }
}

#[test]
fn the_daemon_runs_only_while_every_condition_holds() {
    let ok = overview(record(true, ApprovalState::Approved, None));
    let target = eligible(&ok, &registry(EXTENSION_ID));
    assert_eq!(target.map(|t| t.version), Some("0.1.0".to_owned()));

    let off = overview(record(false, ApprovalState::Approved, None));
    assert!(eligible(&off, &registry(EXTENSION_ID)).is_none());
    for approval in [
        ApprovalState::Needed,
        ApprovalState::Changed,
        ApprovalState::Refused,
        ApprovalState::NotRequired,
    ] {
        let o = overview(record(true, approval, None));
        assert!(
            eligible(&o, &registry(EXTENSION_ID)).is_none(),
            "{approval:?}"
        );
    }
    let problem = overview(record(true, ApprovalState::Approved, Some("broken")));
    assert!(eligible(&problem, &registry(EXTENSION_ID)).is_none());

    let mut no_cap = record(true, ApprovalState::Approved, None);
    no_cap.provides.clear();
    assert!(eligible(&overview(no_cap), &registry(EXTENSION_ID)).is_none());

    // Someone else holds the key, or the key is contested.
    assert!(eligible(&ok, &registry("other.ext")).is_none());
    assert!(eligible(&ok, &RegistryDto::default()).is_none());
    let mut contested = registry(EXTENSION_ID);
    contested.conflicts.push(ConflictDto {
        key: CAPABILITY.to_owned(),
        winner: EXTENSION_ID.to_owned(),
        ignored: "other.ext".to_owned(),
    });
    assert!(eligible(&ok, &contested).is_none());
}

fn package(
    entries: serde_json::Value,
    daemon: &[u8],
    listed: &[u8],
) -> Result<Scratch, Box<dyn Error>> {
    let scratch = Scratch::new()?;
    std::fs::create_dir_all(scratch.0.join("bin"))?;
    let entry = daemon_entry();
    std::fs::write(scratch.0.join(entry), daemon)?;
    let manifest = json!({
        "entryPoints": entries,
        "files": [{"path": entry, "size": listed.len(), "blake3": lapis_fs::hash_bytes(listed)}],
    });
    std::fs::write(scratch.0.join("lapis-extension.json"), manifest.to_string())?;
    Ok(scratch)
}

#[test]
fn a_matching_package_passes() -> Test {
    let entries = json!(["bin/lapis-p2p-acquire", daemon_entry()]);
    let scratch = package(entries, b"daemon", b"daemon")?;
    let file = check_manifest(&scratch.0)?;
    assert_eq!(file.size, 6);
    verify_daemon_file(&file)?;
    Ok(())
}

#[test]
fn the_wrong_entry_point_is_refused() -> Test {
    let wrong = json!(["bin/lapis-p2p-acquire", "bin/other"]);
    let scratch = package(wrong, b"daemon", b"daemon")?;
    assert!(check_manifest(&scratch.0).is_err());
    let one = json!([daemon_entry()]);
    let scratch = package(one, b"daemon", b"daemon")?;
    assert!(check_manifest(&scratch.0).is_err());
    let empty = Scratch::new()?;
    assert!(check_manifest(&empty.0).is_err());
    Ok(())
}

#[test]
fn a_file_without_a_manifest_entry_is_refused() -> Test {
    let scratch = Scratch::new()?;
    let manifest = json!({"entryPoints": ["a", daemon_entry()], "files": []});
    std::fs::write(scratch.0.join("lapis-extension.json"), manifest.to_string())?;
    assert!(check_manifest(&scratch.0).is_err());
    Ok(())
}

#[test]
fn a_changed_size_or_hash_is_refused() -> Test {
    let entries = json!(["a", daemon_entry()]);
    let same_size = package(entries.clone(), b"daemoX", b"daemon")?;
    let file = check_manifest(&same_size.0)?;
    assert!(verify_daemon_file(&file).is_err());
    let other_size = package(entries, b"longer daemon", b"daemon")?;
    let file = check_manifest(&other_size.0)?;
    assert!(verify_daemon_file(&file).is_err());
    Ok(())
}

fn report(version: &str, tier: &str, api: &str, features: &[&str]) -> serde_json::Value {
    let features: Vec<_> = features.iter().map(|n| json!({"name": n})).collect();
    json!({"version": version, "tier": tier, "protocols": {"controlApi": api}, "features": features})
}

const NEEDED: [&str; 4] = ["transfer", "transfer.multisource", "pairing", "roles"];

#[test]
fn capabilities_accept_the_pinned_daemon_and_reject_the_rest() {
    assert!(check_capabilities(&report("v0.1.0", "standard", "v1", &NEEDED)).is_ok());
    assert!(check_capabilities(&report("0.1.7", "standard", "v1", &NEEDED)).is_ok());
    assert!(check_capabilities(&report("v0.2.0", "standard", "v1", &NEEDED)).is_err());
    assert!(check_capabilities(&report("v1.1.0", "standard", "v1", &NEEDED)).is_err());
    assert!(check_capabilities(&report("junk", "standard", "v1", &NEEDED)).is_err());
    assert!(check_capabilities(&report("v0.1.0", "core", "v1", &NEEDED)).is_err());
    assert!(check_capabilities(&report("v0.1.0", "standard", "v2", &NEEDED)).is_err());
    for missing in 0..NEEDED.len() {
        let mut features = NEEDED.to_vec();
        features.remove(missing);
        assert!(check_capabilities(&report("v0.1.0", "standard", "v1", &features)).is_err());
    }
    assert!(check_capabilities(&json!({})).is_err());
}

#[cfg(unix)]
#[test]
fn a_long_home_is_reached_through_a_link_in_the_runtime_dir() -> Test {
    let scratch = Scratch::new()?;
    let short = scratch.0.join("p2p");
    assert_eq!(socket_home(&short, None)?, short);
    let long = scratch.0.join("x".repeat(120)).join("p2p");
    std::fs::create_dir_all(&long)?;
    assert_eq!(
        socket_home(&long, None).err().map(|e| e.0),
        Some("data folder path too long".to_owned())
    );
    let runtime = scratch.0.join("run");
    let link = socket_home(&long, Some(&runtime))?;
    assert_eq!(std::fs::read_link(&link)?, long);
    assert_eq!(socket_home(&long, Some(&runtime))?, link);
    Ok(())
}
