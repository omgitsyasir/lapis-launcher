use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::{
    DISCORD_APP_ID_KEY, DISCORD_ID, REMOTE_STORE_ID, build, build_discord,
    build_discord_with_override, build_with_discord_override, env_or_build_with,
    extract_discord_override, providers_from, resolve_discord_app_id, validate_discord_app_id,
};

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    move |name| map.get(name).cloned()
}

#[test]
fn an_empty_environment_sends_only_the_visibility() {
    let only_discord = |all: super::HostParams| all.keys().cloned().collect::<Vec<_>>();
    assert_eq!(only_discord(build(lookup(&[]), true)), [DISCORD_ID]);
    let blank = lookup(&[
        ("LAPIS_OAUTH_GDRIVE_CLIENT_ID", ""),
        ("LAPIS_OAUTH_GDRIVE_CLIENT_SECRET", "s"),
    ]);
    assert_eq!(only_discord(build(blank, true)), [DISCORD_ID]);
}

#[test]
fn an_id_without_a_secret_lists_only_the_id() {
    let all = build(lookup(&[("LAPIS_OAUTH_DROPBOX_CLIENT_ID", "d-id")]), true);
    let params = all.get(REMOTE_STORE_ID).cloned().map(Value::Object);
    assert_eq!(
        params,
        Some(json!({"oauthClients": {"dropbox": {"clientId": "d-id"}}}))
    );
}

#[test]
fn all_three_providers_are_listed_with_their_secrets() {
    let all = build(
        lookup(&[
            ("LAPIS_OAUTH_GDRIVE_CLIENT_ID", "g"),
            ("LAPIS_OAUTH_GDRIVE_CLIENT_SECRET", "gs"),
            ("LAPIS_OAUTH_ONEDRIVE_CLIENT_ID", "o"),
            ("LAPIS_OAUTH_DROPBOX_CLIENT_ID", "d"),
            ("LAPIS_OAUTH_DROPBOX_CLIENT_SECRET", "ds"),
        ]),
        true,
    );
    let params = all.get(REMOTE_STORE_ID).cloned().map(Value::Object);
    assert_eq!(
        params,
        Some(json!({"oauthClients": {
            "gdrive": {"clientId": "g", "clientSecret": "gs"},
            "onedrive": {"clientId": "o"},
            "dropbox": {"clientId": "d", "clientSecret": "ds"},
        }}))
    );
    assert_eq!(all.len(), 2);
}

#[test]
fn providers_are_booleans_of_the_non_empty_ids() {
    let found = providers_from(lookup(&[
        ("LAPIS_OAUTH_GDRIVE_CLIENT_ID", "g"),
        ("LAPIS_OAUTH_ONEDRIVE_CLIENT_ID", ""),
        ("LAPIS_OAUTH_DROPBOX_CLIENT_SECRET", "only-secret"),
    ]));
    assert!(found.gdrive && !found.onedrive && !found.dropbox);
}

#[test]
fn discord_app_id_priority_is_override_then_runtime_then_compile_time() {
    let runtime = lookup(&[("LAPIS_DISCORD_APP_ID", " 222222222222222222 ")]);
    let compile = lookup(&[("LAPIS_DISCORD_APP_ID", "111111111111111111")]);
    let env_lookup = |name: &str| env_or_build_with(name, &runtime, &compile);

    // (a) override wins over runtime and compile-time
    assert_eq!(
        resolve_discord_app_id(Some(" 333333333333333333 "), env_lookup).as_deref(),
        Some("333333333333333333")
    );
    // (b) empty override falls back to runtime over compile-time
    assert_eq!(
        resolve_discord_app_id(Some("   "), env_lookup).as_deref(),
        Some("222222222222222222")
    );
    // (c) empty runtime falls back to compile-time
    let blank_runtime = lookup(&[("LAPIS_DISCORD_APP_ID", "")]);
    let fallback_lookup = |name: &str| env_or_build_with(name, &blank_runtime, &compile);
    assert_eq!(
        resolve_discord_app_id(None, fallback_lookup).as_deref(),
        Some("111111111111111111")
    );
}

#[test]
fn build_with_override_applies_custom_discord_id_and_preserves_oauth() {
    let all = build_with_discord_override(
        lookup(&[
            ("LAPIS_DISCORD_APP_ID", "111111111111111111"),
            ("LAPIS_OAUTH_GDRIVE_CLIENT_ID", "g-id"),
        ]),
        Some("999999999999999999"),
        true,
    );
    assert_eq!(
        all.get(DISCORD_ID).cloned().map(Value::Object),
        Some(json!({"launcherVisible": true, "applicationId": "999999999999999999"}))
    );
    assert!(all.contains_key(REMOTE_STORE_ID));

    let discord_only = build_discord_with_override(
        lookup(&[("LAPIS_DISCORD_APP_ID", "111111111111111111")]),
        Some("888888888888888888"),
        false,
    );
    assert_eq!(
        discord_only.get(DISCORD_ID).cloned().map(Value::Object),
        Some(json!({"launcherVisible": false, "applicationId": "888888888888888888"}))
    );
}

#[test]
fn visibility_change_resends_discord_params_alone() {
    let all = build_discord(
        lookup(&[("LAPIS_DISCORD_APP_ID", "123456789012345678")]),
        false,
    );
    assert_eq!(all.len(), 1);
    assert_eq!(
        all.get(DISCORD_ID).cloned().map(Value::Object),
        Some(json!({"launcherVisible": false, "applicationId": "123456789012345678"}))
    );
}

#[test]
fn validate_and_extract_discord_app_id() {
    assert_eq!(validate_discord_app_id(None).ok(), Some(None));
    assert_eq!(validate_discord_app_id(Some("   ")).ok(), Some(None));
    assert_eq!(
        validate_discord_app_id(Some(" 123456789012345 ")).ok(),
        Some(Some("123456789012345".to_owned()))
    );
    assert_eq!(
        validate_discord_app_id(Some("123456789012345678901234")).ok(),
        Some(Some("123456789012345678901234".to_owned()))
    );
    for invalid in [
        "12345678901234",
        "1234567890123456789012345",
        "12345abcde12345",
    ] {
        let err = validate_discord_app_id(Some(invalid)).err();
        assert_eq!(
            err.map(|e| e.code),
            Some("discord.invalidAppId"),
            "{invalid}"
        );
    }

    let mut settings = Map::new();
    settings.insert(
        DISCORD_APP_ID_KEY.to_owned(),
        json!("  123456789012345678 "),
    );
    assert_eq!(
        extract_discord_override(&settings).as_deref(),
        Some("123456789012345678")
    );
    settings.insert(DISCORD_APP_ID_KEY.to_owned(), json!("   "));
    assert_eq!(extract_discord_override(&settings), None);
    settings.insert(DISCORD_APP_ID_KEY.to_owned(), json!(12345));
    assert_eq!(extract_discord_override(&settings), None);
}
