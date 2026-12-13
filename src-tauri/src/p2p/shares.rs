//! The daemon's `shares` list, edited as plain JSON so unknown entries and fields survive,
//! and the rules for when a share may stand (DESIGN 5e). Nothing here writes
//! `allowAllTrusted`.

use std::path::Path;

use lapis_engine::GameState;
use serde_json::{json, Value};

/// A friend may pull for seven days after an offer.
pub const EXPIRY_SECS: u64 = 7 * 24 * 3600;

pub const CHANGED_MESSAGE: &str = "files changed since install; verify or reinstall first";

fn allow(entry: &Value) -> Vec<String> {
    entry
        .get("allow")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn is_named(entry: &Value, name: &str) -> bool {
    entry.get("name").and_then(Value::as_str) == Some(name)
}

fn set_allow(entry: &mut Value, friends: Vec<String>) {
    if let Some(object) = entry.as_object_mut() {
        object.insert("allow".to_owned(), json!(friends));
    }
}

/// Adds `friend` to the share called `name`, which serves `path`; makes the share if needed.
pub fn upsert(shares: &mut Vec<Value>, name: &str, path: &str, friend: &str) {
    match shares.iter_mut().find(|s| is_named(s, name)) {
        Some(entry) => {
            let mut friends = allow(entry);
            if !friends.iter().any(|f| f == friend) {
                friends.push(friend.to_owned());
            }
            if let Some(object) = entry.as_object_mut() {
                object.insert("path".to_owned(), json!(path));
            }
            set_allow(entry, friends);
        }
        None => shares.push(json!({"name": name, "path": path, "allow": [friend]})),
    }
}

/// Takes `friend` out of an entry's allow list. An entry that ends up with nobody allowed, and
/// is not open to every trusted device, is dropped by the caller.
fn without(entry: &mut Value, friend: &str) -> bool {
    let friends = allow(entry);
    if !friends.iter().any(|f| f == friend) {
        return false;
    }
    set_allow(entry, friends.into_iter().filter(|f| f != friend).collect());
    let open = entry.get("allowAllTrusted").and_then(Value::as_bool) == Some(true);
    allow(entry).is_empty() && !open
}

pub fn remove_friend(shares: &mut Vec<Value>, name: &str, friend: &str) {
    shares.retain_mut(|s| !(is_named(s, name) && without(s, friend)));
}

pub fn remove_friend_everywhere(shares: &mut Vec<Value>, friend: &str) {
    shares.retain_mut(|s| !without(s, friend));
}

pub fn remove(shares: &mut Vec<Value>, name: &str) {
    shares.retain(|s| !is_named(s, name));
}

/// The `(share, friend)` pairs offered at least seven days before `now`.
pub fn expired(offers: &[(String, String, u64)], now: u64) -> Vec<(String, String)> {
    offers
        .iter()
        .filter(|(_, _, at)| now.saturating_sub(*at) >= EXPIRY_SECS)
        .map(|(share, friend, _)| (share.clone(), friend.clone()))
        .collect()
}

/// A game that runs or wears an overlay must not be served: its files are not the offered ones.
pub fn must_withdraw(state: GameState, overlay_layers: usize) -> bool {
    matches!(state, GameState::Running | GameState::Suspended) || overlay_layers > 0
}

/// Whether a root `.lapis-vanilla` folder (any case) exists in the install folder.
pub fn has_vanilla(install_dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(install_dir) else {
        return false;
    };
    let folder = entries.flatten().find(|e| {
        e.file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(".lapis-vanilla")
    });
    let Some(folder) = folder else { return false };
    // The engine keeps its own tree.json there after every install; anything else is an overlay.
    match std::fs::read_dir(folder.path()) {
        Ok(inside) => inside.flatten().any(|e| {
            !e.file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("tree.json")
        }),
        Err(_) => true,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Restore {
    /// Serve it again.
    Yes,
    /// Still running or overlaid: look again later.
    Later,
    /// Stays withdrawn, for this reason.
    No(&'static str),
}

/// Decides whether a withdrawn share may stand again. `hash_matches` is only called when the
/// cheaper checks pass, because it hashes the whole install.
pub fn restore_decision(
    state: GameState,
    overlay_layers: usize,
    vanilla_present: bool,
    hash_matches: impl FnOnce() -> bool,
) -> Restore {
    if must_withdraw(state, overlay_layers) {
        Restore::Later
    } else if vanilla_present || !hash_matches() {
        Restore::No(CHANGED_MESSAGE)
    } else {
        Restore::Yes
    }
}

#[cfg(test)]
#[path = "shares_tests.rs"]
mod tests;
