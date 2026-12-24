//! Writes changed Rich Presence options back into the configuration they came from.
//!
//! Only what differs is touched: keys, line members, rules and links of kinds this launcher
//! does not know stay as they are.

use serde_json::{Map, Value, json};

use super::discord_checks::{validate_button, validate_rule};
use super::discord_config::{
    DiscordButton, DiscordForm, DiscordRule, MAX_BUTTONS, MAX_RULES, load,
};

/// A rule of a kind this launcher does not know, from a newer extension.
fn strange_rule(item: &Value) -> bool {
    !matches!(
        item.get("kind").and_then(Value::as_str),
        Some("tag" | "collection")
    )
}

fn strange_button(item: &Value) -> bool {
    !matches!(
        item.get("kind").and_then(Value::as_str),
        Some("none" | "store" | "website" | "pcgamingwiki" | "custom")
    )
}

fn strangers(original: &Map<String, Value>, key: &str, strange: fn(&Value) -> bool) -> Vec<Value> {
    let items = original.get(key).and_then(Value::as_array);
    let items = items.into_iter().flatten();
    items.filter(|item| strange(item)).cloned().collect()
}

pub fn rules_value(rules: &[DiscordRule], original: &Map<String, Value>) -> Value {
    let known = rules
        .iter()
        .filter_map(|rule| validate_rule(&rule.kind, &rule.value, &rule.privacy).ok())
        .map(|rule| json!({ "kind": rule.kind, "value": rule.value, "privacy": rule.privacy }));
    let mut all = strangers(original, "rules", strange_rule);
    all.extend(known);
    all.truncate(MAX_RULES);
    Value::Array(all)
}

pub fn buttons_value(buttons: &[DiscordButton], original: &Map<String, Value>) -> Value {
    let known = buttons
        .iter()
        .filter_map(|button| validate_button(&button.kind, &button.label, &button.url).ok())
        .map(|button| match button.kind.as_str() {
            "custom" => json!({ "kind": "custom", "label": button.label, "url": button.url }),
            kind => json!({ "kind": kind }),
        });
    let mut all: Vec<Value> = known.collect();
    all.extend(strangers(original, "buttons", strange_button));
    all.truncate(MAX_BUTTONS);
    if all.is_empty() {
        // An empty list would mean the default, the store page.
        all.push(json!({ "kind": "none" }));
    }
    Value::Array(all)
}

/// A line with its preset or template changed, keeping what else it holds.
pub fn line_value(original: &Map<String, Value>, key: &str, preset: &str, template: &str) -> Value {
    let kept = original.get(key).and_then(Value::as_object);
    let mut line = kept.cloned().unwrap_or_default();
    line.insert("preset".into(), preset.into());
    line.insert("template".into(), template.into());
    Value::Object(line)
}

/// The configuration with everything in which `form` differs from it written over it.
pub fn apply(form: &DiscordForm, original: &Map<String, Value>) -> Map<String, Value> {
    let was = load(&Value::Object(original.clone())).form;
    let mut next = original.clone();
    macro_rules! write {
        ($($key:literal: $field:ident),* $(,)?) => {
            $(if form.$field != was.$field {
                next.insert($key.to_owned(), json!(form.$field));
            })*
        };
    }
    write!(
        "enabled": enabled,
        "privacy": privacy,
        "browsing": browsing,
        "hideAdult": hide_adult,
        "hideUnfocused": hide_unfocused,
        "idleHideMinutes": idle_hide_minutes,
        "memberList": member_list,
        "timer": timer,
        "largeImage": large_image,
        "largeImageText": large_image_text,
        "smallImage": small_image,
        "smallImageText": small_image_text,
        "clickable": clickable,
        "name": name,
        "party": party,
        "achievementFlashSeconds": achievement_flash_seconds,
    );
    if (&form.line1_preset, &form.line1_template) != (&was.line1_preset, &was.line1_template) {
        let line = line_value(original, "line1", &form.line1_preset, &form.line1_template);
        next.insert("line1".to_owned(), line);
    }
    if (&form.line2_preset, &form.line2_template) != (&was.line2_preset, &was.line2_template) {
        let line = line_value(original, "line2", &form.line2_preset, &form.line2_template);
        next.insert("line2".to_owned(), line);
    }
    if form.rules != was.rules {
        next.insert("rules".to_owned(), rules_value(&form.rules, original));
    }
    if form.buttons != was.buttons {
        next.insert("buttons".to_owned(), buttons_value(&form.buttons, original));
    }
    next
}
