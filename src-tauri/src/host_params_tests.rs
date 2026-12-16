use std::collections::HashMap;

use serde_json::json;

use super::{build, build_discord, providers_from, DISCORD_ID, REMOTE_STORE_ID};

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
    let params = all
        .get(REMOTE_STORE_ID)
        .cloned()
        .map(serde_json::Value::Object);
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
    let params = all
        .get(REMOTE_STORE_ID)
        .cloned()
        .map(serde_json::Value::Object);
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
fn discord_always_gets_the_visibility_and_the_application_id_only_when_built_in() {
    let none = build(lookup(&[]), false);
    let params = none.get(DISCORD_ID).cloned().map(serde_json::Value::Object);
    assert_eq!(params, Some(json!({"launcherVisible": false})));
    let empty = build(lookup(&[("LAPIS_DISCORD_APP_ID", "")]), true);
    let params = empty
        .get(DISCORD_ID)
        .cloned()
        .map(serde_json::Value::Object);
    assert_eq!(params, Some(json!({"launcherVisible": true})));
    let all = build(
        lookup(&[("LAPIS_DISCORD_APP_ID", "123456789012345678")]),
        true,
    );
    let params = all.get(DISCORD_ID).cloned().map(serde_json::Value::Object);
    assert_eq!(
        params,
        Some(json!({"launcherVisible": true, "applicationId": "123456789012345678"}))
    );
    assert!(!all.contains_key(REMOTE_STORE_ID));
}

#[test]
fn a_visibility_change_resends_the_whole_discord_params_alone() {
    let all = build_discord(
        lookup(&[("LAPIS_DISCORD_APP_ID", "123456789012345678")]),
        false,
    );
    assert_eq!(all.len(), 1);
    let params = all.get(DISCORD_ID).cloned().map(serde_json::Value::Object);
    assert_eq!(
        params,
        Some(json!({"launcherVisible": false, "applicationId": "123456789012345678"}))
    );
}
