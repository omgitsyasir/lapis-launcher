use std::collections::HashMap;

use serde_json::json;

use super::{build, providers_from, REMOTE_STORE_ID};

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    move |name| map.get(name).cloned()
}

#[test]
fn an_empty_environment_sends_nothing() {
    assert!(build(lookup(&[])).is_empty());
    let blank = lookup(&[
        ("LAPIS_OAUTH_GDRIVE_CLIENT_ID", ""),
        ("LAPIS_OAUTH_GDRIVE_CLIENT_SECRET", "s"),
    ]);
    assert!(build(blank).is_empty());
}

#[test]
fn an_id_without_a_secret_lists_only_the_id() {
    let all = build(lookup(&[("LAPIS_OAUTH_DROPBOX_CLIENT_ID", "d-id")]));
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
    let all = build(lookup(&[
        ("LAPIS_OAUTH_GDRIVE_CLIENT_ID", "g"),
        ("LAPIS_OAUTH_GDRIVE_CLIENT_SECRET", "gs"),
        ("LAPIS_OAUTH_ONEDRIVE_CLIENT_ID", "o"),
        ("LAPIS_OAUTH_DROPBOX_CLIENT_ID", "d"),
        ("LAPIS_OAUTH_DROPBOX_CLIENT_SECRET", "ds"),
    ]));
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
    assert_eq!(all.len(), 1);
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
