//! Pure form model and JSON mapping for the `lapis-discord` extension config.
//!
//! The form edits the common Rich Presence options; every other key already stored in the
//! extension config (`rules`, `steamFields`, `steamKeys`, custom buttons, ...) is preserved.

use serde_json::{Map, Value, json};

/// Editable Discord Rich Presence defaults (the extension config layer).
#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub show_store_button: bool,
    pub show_pcgamingwiki_button: bool,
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
            show_store_button: true,
            show_pcgamingwiki_button: false,
        }
    }
}

/// A loaded config: the original JSON object (to preserve unknown keys) and the parsed form.
#[derive(Debug)]
pub(super) struct LoadedDiscordConfig {
    pub original: Map<String, Value>,
    pub form: DiscordForm,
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

fn has_button(buttons: Option<&Value>, kind: &str) -> bool {
    buttons.and_then(Value::as_array).is_some_and(|items| {
        items
            .iter()
            .any(|item| item.get("kind").and_then(Value::as_str) == Some(kind))
    })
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
        achievement_flash_seconds: minutes(&value, "achievementFlashSeconds"),
        // The schema default includes the Steam store button when `buttons` is unset.
        show_store_button: match value.get("buttons") {
            Some(buttons) => has_button(Some(buttons), "store"),
            None => true,
        },
        show_pcgamingwiki_button: has_button(value.get("buttons"), "pcgamingwiki"),
    };
    LoadedDiscordConfig { original, form }
}

fn nullable_number(value: Option<u32>) -> Value {
    value.map_or(Value::Null, Value::from)
}

fn buttons_value(original: &Map<String, Value>, show_store: bool, show_wiki: bool) -> Value {
    let mut kept: Vec<Value> = original
        .get("buttons")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter(|item| {
                    let kind = item.get("kind").and_then(Value::as_str);
                    !matches!(kind, Some("store" | "pcgamingwiki"))
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    if show_store {
        kept.insert(0, json!({ "kind": "store" }));
    }
    if show_wiki {
        kept.push(json!({ "kind": "pcgamingwiki" }));
    }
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
    next.insert(
        "buttons".to_owned(),
        buttons_value(
            original,
            form.show_store_button,
            form.show_pcgamingwiki_button,
        ),
    );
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
        assert!(form.show_store_button);
        assert!(!form.show_pcgamingwiki_button);
    }

    #[test]
    fn round_trip_preserves_unedited_keys_and_custom_buttons() {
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
        assert_eq!(
            loaded.original,
            original.as_object().cloned().unwrap_or_default()
        );

        form.show_pcgamingwiki_button = true;
        form.hide_unfocused = true;
        let next = apply(&form, &loaded.original);
        assert_eq!(next["rules"], original["rules"]);
        let buttons = next["buttons"].as_array().cloned().unwrap_or_default();
        assert_eq!(buttons.len(), 3);
        assert_eq!(buttons[0]["kind"], "store");
        assert_eq!(buttons[1]["kind"], "custom");
        assert_eq!(buttons[2]["kind"], "pcgamingwiki");
        assert_eq!(next["hideUnfocused"], true);
        assert_eq!(next["idleHideMinutes"], 30);

        let reloaded = load(&Value::Object(next));
        assert_eq!(reloaded.form, form);
    }

    #[test]
    fn disabling_both_buttons_writes_none_placeholder() {
        let loaded = load(&json!({"buttons": [{"kind": "store"}, {"kind": "pcgamingwiki"}]}));
        let mut form = loaded.form;
        assert!(form.show_store_button);
        assert!(form.show_pcgamingwiki_button);
        form.show_store_button = false;
        form.show_pcgamingwiki_button = false;
        let next = apply(&form, &loaded.original);
        assert_eq!(next["buttons"], json!([{"kind": "none"}]));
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
}
