use std::path::PathBuf;

use lapis_engine::CapabilityDto;

use super::*;

fn cap(key: &str) -> CapabilityDto {
    CapabilityDto {
        extension_id: "ext".to_owned(),
        version: "1.0.0".to_owned(),
        folder: PathBuf::new(),
        key: key.to_owned(),
        permissions: Vec::new(),
        entry_points: Vec::new(),
        role: None,
        emulates: None,
        prepare: None,
        prepare_optional: None,
    }
}

fn registry(keys: &[&str]) -> RegistryDto {
    RegistryDto {
        metadata: keys.iter().map(|k| cap(k)).collect(),
        ..Default::default()
    }
}

#[test]
fn namespace_strips_the_metadata_prefix_only() {
    assert_eq!(namespace_of("metadata:steam"), Some("steam"));
    assert_eq!(namespace_of("metadata:"), None);
    assert_eq!(namespace_of("overlay:steam-emulator"), None);
}

#[test]
fn empty_registry_has_no_provider() {
    let empty = registry(&[]);
    assert_eq!(
        resolve(&empty, None).err().map(|e| e.code),
        Some("metadata.noProvider")
    );
    assert_eq!(
        resolve(&empty, Some("steam")).err().map(|e| e.code),
        Some("metadata.noProvider")
    );
}

#[test]
fn one_provider_is_the_default() {
    assert_eq!(
        resolve(&registry(&["metadata:gog"]), None).ok().as_deref(),
        Some("gog")
    );
}

#[test]
fn first_provider_wins_without_a_request() {
    let reg = registry(&["metadata:igdb", "metadata:steam"]);
    assert_eq!(resolve(&reg, None).ok().as_deref(), Some("igdb"));
}

#[test]
fn requested_provider_is_used_when_listed() {
    let reg = registry(&["metadata:igdb", "metadata:steam"]);
    assert_eq!(resolve(&reg, Some("steam")).ok().as_deref(), Some("steam"));
}

#[test]
fn requested_provider_that_is_absent_is_an_error() {
    let reg = registry(&["metadata:igdb"]);
    assert_eq!(
        resolve(&reg, Some("steam")).err().map(|e| e.code),
        Some("metadata.noProvider")
    );
}

#[test]
fn non_metadata_keys_are_ignored() {
    let reg = registry(&["overlay:x", "metadata:", "metadata:gog"]);
    assert_eq!(resolve(&reg, None).ok().as_deref(), Some("gog"));
}
