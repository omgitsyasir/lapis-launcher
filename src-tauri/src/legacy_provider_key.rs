//! The Steam Web API key as an older launcher stored it, and its one-time move to the engine.
//!
//! Older launchers wrote `{"webApiKey": "<32 hex>"}` to
//! `<data>/extension-data/lapis-meta-steam/config.json`. The engine now owns that file: it
//! writes it read-only before every sidecar start, from the config it stores. So a read-only
//! `config.json` is never legacy, which makes the migration run at most once.
//!
//! The key is carried over with `set_extension_config` only when the extension's schema has a
//! `webApiKey` that is not `format: "secret"`. A secret is never stored (the engine strips it
//! until it has a setup channel), so then the key is dropped and the player is told once.
//! The key is never logged, serialised or returned: [`SecretKey`] has no `Serialize` and a
//! redacting `Debug`.

use std::fmt;
use std::path::{Path, PathBuf};

use lapis_engine::LapisEngine;
use serde_json::{Map, Value};

pub const STEAM_EXTENSION: &str = "lapis-meta-steam";
const KEY_MEMBER: &str = "webApiKey";
const FILE: &str = "config.json";

const NOTICE: &str = "Your Steam Web API key could not be carried over; enter it again in \
Extensions when lapis-meta-steam offers the setting.";

/// A key as read. Cannot be printed or serialized.
pub struct SecretKey(String);

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey(<redacted>)")
    }
}

/// What the extension's schema allows for the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyPlan {
    /// A plain `webApiKey` setting: the key can be stored.
    Store,
    /// A `format: "secret"` setting: the engine would strip it.
    Secret,
    /// No schema, or no `webApiKey` in it.
    Unsupported,
}

fn config_path(data_dir: &Path) -> PathBuf {
    data_dir
        .join("extension-data")
        .join(STEAM_EXTENSION)
        .join(FILE)
}

fn is_key(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_legacy_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && !m.permissions().readonly())
}

/// The key of a legacy file; call before the engine opens. `None` for no file, a read-only
/// one (the engine's), or one without a valid key.
pub fn read_legacy(data_dir: &Path) -> Option<SecretKey> {
    let path = config_path(data_dir);
    if !is_legacy_file(&path) {
        return None;
    }
    let value: Value = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
    let key = value.get(KEY_MEMBER)?.as_str()?.trim();
    is_key(key).then(|| SecretKey(key.to_owned()))
}

pub fn plan(schema: Option<&Value>) -> KeyPlan {
    let property = schema
        .and_then(|s| s.get("properties"))
        .and_then(|p| p.get(KEY_MEMBER));
    match property {
        None => KeyPlan::Unsupported,
        Some(p) if p.get("format").and_then(Value::as_str) == Some("secret") => KeyPlan::Secret,
        Some(_) => KeyPlan::Store,
    }
}

/// Stores the key when the schema allows it. Returns whether it was kept.
async fn keep(engine: &LapisEngine, key: &SecretKey) -> bool {
    let Ok(current) = engine.extension_config(STEAM_EXTENSION).await else {
        return false;
    };
    if plan(current.schema.as_ref()) != KeyPlan::Store {
        return false;
    }
    let mut members: Map<String, Value> = match current.value {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    members.insert(KEY_MEMBER.to_owned(), Value::String(key.0.clone()));
    engine
        .set_extension_config(STEAM_EXTENSION, Value::Object(members))
        .await
        .is_ok()
}

/// Carries the key into the engine when it can, then removes the legacy file. Returns a
/// notice for the player when the key could not be kept.
pub async fn migrate(engine: &LapisEngine, data_dir: &Path, key: SecretKey) -> Option<String> {
    let kept = keep(engine, &key).await;
    let path = config_path(data_dir);
    if is_legacy_file(&path) {
        // Best effort: a file that stays is read again next start, never written.
        let _ = std::fs::remove_file(&path);
    }
    (!kept).then(|| NOTICE.to_owned())
}

#[cfg(test)]
#[path = "legacy_provider_key_tests.rs"]
mod tests;
