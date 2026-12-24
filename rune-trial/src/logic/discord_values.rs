//! The values behind the options: which are in effect, and what a typed text stands for.

use serde_json::{Map, Value, json};

use super::discord_config::{MAX_TEXT, count};
use super::discord_options::{Kind, Opt};
use super::discord_write::line_value;
use super::user_details::split_csv;

pub const MAX_STEAM_KEY: usize = 64;
pub const MAX_STEAM_KEYS: usize = 64;

/// Every key the extension reads. Anything else in a game's settings is kept on a reset.
pub const KEYS: &[&str] = &[
    "enabled",
    "privacy",
    "rules",
    "hideAdult",
    "hideUnfocused",
    "idleHideMinutes",
    "memberList",
    "line1",
    "line2",
    "steamFields",
    "steamKeys",
    "unresolved",
    "fallbackText",
    "achievementFlashSeconds",
    "party",
    "timer",
    "largeImage",
    "largeImageText",
    "smallImage",
    "smallImageText",
    "clickable",
    "buttons",
    "name",
    "applicationId",
    "browsing",
];

/// What the extension uses for a key that nobody set.
pub fn default_of(key: &str) -> Value {
    match key {
        "enabled" | "party" => json!(true),
        "hideAdult" | "hideUnfocused" | "browsing" => json!(false),
        "privacy" => json!("full"),
        "rules" | "steamKeys" => json!([]),
        "memberList" => json!("name"),
        "line1" => json!({"preset": "status", "template": ""}),
        "line2" => json!({"preset": "none", "template": ""}),
        "steamFields" => json!("status"),
        "unresolved" => json!("fallback"),
        "fallbackText" => json!("In game"),
        "timer" => json!("session"),
        "largeImage" => json!("cover"),
        "largeImageText" => json!("{title}"),
        "smallImage" => json!("lapis"),
        "smallImageText" => json!("Lapis"),
        "clickable" => json!("off"),
        "buttons" => json!([{"kind": "store"}, {"kind": "none"}]),
        "name" => json!("game"),
        _ => Value::Null,
    }
}

/// The settings in effect: the defaults, then those for every game, then the game's own.
pub fn in_effect(all: &Map<String, Value>, own: Option<&Map<String, Value>>) -> Map<String, Value> {
    let mut map: Map<String, Value> = KEYS
        .iter()
        .map(|key| (key.to_string(), default_of(key)))
        .collect();
    map.extend(all.clone());
    // One game cannot decide about browsing, nor every game about one game's application.
    map.insert("applicationId".into(), Value::Null);
    if let Some(own) = own {
        let own = own.iter().filter(|(key, _)| *key != "browsing");
        map.extend(own.map(|(key, value)| (key.clone(), value.clone())));
    }
    map
}

/// How many options a game sets for itself.
pub fn own_count(own: &Map<String, Value>) -> usize {
    let known = |key: &&String| KEYS.contains(&key.as_str()) && *key != "browsing";
    own.keys().filter(known).count()
}

/// The option's value as its choices name it.
pub fn chosen<'a>(opt: &Opt, map: &'a Map<String, Value>) -> &'a str {
    let value = match opt.kind {
        Kind::Line => map.get(opt.key).and_then(|line| line.get("preset")),
        _ => map.get(opt.key),
    };
    value.and_then(Value::as_str).unwrap_or_default()
}

/// The text an option's field holds; `None` when it has no field.
pub fn text_of(opt: &Opt, map: &Map<String, Value>) -> Option<String> {
    let value = map.get(opt.key).unwrap_or(&Value::Null);
    match opt.kind {
        Kind::Switch | Kind::Pick(_) => None,
        Kind::Text | Kind::AppId => Some(value.as_str().unwrap_or_default().into()),
        Kind::Line => Some(value["template"].as_str().unwrap_or_default().into()),
        Kind::Names => {
            let names = value.as_array().into_iter().flatten();
            Some(
                names
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        }
        Kind::Count { max, .. } => {
            let count = count(&Value::Object(map.clone()), opt.key, max);
            Some(count.map(|n| n.to_string()).unwrap_or_default())
        }
    }
}

/// Whether the option's field shows, given what else is chosen.
pub fn field_shows(opt: &Opt, map: &Map<String, Value>) -> bool {
    let is = |key: &str, value: &str| map.get(key).and_then(Value::as_str) == Some(value);
    match opt.key {
        "line1" | "line2" => chosen(opt, map) == "custom",
        "steamKeys" => is("steamFields", "keys"),
        "unresolved" => !is("steamFields", "none"),
        "fallbackText" => !is("steamFields", "none") && is("unresolved", "fallback"),
        "smallImageText" => is("smallImage", "lapis"),
        _ => true,
    }
}

/// The value a typed text stands for, or what is wrong with it.
pub fn read_text(opt: &Opt, map: &Map<String, Value>, text: &str) -> Result<Value, String> {
    let long = |text: &str| text.chars().count() > MAX_TEXT;
    match opt.kind {
        Kind::Switch | Kind::Pick(_) => Err("This option has no text.".into()),
        Kind::Text | Kind::Line if long(text) => Err(format!(
            "This text has {} characters. Shorten it to {MAX_TEXT} or fewer.",
            text.chars().count()
        )),
        Kind::Text => Ok(text.into()),
        Kind::Line => Ok(line_value(map, opt.key, chosen(opt, map), text)),
        Kind::Names => names(text),
        Kind::AppId => app_id(text).map(|id| id.map_or(Value::Null, Value::from)),
        Kind::Count { max, unit, .. } => match text.trim() {
            "" => Ok(Value::Null),
            typed => match typed.parse::<u32>() {
                Ok(n) if (1..=max).contains(&n) => Ok(n.into()),
                _ => Err(format!(
                    "Enter a whole number from 1 to {max} ({unit}), or leave it empty."
                )),
            },
        },
    }
}

fn names(text: &str) -> Result<Value, String> {
    let mut names: Vec<String> = Vec::new();
    for name in split_csv(text) {
        if name.chars().count() > MAX_STEAM_KEY {
            return Err(format!(
                "“{}…” is too long. A name has at most {MAX_STEAM_KEY} characters.",
                name.chars().take(20).collect::<String>()
            ));
        }
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.len() > MAX_STEAM_KEYS {
        return Err(format!("List at most {MAX_STEAM_KEYS} names."));
    }
    Ok(names.into())
}

/// A Discord application ID; empty means none.
pub fn app_id(text: &str) -> Result<Option<String>, String> {
    let id = text.trim();
    if id.is_empty() {
        return Ok(None);
    }
    if (17..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(Some(id.into()));
    }
    Err("An application ID is 17 to 20 digits. Copy it from “General Information” in Discord's developer portal.".into())
}

#[cfg(test)]
#[path = "discord_values_tests.rs"]
mod tests;
