//! The player's own details over the store's, in the library record as it is stored.
//!
//! Whoever reads the record afterwards sees one set of values, the ones to show.

use std::path::Path;

use serde_json::{Value, json};

use crate::media::cache;

/// Marks a picture the player chose.
pub const OWN: &str = "own";

/// A picture as the store's are written. `None` for a web picture that is not here yet.
fn picture(over: &Value, missing: &mut Vec<String>) -> Option<Value> {
    if let Some(path) = over["path"].as_str() {
        return Some(json!({ "localPath": path }));
    }
    let url = over["url"].as_str()?;
    match cache::held(url) {
        Some(file) => Some(json!({ "localPath": file, "remoteUrl": url })),
        None => {
            missing.push(url.into());
            None
        }
    }
}

/// The same for lists, which are fetched when their page opens.
fn listed(over: &Value) -> Value {
    json!({ "localPath": over["path"], "remoteUrl": over["url"] })
}

/// Lays `document["user"]` over the rest. Returns the web pictures still to be fetched, which
/// the store's stand in for until then.
pub fn apply(document: &mut Value) -> Vec<String> {
    let mut missing = Vec::new();
    let user = document["user"].take();
    if !user.is_object() || !document["metadata"].is_object() || !document["artwork"].is_object() {
        document["user"] = user;
        return missing;
    }
    let meta = &mut document["metadata"];
    for key in ["description", "developers", "publishers", "genres", "tags"] {
        if !user[key].is_null() {
            meta[key] = user[key].clone();
        }
    }
    if let Some(day) = user["releasedOn"].as_str() {
        meta["releasedOn"] = json!(format!("{day}T12:00:00Z"));
    }
    let art = &mut document["artwork"];
    for (key, kind) in [
        ("cover", "Poster"),
        ("background", "Hero"),
        ("header", "Header"),
        ("icon", "Icon"),
    ] {
        if let Some(mut own) = picture(&user[key], &mut missing)
            && let Some(images) = art["images"].as_array_mut()
        {
            own["kind"] = json!(kind);
            own[OWN] = json!(true);
            images.insert(0, own);
        }
    }
    if let Some(own) = picture(&user["logo"], &mut missing) {
        art["logo"] = own;
    }
    if let Some(shots) = user["screenshots"].as_array() {
        let shots = shots
            .iter()
            .map(|s| json!({ "full": listed(&s["full"]), "thumb": listed(&s["thumb"]) }));
        art["screenshots"] = shots.collect();
    }
    if let Some(trailers) = user["trailers"].as_array() {
        let trailers = trailers.iter().map(|t| {
            let mut trailer = t.clone();
            trailer["poster"] = listed(&t["poster"]);
            trailer
        });
        art["trailers"] = trailers.collect();
    }
    document["user"] = user;
    missing
}

/// Playtime the player typed over what was counted.
#[derive(Default)]
pub struct Played {
    pub seconds: Option<u64>,
    pub sessions: Option<u32>,
    /// How many days ago, and the day itself.
    pub last: Option<(Option<i64>, Option<String>)>,
}

impl Played {
    pub fn of(user: &Value) -> Played {
        let last = user["lastPlayedOverride"].as_str();
        let last = last.and_then(|at| chrono::DateTime::parse_from_rfc3339(at).ok());
        Played {
            seconds: user["playtimeSecondsOverride"].as_u64(),
            sessions: user["playCountOverride"]
                .as_u64()
                .map(|n| u32::try_from(n).unwrap_or(u32::MAX)),
            last: last.map(|at| {
                let days = chrono::Utc::now().signed_duration_since(at).num_days();
                let day = at.with_timezone(&chrono::Local).date_naive();
                (Some(days.max(0)), Some(day.to_string()))
            }),
        }
    }
}

/// The two double-size pictures the launcher keeps beside the listed ones, found by size.
pub fn doubles(folder: &Path) -> [Option<std::path::PathBuf>; 2] {
    const SIZES: [(u32, u32); 2] = [(1232, 706), (3840, 1240)];
    let mut found = [None, None];
    for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = file.path();
        let size = image::ImageReader::open(&path)
            .ok()
            .and_then(|r| r.with_guessed_format().ok())
            .and_then(|r| r.into_dimensions().ok());
        if let Some(at) = SIZES.iter().position(|s| Some(*s) == size) {
            found[at].get_or_insert(path);
        }
        if found.iter().all(Option::is_some) {
            break;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(user: Value) -> Value {
        json!({
            "metadata": { "description": "Store", "genres": ["RPG"], "tags": [] },
            "artwork": {
                "images": [{ "kind": "Poster", "localPath": "g/store.jpg" }],
                "logo": { "localPath": "g/logo.png" },
                "screenshots": [{ "full": { "remoteUrl": "https://example.test/1.jpg" } }],
                "trailers": [],
            },
            "user": user,
        })
    }

    #[test]
    fn only_what_the_player_set_goes_over_the_store() {
        let mut document = record(json!({
            "description": "Mine",
            "genres": [],
            "releasedOn": "2020-02-03",
            "cover": { "kind": "local", "path": "g/user/a.png" },
        }));
        assert!(apply(&mut document).is_empty());
        assert_eq!(document["metadata"]["description"], "Mine");
        assert_eq!(document["metadata"]["genres"], json!([]));
        assert_eq!(document["metadata"]["releasedOn"], "2020-02-03T12:00:00Z");
        assert_eq!(
            document["artwork"]["images"][0]["localPath"],
            "g/user/a.png"
        );
        assert_eq!(document["artwork"]["images"][0][OWN], true);
        assert_eq!(document["artwork"]["logo"]["localPath"], "g/logo.png");
        assert_eq!(
            document["artwork"]["screenshots"].as_array().unwrap().len(),
            1
        );
        assert_eq!(document["user"]["description"], "Mine");
    }

    #[test]
    fn a_web_picture_not_fetched_yet_leaves_the_stores_on() {
        let url = "https://example.test/never-fetched-by-any-test.png";
        let mut document = record(json!({ "logo": { "kind": "remote", "url": url } }));
        assert_eq!(apply(&mut document), [url]);
        assert_eq!(document["artwork"]["logo"]["localPath"], "g/logo.png");
    }

    #[test]
    fn typed_playtime_stands_in_for_the_count() {
        let played = Played::of(&json!({
            "playtimeSecondsOverride": 7200,
            "lastPlayedOverride": "2024-05-16T12:00:00Z",
        }));
        assert_eq!((played.seconds, played.sessions), (Some(7200), None));
        assert_eq!(played.last.unwrap().1.as_deref(), Some("2024-05-16"));
        assert!(Played::of(&Value::Null).last.is_none());
    }

    #[test]
    fn a_record_without_details_is_left_alone() {
        let mut document = json!({ "user": { "description": "Mine" } });
        apply(&mut document);
        assert_eq!(document, json!({ "user": { "description": "Mine" } }));
    }
}
