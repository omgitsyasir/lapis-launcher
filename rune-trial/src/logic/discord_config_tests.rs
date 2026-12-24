use serde_json::json;

use super::*;
use crate::logic::discord_checks::validate_button;
use crate::logic::discord_write::apply;

#[test]
fn defaults_match_the_extension_schema() {
    let loaded = load(&json!({}));
    let form = loaded.form;
    assert!(form.enabled);
    assert_eq!(form.privacy, "full");
    assert_eq!(form.line1_preset, "status");
    assert_eq!(form.line2_preset, "none");
    assert_eq!(form.timer, "session");
    assert_eq!(form.large_image_text, "{title}");
    assert_eq!(form.small_image, "lapis");
    // The extension shows nothing while browsing until it is told to.
    assert!(!form.browsing);
    assert!(form.party);
    assert!(form.rules.is_empty());
    assert_eq!(form.buttons, vec![DiscordButton::preset("store")]);
}

#[test]
fn round_trip_preserves_unedited_keys_and_customized_buttons() {
    let original = json!({
        "rules": [{"kind": "tag", "value": "NSFW", "privacy": "off"}],
        "buttons": [{"kind": "store"}, {"kind": "custom", "label": "Wiki", "url": "https://example.com"}],
        "privacy": "gameOnly",
        "hideAdult": true,
        "idleHideMinutes": 30,
        "line1": {"preset": "custom", "template": "{title} - {status}"},
        "line2": {"preset": "playtime"},
        "achievementFlashSeconds": 10,
        "browsing": true
    });
    let loaded = load(&original);
    let mut form = loaded.form.clone();
    assert_eq!(form.privacy, "gameOnly");
    assert!(form.hide_adult);
    assert_eq!(form.idle_hide_minutes, Some(30));
    assert_eq!(form.line1_preset, "custom");
    assert_eq!(form.line1_template, "{title} - {status}");
    assert_eq!(form.line2_preset, "playtime");
    assert_eq!(form.achievement_flash_seconds, Some(10));
    assert!(form.browsing);
    assert_eq!(form.rules.len(), 1);
    assert_eq!(form.buttons.len(), 2);
    assert_eq!(
        loaded.original,
        original.as_object().cloned().unwrap_or_default()
    );

    form.hide_unfocused = true;
    let next = apply(&form, &loaded.original);
    assert_eq!(next["rules"], original["rules"]);
    assert_eq!(next["buttons"], original["buttons"]);
    assert_eq!(next["hideUnfocused"], true);
    assert_eq!(next["idleHideMinutes"], 30);

    let reloaded = load(&Value::Object(next));
    assert_eq!(reloaded.form, form);
}

#[test]
fn rules_and_buttons_validate_against_schema_limits() {
    assert_eq!(
        validate_rule("tag", "  NSFW ", "off").map(|r| r.value),
        Ok("NSFW".into())
    );
    assert!(validate_rule("genre", "RPG", "off").is_err());
    assert!(validate_rule("tag", "  ", "off").is_err());
    assert!(validate_rule("tag", &"a".repeat(129), "off").is_err());
    assert!(validate_rule("tag", "NSFW", "secret").is_err());

    assert_eq!(
        validate_button("store", "", "").map(|b| b.kind),
        Ok("store".into())
    );
    let custom = validate_button("custom", " My site ", " https://example.com/a ");
    assert_eq!(
        custom.map(|b| (b.label, b.url)),
        Ok(("My site".into(), "https://example.com/a".into()))
    );
    assert!(validate_button("custom", "", "https://example.com").is_err());
    assert!(validate_button("custom", "x".repeat(33).as_str(), "https://example.com").is_err());
    assert!(validate_button("custom", "Site", "http://example.com").is_err());
    assert!(validate_button("custom", "Site", "https://").is_err());
    assert!(
        validate_button(
            "custom",
            "Site",
            &format!("https://example.com/{}", "a".repeat(520))
        )
        .is_err()
    );
}

#[test]
fn empty_buttons_write_none_placeholder_and_bad_entries_are_skipped() {
    let loaded = load(&json!({
        "rules": [{"kind": "tag", "value": "", "privacy": "off"}, {"kind": "collection", "value": "Backlog", "privacy": "generic"}],
        "buttons": [{"kind": "store"}, {"kind": "pcgamingwiki"}, {"kind": "website"}, {"kind": "custom", "label": "x", "url": "http://bad"}]
    }));
    let mut form = loaded.form;
    assert_eq!(form.rules.len(), 1);
    assert_eq!(form.rules[0].value, "Backlog");
    assert_eq!(form.buttons.len(), 2);
    assert_eq!(form.buttons[1].kind, "pcgamingwiki");
    form.buttons.clear();
    let next = apply(&form, &loaded.original);
    assert_eq!(next["buttons"], json!([{"kind": "none"}]));

    let disabled = load(&json!({"buttons": [{"kind": "none"}]}));
    assert!(disabled.form.buttons.is_empty());
}

#[test]
fn invalid_values_fall_back_to_defaults() {
    let loaded = load(&json!({
        "privacy": "secret",
        "idleHideMinutes": 0,
        "line1": {"preset": "unknown"},
        "largeImageText": 42
    }));
    assert_eq!(loaded.form.privacy, "full");
    assert_eq!(loaded.form.idle_hide_minutes, None);
    assert_eq!(loaded.form.line1_preset, "status");
    assert_eq!(loaded.form.large_image_text, "{title}");
}

#[test]
fn saving_touches_only_what_changed() {
    let original = json!({
        "fromTheFuture": {"a": 1},
        "privacy": "aNewLevel",
        "line1": {"preset": "custom", "template": "{title}", "colour": "red"},
        "rules": [{"kind": "genre", "value": "RPG", "privacy": "off"}, {"kind": "tag", "value": "A", "privacy": "off"}],
        "buttons": [{"kind": "trailer"}, {"kind": "store"}],
    });
    let map = original.as_object().cloned().unwrap_or_default();
    let form = load(&original).form;
    assert_eq!(apply(&form, &map), map);

    let mut changed = form;
    changed.line1_template = "{status}".into();
    changed.rules.clear();
    changed.buttons.clear();
    let next = apply(&changed, &map);
    assert_eq!(next["privacy"], "aNewLevel");
    assert_eq!(next["fromTheFuture"], original["fromTheFuture"]);
    assert_eq!(
        next["line1"],
        json!({"preset": "custom", "template": "{status}", "colour": "red"})
    );
    assert_eq!(next["rules"], json!([original["rules"][0]]));
    assert_eq!(next["buttons"], json!([{"kind": "trailer"}]));
    assert!(!next.contains_key("timer"));
}

#[test]
fn numbers_and_texts_read_as_the_extension_reads_them() {
    let form = load(&json!({
        "idleHideMinutes": 9000,
        "achievementFlashSeconds": 900,
        "largeImageText": "x".repeat(513),
    }))
    .form;
    assert_eq!(form.idle_hide_minutes, Some(MAX_IDLE_MINUTES));
    assert_eq!(form.achievement_flash_seconds, Some(MAX_FLASH_SECONDS));
    assert_eq!(form.large_image_text, "{title}");
}
