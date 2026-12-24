//! An extension's `configSchema` as fields of a form, and the form back as its config.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Goes to the keychain; what is stored is never shown.
    Secret {
        stored: bool,
    },
    Text,
    Number {
        whole: bool,
        least: Option<f64>,
        most: Option<f64>,
    },
    Switch,
    /// On, off, or left to the extension: the schema does not say what no value means.
    Decide,
    Choice(Vec<String>),
    /// Texts, one per line.
    Lines,
}

/// Every value is kept as text, as the form does: `true`, `42`, one entry per line.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub key: String,
    pub title: String,
    pub help: String,
    pub kind: Kind,
    pub initial: String,
    /// The schema names a value for when there is none.
    default: bool,
}

fn as_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(items) => {
            let lines: Vec<&str> = items.iter().filter_map(Value::as_str).collect();
            lines.join("\n")
        }
        other => other.to_string(),
    }
}

fn type_of(rule: &Value) -> Option<&str> {
    let kind = rule.get("type")?;
    // `["integer", "null"]` is an integer that may be left out.
    let mut kinds = kind
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    kind.as_str().or_else(|| kinds.find(|k| *k != "null"))
}

fn kind(key: &str, rule: &Value, secrets: &BTreeSet<String>) -> Option<Kind> {
    if rule.get("format").and_then(Value::as_str) == Some("secret") {
        let stored = secrets.contains(&format!("/{key}"));
        return Some(Kind::Secret { stored });
    }
    if let Some(values) = rule.get("enum").and_then(Value::as_array) {
        let names: Vec<String> = values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        return (!names.is_empty()).then_some(Kind::Choice(names));
    }
    let number = |whole| Kind::Number {
        whole,
        least: rule.get("minimum").and_then(Value::as_f64),
        most: rule.get("maximum").and_then(Value::as_f64),
    };
    match type_of(rule)? {
        "string" => Some(Kind::Text),
        "boolean" if rule.get("default").is_some_and(Value::is_boolean) => Some(Kind::Switch),
        "boolean" => Some(Kind::Decide),
        "integer" => Some(number(true)),
        "number" => Some(number(false)),
        "array" if type_of(rule.get("items")?) == Some("string") => Some(Kind::Lines),
        _ => None,
    }
}

/// The fields a form can show, and the titles of those it cannot.
pub fn read(schema: &Value, value: &Value, secrets: &[String]) -> (Vec<Field>, Vec<String>) {
    let secrets: BTreeSet<String> = secrets.iter().cloned().collect();
    let (mut fields, mut others) = (Vec::new(), Vec::new());
    let rules = schema.get("properties").and_then(Value::as_object);
    for (key, rule) in rules.into_iter().flatten() {
        let word = |name: &str| rule.get(name).and_then(Value::as_str);
        let title = word("title").unwrap_or(key).to_string();
        let Some(kind) = kind(key, rule, &secrets) else {
            others.push(title);
            continue;
        };
        let default = rule.get("default").filter(|d| !d.is_null());
        let now = value.get(key).filter(|v| !v.is_null()).or(default);
        let mut initial = now.map(as_text).unwrap_or_default();
        if matches!(kind, Kind::Secret { .. }) {
            initial.clear();
        }
        fields.push(Field {
            key: key.clone(),
            title,
            help: word("description").unwrap_or_default().to_string(),
            kind,
            initial,
            default: default.is_some(),
        });
    }
    (fields, others)
}

/// What a number field says when its text is not one it takes.
fn number(field: &Field, text: &str) -> Result<Value, String> {
    let Kind::Number { whole, least, most } = &field.kind else {
        return Ok(Value::Null);
    };
    let title = &field.title;
    let (value, size) = if *whole {
        let n: i64 = text
            .parse()
            .map_err(|_| format!("{title} must be a whole number."))?;
        (Value::from(n), n as f64)
    } else {
        let n: f64 = text
            .parse()
            .ok()
            .filter(|n: &f64| n.is_finite())
            .ok_or_else(|| format!("{title} must be a number."))?;
        (Value::from(n), n)
    };
    match (least, most) {
        (Some(least), _) if size < *least => Err(format!("{title} must be at least {least}.")),
        (_, Some(most)) if size > *most => Err(format!("{title} must be at most {most}.")),
        _ => Ok(value),
    }
}

/// The config with what the player changed. Untouched values, and ones this form does not
/// know, stay as they were; a secret is only sent when it was typed or taken away.
pub fn write(
    fields: &[Field],
    was: &Value,
    typed: impl Fn(&str) -> String,
    removed: &BTreeSet<String>,
) -> Result<Value, String> {
    let mut config: Map<String, Value> = was.as_object().cloned().unwrap_or_default();
    for field in fields {
        let raw = typed(&field.key);
        let text = raw.trim();
        let key = field.key.clone();
        if let Kind::Secret { .. } = field.kind {
            if !text.is_empty() {
                config.insert(key, text.into());
            } else if removed.contains(&field.key) {
                config.insert(key, Value::Null);
            }
            continue;
        }
        if text == field.initial.trim() {
            continue;
        }
        let value = match &field.kind {
            Kind::Switch => Value::Bool(text == "true"),
            Kind::Lines => {
                let lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
                lines.map(Value::from).collect::<Vec<_>>().into()
            }
            // Emptied: gone, unless leaving it out would bring its default back.
            Kind::Text if text.is_empty() && field.default => Value::from(""),
            _ if text.is_empty() => {
                config.remove(&key);
                continue;
            }
            Kind::Decide => Value::Bool(text == "true"),
            Kind::Number { .. } => number(field, text)?,
            _ => Value::from(text),
        };
        config.insert(key, value);
    }
    Ok(Value::Object(config))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn schema() -> Value {
        json!({ "properties": {
            "count": { "type": ["integer", "null"], "minimum": 1, "maximum": 300, "title": "Count" },
            "gain": { "type": "number", "default": 1.5 },
            "key": { "type": "string", "format": "secret" },
            "links": { "type": "array", "items": { "type": "object" }, "title": "Links" },
            "mode": { "type": "string", "enum": ["a", "b"], "default": "a" },
            "name": { "type": "string" },
            "on": { "type": "boolean" },
            "urls": { "type": "array", "items": { "type": "string" } },
        }})
    }

    fn with(edits: &[(&str, &str)], was: &Value, removed: &[&str]) -> Result<Value, String> {
        let (fields, _) = read(&schema(), was, &["/key".into()]);
        let typed = |key: &str| {
            let edit = edits.iter().find(|(k, _)| *k == key);
            let field = fields.iter().find(|f| f.key == key);
            edit.map_or_else(|| field.unwrap().initial.clone(), |(_, v)| v.to_string())
        };
        let removed = removed.iter().map(|r| r.to_string()).collect();
        write(&fields, was, typed, &removed)
    }

    #[test]
    fn every_kind_of_field_is_read() {
        let was = json!({ "urls": ["x", "y"], "count": 4 });
        let (fields, others) = read(&schema(), &was, &["/key".into()]);
        assert_eq!(others, ["Links"]);
        let of = |key: &str| fields.iter().find(|f| f.key == key).unwrap();
        assert_eq!(of("key").kind, Kind::Secret { stored: true });
        assert_eq!(of("urls").kind, Kind::Lines);
        assert_eq!(of("urls").initial, "x\ny");
        assert_eq!(of("count").initial, "4");
        assert_eq!(of("gain").initial, "1.5");
        assert_eq!(of("mode").initial, "a");
        assert_eq!(
            (&of("on").kind, of("on").initial.as_str()),
            (&Kind::Decide, "")
        );
    }

    #[test]
    fn an_untouched_form_changes_nothing() {
        let was = json!({ "links": [{ "kind": "store" }], "unknown": 7 });
        assert_eq!(with(&[], &was, &[]).unwrap(), was);
    }

    #[test]
    fn edits_are_written_in_their_types() {
        let was = json!({ "count": 4, "name": "old", "unknown": 7 });
        let edits = [
            ("count", ""),
            ("gain", "2"),
            ("name", ""),
            ("on", "true"),
            ("urls", " x \n\n y"),
        ];
        let now = with(&edits, &was, &[]).unwrap();
        assert_eq!(
            now,
            json!({ "gain": 2.0, "on": true, "urls": ["x", "y"], "unknown": 7 })
        );
    }

    #[test]
    fn a_switch_the_schema_leaves_open_can_be_turned_off_and_given_back() {
        let off = with(&[("on", "false")], &json!({}), &[]).unwrap();
        assert_eq!(off, json!({ "on": false }));
        assert_eq!(with(&[("on", "")], &off, &[]).unwrap(), json!({}));
    }

    #[test]
    fn numbers_are_checked() {
        let none = json!({});
        for bad in ["1.5", "x", "0", "301"] {
            let error = with(&[("count", bad)], &none, &[]).unwrap_err();
            assert!(error.starts_with("Count must be"), "{error}");
        }
        assert!(with(&[("gain", "NaN")], &none, &[]).is_err());
    }

    #[test]
    fn secrets_are_sent_only_when_changed() {
        let none = json!({});
        assert_eq!(with(&[], &none, &[]).unwrap(), none);
        assert_eq!(
            with(&[("key", " s ")], &none, &[]).unwrap(),
            json!({ "key": "s" })
        );
        assert_eq!(with(&[], &none, &["key"]).unwrap(), json!({ "key": null }));
    }
}
