//! The Rich Presence options as one value, for the preview, templates and profiles, read
//! from and written to the `lapis-discord` configuration.
//!
//! Writing touches only what differs: keys, line members, rules and links this launcher does
//! not know stay as they are.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::discord_checks::{url_is_sendable, validate_rule};

pub const MAX_RULES: usize = 64;
pub const MAX_RULE_VALUE: usize = 128;
pub const MAX_BUTTONS: usize = 2;
pub const MAX_BUTTON_LABEL: usize = 32;
pub const MAX_URL_BYTES: usize = 512;
/// Longest template, hover text or fallback text, in characters. The extension ignores longer.
pub const MAX_TEXT: usize = 512;
pub const MAX_IDLE_MINUTES: u32 = 1440;
pub const MAX_FLASH_SECONDS: u32 = 300;

/// One global privacy rule stored in the `rules` array.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscordRule {
    pub kind: String,
    pub value: String,
    pub privacy: String,
}

/// One card button stored in the `buttons` array (`none` placeholders are not kept in the form).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscordButton {
    pub kind: String,
    pub label: String,
    pub url: String,
}

impl DiscordButton {
    pub fn preset(kind: &str) -> Self {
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
pub struct DiscordForm {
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
pub struct LoadedDiscordConfig {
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

/// A whole number from 1; the extension brings a larger one down to `max`, so this does too.
pub fn count(value: &Value, key: &str, max: u32) -> Option<u32> {
    let count = value.get(key)?.as_u64()?;
    let count = u32::try_from(count).map_or(max, |n| n.min(max));
    (count >= 1).then_some(count)
}

/// A text the extension would use; a longer one counts as unset there.
fn words(value: &Value, key: &str, fallback: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| text.chars().count() <= MAX_TEXT)
        .unwrap_or(fallback)
        .to_owned()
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

/// Parses a stored extension config value. Anything that is not an object reads as defaults.
pub fn load(value: &Value) -> LoadedDiscordConfig {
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
        browsing: flag(&value, "browsing", false),
        hide_adult: flag(&value, "hideAdult", false),
        hide_unfocused: flag(&value, "hideUnfocused", false),
        idle_hide_minutes: count(&value, "idleHideMinutes", MAX_IDLE_MINUTES),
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
        large_image_text: words(&value, "largeImageText", "{title}"),
        small_image: string(
            &value,
            "smallImage",
            &["lapis", "platform", "device", "none"],
            "lapis",
        ),
        small_image_text: words(&value, "smallImageText", "Lapis"),
        clickable: string(
            &value,
            "clickable",
            &["off", "title", "line2", "art"],
            "off",
        ),
        name: string(&value, "name", &["game", "lapis"], "game"),
        party: flag(&value, "party", true),
        achievement_flash_seconds: count(&value, "achievementFlashSeconds", MAX_FLASH_SECONDS),
        rules: parse_rules(&value),
        buttons: parse_buttons(&value),
    };
    LoadedDiscordConfig { original, form }
}

#[cfg(test)]
#[path = "discord_config_tests.rs"]
mod tests;
