use serde_json::json;

use super::*;

/// The schema `lapis-remote-store` 0.1.0-beta.2 ships.
pub fn store_schema() -> Value {
    serde_json::from_str(include_str!("store_schema.json")).unwrap()
}

fn place(backend: &str, built_in: bool) -> Place {
    let all = places(STORE, "Cloud", &store_schema(), |_| built_in);
    let wanted = |p: &Place| p.backend.as_deref() == Some(backend);
    all.into_iter().find(wanted).unwrap()
}

fn typed<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> String + 'a {
    |name| {
        let found = pairs.iter().find(|(n, _)| *n == name);
        found.map_or_else(String::new, |(_, v)| v.to_string())
    }
}

#[test]
fn the_store_offers_every_storage_of_its_schema() {
    let all = places(STORE, "Cloud", &store_schema(), |_| true);
    let names: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Google Drive",
            "OneDrive",
            "Dropbox",
            "WebDAV",
            "S3 storage",
            "Folder"
        ]
    );
    // Every field but the choice of storage is reachable from some form.
    for name in store_schema()["properties"].as_object().unwrap().keys() {
        let shown = all.iter().any(|p| p.fields.iter().any(|f| f.name == *name));
        assert!(shown || name == "backend", "{name}");
    }
}

#[test]
fn secrets_are_secret_fields() {
    let secret = |backend: &str, name: &str| {
        let place = place(backend, true);
        place.fields.iter().find(|f| f.name == name).unwrap().kind == Kind::Secret
    };
    assert!(secret("webdav", "password"));
    assert!(secret("s3", "secretAccessKey"));
    assert!(secret("gdrive", "clientSecret"));
}

#[test]
fn a_build_without_a_client_id_asks_for_one_up_front() {
    let own = |p: &Place| {
        p.fields
            .iter()
            .find(|f| f.name == "clientId")
            .cloned()
            .unwrap()
    };
    let ready = own(&place("gdrive", true));
    assert!(ready.rare && !ready.required);
    let bare = place("gdrive", false);
    assert!(!own(&bare).rare && own(&bare).required);
    assert_eq!(bare.fields[0].name, "clientId");
    assert!(config(&bare, typed(&[]), None).is_err());
    let made = config(&bare, typed(&[("clientId", " me ")]), None).unwrap();
    assert_eq!(made, json!({"backend": "gdrive", "clientId": "me"}));
}

#[test]
fn a_config_has_what_was_typed_and_nothing_empty() {
    let s3 = place("s3", true);
    let some = [
        ("bucket", "b"),
        ("region", "auto"),
        ("accessKeyId", "id"),
        ("secretAccessKey", " spaced "),
        ("virtualHostStyle", "true"),
    ];
    let made = config(&s3, typed(&some), None).unwrap();
    assert_eq!(
        made,
        json!({"backend": "s3", "bucket": "b", "region": "auto", "accessKeyId": "id",
               "secretAccessKey": " spaced ", "virtualHostStyle": true})
    );
    let missing = config(&s3, typed(&some[..2]), None).unwrap_err();
    assert!(missing.contains("Access key ID"));
}

#[test]
fn changing_a_remote_keeps_its_secret_and_unknown_settings() {
    let dav = place("webdav", true);
    let before = json!({"backend": "webdav", "endpoint": "https://a", "username": "u",
                        "root": "/x", "future": 7});
    let secrets = ["/password".to_string()];
    let held = Held {
        config: &before,
        secrets: &secrets,
    };
    let now = [("endpoint", "https://b"), ("username", "u")];
    let made = config(&dav, typed(&now), Some(held)).unwrap();
    assert_eq!(
        made,
        json!({"backend": "webdav", "endpoint": "https://b", "username": "u", "future": 7})
    );
    // Without a stored password one has to be typed.
    let bare = Held {
        config: &before,
        secrets: &[],
    };
    assert!(config(&dav, typed(&now), Some(bare)).is_err());
}

#[test]
fn another_extension_gets_a_form_from_its_schema() {
    let schema = json!({"type": "object", "required": ["url"], "properties": {
        "port": {"type": "integer", "default": 80},
        "token": {"type": "string", "format": "secret"},
        "url": {"type": "string", "title": "Address"}}});
    let all = places("lapis-remote-server", "Lapis Server", &schema, |_| false);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].fields[0].title, "Address");
    let made = config(
        &all[0],
        typed(&[("url", "https://x"), ("port", "81")]),
        None,
    )
    .unwrap();
    assert_eq!(made, json!({"url": "https://x", "port": 81}));
    assert!(config(&all[0], typed(&[("url", "x"), ("port", "many")]), None).is_err());
}
