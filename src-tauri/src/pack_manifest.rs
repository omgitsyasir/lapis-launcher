//! What an installed overlay pack replaces and adds, read from its manifest for display and
//! for finding the files it targets. The engine checks the pack again when it applies it.

use std::path::Path;

use lapis_extensions::MANIFEST_NAME;
use serde::{Deserialize, Serialize};

const MAX_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackRules {
    pub replace_targets: Vec<String>,
    pub adds: Vec<String>,
    /// False when the manifest was missing or not understood; the lists are then empty.
    pub readable: bool,
}

#[derive(Deserialize, Default)]
struct Raw {
    #[serde(default)]
    overlay: Option<Overlay>,
}

#[derive(Deserialize, Default)]
struct Overlay {
    #[serde(default)]
    replace: Vec<Replace>,
    #[serde(default)]
    add: Vec<Add>,
}

#[derive(Deserialize)]
struct Replace {
    target: String,
}

#[derive(Deserialize)]
struct Add {
    path: String,
    #[serde(default)]
    beside: Option<String>,
}

fn shown(add: Add) -> String {
    let dir = add
        .beside
        .as_deref()
        .and_then(|beside| beside.rsplit_once('/'))
        .map(|(dir, _)| dir);
    match dir {
        Some(dir) if !dir.is_empty() => format!("{dir}/{}", add.path),
        _ => add.path,
    }
}

pub fn parse(bytes: &[u8]) -> PackRules {
    let Ok(raw) = serde_json::from_slice::<Raw>(bytes) else {
        return PackRules::default();
    };
    let overlay = raw.overlay.unwrap_or_default();
    // Two adds beside libraries in the same folder land on the same path; show it once.
    let mut adds: Vec<String> = Vec::new();
    for path in overlay.add.into_iter().map(shown) {
        if !adds.contains(&path) {
            adds.push(path);
        }
    }
    PackRules {
        replace_targets: overlay.replace.into_iter().map(|r| r.target).collect(),
        adds,
        readable: true,
    }
}

/// Never an error: a pack that cannot be read has no rules to show.
pub fn read_overlay_rules(folder: &str) -> PackRules {
    let path = Path::new(folder).join(MANIFEST_NAME);
    let small = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES);
    if !small {
        return PackRules::default();
    }
    std::fs::read(&path)
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_are_read_and_beside_becomes_a_folder() {
        let json = br#"{"overlay":{"replace":[{"target":"steam_api64.dll","source":"x"}],
            "add":[{"path":"n.txt","source":"y","beside":"bin/steam_api64.dll"},{"path":"m.txt","source":"y"}]}}"#;
        let rules = parse(json);
        assert!(rules.readable);
        assert_eq!(rules.replace_targets, vec!["steam_api64.dll"]);
        assert_eq!(rules.adds, vec!["bin/n.txt", "m.txt"]);
    }

    #[test]
    fn adds_that_land_on_the_same_path_are_shown_once() {
        let json = br#"{"overlay":{"add":[
            {"path":"n.txt","source":"y","beside":"steam_api.dll"},
            {"path":"n.txt","source":"y","beside":"steam_api64.dll"}]}}"#;
        assert_eq!(parse(json).adds, vec!["n.txt"]);
    }

    #[test]
    fn garbage_and_missing_files_give_empty_rules() {
        assert_eq!(parse(b"nope"), PackRules::default());
        assert_eq!(read_overlay_rules("no/such/folder"), PackRules::default());
    }
}
