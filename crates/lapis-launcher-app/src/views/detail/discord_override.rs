//! Pure helpers for reading and writing `lapis-discord` per-game override maps.

use serde_json::{Map, Value, json};

pub(super) const DISCORD_EXT: &str = "lapis-discord";

pub(super) fn str_or(map: &Map<String, Value>, key: &str, fallback: &str) -> String {
    map.get(key)
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_owned()
}

pub(super) fn bool_or(map: &Map<String, Value>, key: &str, fallback: bool) -> bool {
    map.get(key).and_then(Value::as_bool).unwrap_or(fallback)
}

pub(super) fn opt_str(map: &Map<String, Value>, key: &str) -> Option<String> {
    map.get(key).and_then(Value::as_str).map(str::to_owned)
}

pub(super) fn opt_bool(map: &Map<String, Value>, key: &str) -> Option<bool> {
    map.get(key).and_then(Value::as_bool)
}

pub(super) fn line_preset(map: &Map<String, Value>, key: &str, fallback: &str) -> String {
    map.get(key)
        .and_then(|line| line.get("preset"))
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_owned()
}

pub(super) fn line_template(map: &Map<String, Value>, key: &str) -> String {
    map.get(key)
        .and_then(|line| line.get("template"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

pub(super) fn insert_or_remove(map: &mut Map<String, Value>, key: &str, value: Option<Value>) {
    match value {
        Some(value) => {
            map.insert(key.to_owned(), value);
        }
        None => {
            map.remove(key);
        }
    }
}

/// `Some(json)` keeps an optional override, `None` removes it (inherit from global config).
pub(super) fn opt_str_value(value: &Option<String>) -> Option<Value> {
    value.as_ref().map(|s| json!(s))
}

pub(super) fn buttons_summary(map: &Map<String, Value>) -> String {
    let Some(items) = map.get("buttons").and_then(Value::as_array) else {
        return "Store page (default)".to_owned();
    };
    let parts: Vec<String> = items
        .iter()
        .filter_map(|item| {
            let kind = item.get("kind").and_then(Value::as_str)?;
            if kind == "none" {
                return None;
            }
            let label = item
                .get("label")
                .and_then(Value::as_str)
                .filter(|l| !l.is_empty());
            let url = item
                .get("url")
                .and_then(Value::as_str)
                .filter(|u| !u.is_empty());
            Some(match (label, url) {
                (Some(l), Some(u)) => format!("{kind}: {l} ({u})"),
                (Some(l), None) => format!("{kind}: {l}"),
                (None, Some(u)) => format!("{kind}: {u}"),
                (None, None) => kind.to_owned(),
            })
        })
        .collect();
    if parts.is_empty() {
        "None".to_owned()
    } else {
        parts.join(" · ")
    }
}

pub(super) fn json_preview(value: &Value) -> String {
    let text = value.to_string();
    let mut out = String::new();
    let mut chars = text.chars();
    for _ in 0..96 {
        match chars.next() {
            Some(c) => out.push(c),
            None => break,
        }
    }
    if chars.next().is_some() {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_lines_buttons_and_flags() {
        let map: Map<String, Value> = serde_json::from_value(json!({
            "enabled": false,
            "line1": { "preset": "custom", "template": "{title}" },
            "memberList": "line2",
            "buttons": [{ "kind": "store" }, { "kind": "custom", "label": "Site", "url": "https://x.test" }]
        }))
        .unwrap_or_default();
        assert!(!bool_or(&map, "enabled", true));
        assert_eq!(line_preset(&map, "line1", "status"), "custom");
        assert_eq!(line_template(&map, "line1"), "{title}");
        assert_eq!(str_or(&map, "memberList", "name"), "line2");
        assert_eq!(
            buttons_summary(&map),
            "store · custom: Site (https://x.test)"
        );
    }

    #[test]
    fn insert_or_remove_clears_inherited_keys() {
        let mut map = Map::new();
        insert_or_remove(&mut map, "privacy", Some(json!("generic")));
        assert_eq!(map.get("privacy"), Some(&json!("generic")));
        insert_or_remove(&mut map, "privacy", None);
        assert!(!map.contains_key("privacy"));
        assert_eq!(buttons_summary(&map), "Store page (default)");
    }
}
