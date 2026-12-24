use super::*;
use crate::logic::discord_options::{LINES, OPTIONS};

fn map(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn option(key: &str) -> &'static Opt {
    OPTIONS.iter().find(|o| o.key == key).unwrap()
}

#[test]
fn every_key_the_extension_reads_has_a_control() {
    for key in KEYS {
        // Rules and links have editors of their own.
        let own_editor = ["rules", "buttons"].contains(key);
        assert!(own_editor || OPTIONS.iter().any(|o| o.key == *key), "{key}");
    }
    assert!(OPTIONS.iter().all(|o| KEYS.contains(&o.key)));
}

#[test]
fn every_choice_holds_its_default() {
    let map = in_effect(&Map::new(), None);
    for opt in OPTIONS {
        let choices = match opt.kind {
            Kind::Pick(choices) => choices,
            Kind::Line => LINES,
            _ => continue,
        };
        let now = chosen(opt, &map);
        assert!(choices.iter().any(|(v, _)| *v == now), "{}", opt.key);
    }
}

#[test]
fn a_games_own_settings_lie_over_the_general_ones() {
    let all = map(json!({"privacy": "gameOnly", "browsing": true, "idleHideMinutes": 5}));
    let own = map(json!({"privacy": "off", "browsing": false, "idleHideMinutes": null, "new": 1}));
    let now = in_effect(&all, Some(&own));
    assert_eq!(now["privacy"], "off");
    assert_eq!(now["idleHideMinutes"], Value::Null);
    assert_eq!(now["browsing"], true);
    assert_eq!(now["timer"], "session");
    assert_eq!(own_count(&own), 2);
}

#[test]
fn typed_texts_become_values_or_reasons() {
    let now = in_effect(&map(json!({"line1": {"preset": "custom", "x": 1}})), None);
    let read = |key: &str, text: &str| read_text(option(key), &now, text);
    assert_eq!(
        read("line1", "{title}"),
        Ok(json!({"preset": "custom", "template": "{title}", "x": 1}))
    );
    assert!(read("line1", &"x".repeat(513)).is_err());
    assert_eq!(read("idleHideMinutes", " 45 "), Ok(json!(45)));
    assert_eq!(read("idleHideMinutes", ""), Ok(Value::Null));
    assert!(read("idleHideMinutes", "1441").is_err());
    assert!(read("achievementFlashSeconds", "0").is_err());
    assert_eq!(
        read("steamKeys", "mode, map,, mode"),
        Ok(json!(["mode", "map"]))
    );
    assert!(read("steamKeys", &"k".repeat(65)).is_err());
    assert_eq!(read("applicationId", ""), Ok(Value::Null));
    assert_eq!(
        read("applicationId", "123456789012345678"),
        Ok(json!("123456789012345678"))
    );
    assert!(read("applicationId", "12").is_err());
}

#[test]
fn fields_show_only_where_they_matter() {
    let now = in_effect(&map(json!({"steamFields": "none"})), None);
    assert!(!field_shows(option("line1"), &now));
    assert!(!field_shows(option("fallbackText"), &now));
    assert!(field_shows(option("largeImageText"), &now));
}
