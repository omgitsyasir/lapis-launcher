//! Pure form model and JSON mapping for the `lapis-discord` extension config.
//!
//! The form edits the common Rich Presence options, privacy rules, and link buttons; every
//! other key already stored in the extension config (`steamFields`, `steamKeys`, ...) is
//! preserved when saving.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

pub(crate) const MAX_RULES: usize = 64;
pub(crate) const MAX_RULE_VALUE: usize = 128;
pub(crate) const MAX_BUTTONS: usize = 2;
pub(crate) const MAX_BUTTON_LABEL: usize = 32;
pub(crate) const MAX_URL_BYTES: usize = 512;

/// One global privacy rule stored in the `rules` array.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DiscordRule {
    pub kind: String,
    pub value: String,
    pub privacy: String,
}

/// One card button stored in the `buttons` array (`none` placeholders are not kept in the form).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DiscordButton {
    pub kind: String,
    pub label: String,
    pub url: String,
}

impl DiscordButton {
    pub(crate) fn preset(kind: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            label: String::new(),
            url: String::new(),
        }
    }
}

/// Editable Discord Rich Presence defaults (the extension config layer).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DiscordForm {
    pub enabled: bool,
    pub privacy: String,
    pub browsing: bool,
    pub hide_adult: bool,
    pub hide_unfocused: bool,
    pub idle_hide_minutes: Option<u32>,
    pub member_list: String,
    pub line1_preset: String,
    pub line1_template: String,
    pub line2_preset: String,
    pub line2_template: String,
    pub timer: String,
    pub large_image: String,
    pub large_image_text: String,
    pub small_image: String,
    pub small_image_text: String,
    pub clickable: String,
    pub name: String,
    pub party: bool,
    pub achievement_flash_seconds: Option<u32>,
    pub rules: Vec<DiscordRule>,
    pub buttons: Vec<DiscordButton>,
}

impl Default for DiscordForm {
    fn default() -> Self {
        Self {
            enabled: true,
            privacy: "full".to_owned(),
            browsing: true,
            hide_adult: false,
            hide_unfocused: false,
            idle_hide_minutes: None,
            member_list: "name".to_owned(),
            line1_preset: "status".to_owned(),
            line1_template: String::new(),
            line2_preset: "none".to_owned(),
            line2_template: String::new(),
            timer: "session".to_owned(),
            large_image: "cover".to_owned(),
            large_image_text: "{title}".to_owned(),
            small_image: "lapis".to_owned(),
            small_image_text: "Lapis".to_owned(),
            clickable: "off".to_owned(),
            name: "game".to_owned(),
            party: true,
            achievement_flash_seconds: None,
            rules: Vec::new(),
            buttons: vec![DiscordButton::preset("store")],
        }
    }
}

/// A loaded config: the original JSON object (to preserve unknown keys) and the parsed form.
#[derive(Debug)]
pub(super) struct LoadedDiscordConfig {
    pub original: Map<String, Value>,
    pub form: DiscordForm,
}

/// Whether `url` may be sent to Discord: trimmed, `https://` with a host, at most 512 bytes.
pub(crate) fn url_is_sendable(url: &str) -> bool {
    url.trim() == url
        && url
            .strip_prefix("https://")
            .is_some_and(|rest| !rest.is_empty())
        && url.len() <= MAX_URL_BYTES
        && !url.chars().any(char::is_whitespace)
}

/// Validates a privacy rule against the extension schema limits.
pub(crate) fn validate_rule(kind: &str, value: &str, privacy: &str) -> Result<DiscordRule, String> {
    if !matches!(kind, "tag" | "collection") {
        return Err("Rule kind must be a tag or a collection.".to_owned());
    }
    let value = value.trim();
    if value.is_empty() {
        return Err("Enter a tag or collection name.".to_owned());
    }
    if value.chars().count() > MAX_RULE_VALUE {
        return Err(format!(
            "Rule value must be {MAX_RULE_VALUE} characters or fewer."
        ));
    }
    if !matches!(privacy, "full" | "gameOnly" | "generic" | "off") {
        return Err("Pick a privacy level (Full, Game only, Generic, or Off).".to_owned());
    }
    Ok(DiscordRule {
        kind: kind.to_owned(),
        value: value.to_owned(),
        privacy: privacy.to_owned(),
    })
}

/// Validates a button against the extension schema (two buttons max, enforced by the caller).
pub(crate) fn validate_button(kind: &str, label: &str, url: &str) -> Result<DiscordButton, String> {
    match kind {
        "store" | "website" | "pcgamingwiki" => Ok(DiscordButton::preset(kind)),
        "custom" => {
            let label = label.trim();
            if label.is_empty() {
                return Err("A custom button needs a label.".to_owned());
            }
            if label.chars().count() > MAX_BUTTON_LABEL {
                return Err(format!(
                    "Custom button label must be {MAX_BUTTON_LABEL} characters or fewer."
                ));
            }
            let url = url.trim();
            if !url.starts_with("https://") {
                return Err("Custom button URL must start with https://.".to_owned());
            }
            if url.len() <= "https://".len() {
                return Err("Custom button URL needs a host after https://.".to_owned());
            }
            if url.len() > MAX_URL_BYTES {
                return Err(format!(
                    "Custom button URL must be {MAX_URL_BYTES} bytes or fewer (yours is {}).",
                    url.len()
                ));
            }
            if url.chars().any(char::is_whitespace) {
                return Err("Custom button URL cannot contain spaces.".to_owned());
            }
            Ok(DiscordButton {
                kind: "custom".to_owned(),
                label: label.to_owned(),
                url: url.to_owned(),
            })
        }
        _ => Err("Pick a button kind: store, website, PCGamingWiki, or custom.".to_owned()),
    }
}

fn string(value: &Value, key: &str, allowed: &[&str], fallback: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| allowed.contains(s))
        .unwrap_or(fallback)
        .to_owned()
}

fn flag(value: &Value, key: &str, fallback: bool) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(fallback)
}

fn minutes(value: &Value, key: &str) -> Option<u32> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| (1..=1440).contains(n))
}

fn flash_seconds(value: &Value, key: &str) -> Option<u32> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| (1..=300).contains(n))
}

fn line(value: &Value, key: &str, default_preset: &str) -> (String, String) {
    let Some(line) = value.get(key) else {
        return (default_preset.to_owned(), String::new());
    };
    let preset = line
        .get("preset")
        .and_then(Value::as_str)
        .filter(|s| {
            matches!(
                *s,
                "title" | "status" | "achievements" | "playtime" | "none" | "custom"
            )
        })
        .unwrap_or(default_preset);
    let template = line
        .get("template")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    (preset.to_owned(), template)
}

fn parse_rule(item: &Value) -> Option<DiscordRule> {
    let kind = item.get("kind")?.as_str()?;
    let raw = item.get("value")?.as_str()?;
    if raw.trim().is_empty() || raw.chars().count() > MAX_RULE_VALUE {
        return None;
    }
    let privacy = item.get("privacy")?.as_str()?;
    validate_rule(kind, raw, privacy).ok()
}

fn parse_button(item: &Value) -> Option<DiscordButton> {
    let kind = item.get("kind")?.as_str()?;
    if kind == "custom" {
        let label = item.get("label")?.as_str()?;
        let url = item.get("url")?.as_str()?;
        if label.trim().is_empty()
            || label.chars().count() > MAX_BUTTON_LABEL
            || !url_is_sendable(url)
        {
            return None;
        }
        return Some(DiscordButton {
            kind: "custom".to_owned(),
            label: label.to_owned(),
            url: url.to_owned(),
        });
    }
    matches!(kind, "store" | "website" | "pcgamingwiki").then(|| DiscordButton::preset(kind))
}

fn parse_rules(value: &Value) -> Vec<DiscordRule> {
    value
        .get("rules")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(parse_rule)
                .take(MAX_RULES)
                .collect()
        })
        .unwrap_or_default()
}

fn parse_buttons(value: &Value) -> Vec<DiscordButton> {
    match value.get("buttons").and_then(Value::as_array) {
        Some(items) => items
            .iter()
            .filter_map(parse_button)
            .take(MAX_BUTTONS)
            .collect(),
        // The schema default includes the Steam store button when `buttons` is unset.
        None => vec![DiscordButton::preset("store")],
    }
}

/// Reads the Steam-field filter keys the form does not edit, for previews.
pub(crate) fn preview_steam_config(original: &Map<String, Value>) -> (String, Vec<String>) {
    let fields = original
        .get("steamFields")
        .and_then(Value::as_str)
        .filter(|s| matches!(*s, "none" | "status" | "keys"))
        .unwrap_or("status")
        .to_owned();
    let keys = original
        .get("steamKeys")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .filter(|s| !s.trim().is_empty() && s.chars().count() <= 64)
                .map(|s| s.trim().to_owned())
                .take(64)
                .collect()
        })
        .unwrap_or_default();
    (fields, keys)
}

/// Parses a stored extension config value. Anything that is not an object reads as defaults.
pub(super) fn load(value: &Value) -> LoadedDiscordConfig {
    let original = value.as_object().cloned().unwrap_or_default();
    let value = Value::Object(original.clone());
    let (line1_preset, line1_template) = line(&value, "line1", "status");
    let (line2_preset, line2_template) = line(&value, "line2", "none");
    let form = DiscordForm {
        enabled: flag(&value, "enabled", true),
        privacy: string(
            &value,
            "privacy",
            &["full", "gameOnly", "generic", "off"],
            "full",
        ),
        browsing: flag(&value, "browsing", true),
        hide_adult: flag(&value, "hideAdult", false),
        hide_unfocused: flag(&value, "hideUnfocused", false),
        idle_hide_minutes: minutes(&value, "idleHideMinutes"),
        member_list: string(
            &value,
            "memberList",
            &["name", "line1", "line2", "appName"],
            "name",
        ),
        line1_preset,
        line1_template,
        line2_preset,
        line2_template,
        timer: string(&value, "timer", &["session", "none", "total"], "session"),
        large_image: string(
            &value,
            "largeImage",
            &["cover", "hero", "icon", "logo"],
            "cover",
        ),
        large_image_text: value
            .get("largeImageText")
            .and_then(Value::as_str)
            .unwrap_or("{title}")
            .to_owned(),
        small_image: string(
            &value,
            "smallImage",
            &["lapis", "platform", "device", "none"],
            "lapis",
        ),
        small_image_text: value
            .get("smallImageText")
            .and_then(Value::as_str)
            .unwrap_or("Lapis")
            .to_owned(),
        clickable: string(
            &value,
            "clickable",
            &["off", "title", "line2", "art"],
            "off",
        ),
        name: string(&value, "name", &["game", "lapis"], "game"),
        party: flag(&value, "party", true),
        achievement_flash_seconds: flash_seconds(&value, "achievementFlashSeconds"),
        rules: parse_rules(&value),
        buttons: parse_buttons(&value),
    };
    LoadedDiscordConfig { original, form }
}

fn nullable_number(value: Option<u32>) -> Value {
    value.map_or(Value::Null, Value::from)
}

fn rules_value(rules: &[DiscordRule]) -> Value {
    Value::Array(
        rules
            .iter()
            .filter_map(|rule| validate_rule(&rule.kind, &rule.value, &rule.privacy).ok())
            .take(MAX_RULES)
            .map(|rule| json!({ "kind": rule.kind, "value": rule.value, "privacy": rule.privacy }))
            .collect(),
    )
}

fn buttons_value(buttons: &[DiscordButton]) -> Value {
    let mut kept: Vec<Value> = buttons
        .iter()
        .filter_map(|button| validate_button(&button.kind, &button.label, &button.url).ok())
        .take(MAX_BUTTONS)
        .map(|button| {
            if button.kind == "custom" {
                json!({ "kind": button.kind, "label": button.label, "url": button.url })
            } else {
                json!({ "kind": button.kind })
            }
        })
        .collect();
    if kept.is_empty() {
        kept.push(json!({ "kind": "none" }));
    }
    Value::Array(kept)
}

/// Applies the form to a copy of the original config, preserving keys the form does not edit.
pub(super) fn apply(form: &DiscordForm, original: &Map<String, Value>) -> Map<String, Value> {
    let mut next = original.clone();
    next.insert("enabled".to_owned(), Value::Bool(form.enabled));
    next.insert("privacy".to_owned(), Value::String(form.privacy.clone()));
    next.insert("browsing".to_owned(), Value::Bool(form.browsing));
    next.insert("hideAdult".to_owned(), Value::Bool(form.hide_adult));
    next.insert("hideUnfocused".to_owned(), Value::Bool(form.hide_unfocused));
    next.insert(
        "idleHideMinutes".to_owned(),
        nullable_number(form.idle_hide_minutes),
    );
    next.insert(
        "memberList".to_owned(),
        Value::String(form.member_list.clone()),
    );
    next.insert(
        "line1".to_owned(),
        json!({ "preset": form.line1_preset, "template": form.line1_template }),
    );
    next.insert(
        "line2".to_owned(),
        json!({ "preset": form.line2_preset, "template": form.line2_template }),
    );
    next.insert("timer".to_owned(), Value::String(form.timer.clone()));
    next.insert(
        "largeImage".to_owned(),
        Value::String(form.large_image.clone()),
    );
    next.insert(
        "largeImageText".to_owned(),
        Value::String(form.large_image_text.clone()),
    );
    next.insert(
        "smallImage".to_owned(),
        Value::String(form.small_image.clone()),
    );
    next.insert(
        "smallImageText".to_owned(),
        Value::String(form.small_image_text.clone()),
    );
    next.insert(
        "clickable".to_owned(),
        Value::String(form.clickable.clone()),
    );
    next.insert("name".to_owned(), Value::String(form.name.clone()));
    next.insert("party".to_owned(), Value::Bool(form.party));
    next.insert(
        "achievementFlashSeconds".to_owned(),
        nullable_number(form.achievement_flash_seconds),
    );
    next.insert("rules".to_owned(), rules_value(&form.rules));
    next.insert("buttons".to_owned(), buttons_value(&form.buttons));
    next
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(form.browsing);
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
    fn preview_steam_config_reads_keys_and_rejects_bad_modes() {
        let original =
            json!({"steamFields": "keys", "steamKeys": ["steam_display", " ", "mode", "mode"]})
                .as_object()
                .cloned()
                .unwrap_or_default();
        let (mode, keys) = preview_steam_config(&original);
        assert_eq!(mode, "keys");
        assert_eq!(
            keys,
            vec![
                "steam_display".to_owned(),
                "mode".to_owned(),
                "mode".to_owned()
            ]
        );
        let bad = json!({"steamFields": "bogus"})
            .as_object()
            .cloned()
            .unwrap_or_default();
        assert_eq!(preview_steam_config(&bad).0, "status");
    }
}
