use serde_json::json;

use super::*;

#[test]
fn a_missing_section_disables_updates() {
    let state = updater_state(None);
    assert!(!state.enabled);
    assert_eq!(state.reason, Some("Updates are not set up in this build."));
}

#[test]
fn a_missing_or_wrong_typed_key_disables_updates() {
    assert!(!updater_state(Some(&json!({}))).enabled);
    assert!(!updater_state(Some(&json!({ "pubkey": 5 }))).enabled);
}

#[test]
fn an_empty_key_disables_updates() {
    assert!(!updater_state(Some(&json!({ "pubkey": "  " }))).enabled);
}

#[test]
fn the_placeholder_disables_updates() {
    let section =
        json!({ "pubkey": "REPLACE_WITH_TAURI_UPDATER_PUBLIC_KEY see docs/RELEASING.md" });
    assert!(!updater_state(Some(&section)).enabled);
}

#[test]
fn a_real_looking_key_enables_updates() {
    let section = json!({ "pubkey": "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEFCQ0RFRjEyMzQ1Njc4OTAK" });
    let state = updater_state(Some(&section));
    assert!(state.enabled);
    assert_eq!(state.reason, None);
}
