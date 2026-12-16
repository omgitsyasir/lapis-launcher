//! The Steam Web API key as an older launcher stored it, and its move to the engine.
//!
//! Older launchers wrote `{"webApiKey": "<32 hex>"}` to
//! `<data>/extension-data/lapis-meta-steam/config.json`. Since lapis-core v0.1.0-beta.7 the
//! engine keeps extension config in `<data>/.lapis/extension-config.json` and secrets in the
//! system keychain, and never writes that folder's `config.json`. So the file is only ever the
//! old launcher's, and it is read whenever it holds a valid key.
//!
//! The key is carried over with `set_extension_config`: as a plain setting when the schema's
//! `webApiKey` is plain, into the keychain when it is `format: "secret"`. Once the engine holds
//! a key, `webApiKey` is stripped from the legacy file (its other members stay; lapis-meta-steam
//! reads that file as a fallback). Any other outcome keeps it, so nothing is lost and
//! the move is tried again at the next start (also once lapis-meta-steam declares the
//! secret). The key is never logged, serialised or returned: [`SecretKey`] has no
//! `Serialize` and a redacting `Debug`.

use std::fmt;
use std::path::{Path, PathBuf};

use lapis_engine::LapisEngine;
use serde_json::{Map, Value};

pub const STEAM_EXTENSION: &str = "lapis-meta-steam";
const KEY_MEMBER: &str = "webApiKey";
const FILE: &str = "config.json";
/// Next to the legacy file: the "enter it again" notice was shown.
const SHOWN_MARKER: &str = "config.json.notice-shown";
const NOT_FOUND: &str = "extension.notFound";
const KEYCHAIN_UNAVAILABLE: &str = "extension.secretStoreUnavailable";

const NOTICE: &str = "Your Steam Web API key could not be carried over; enter it again in \
Extensions when lapis-meta-steam offers the setting.";

const RETRY_NOTICE: &str = "Your Steam Web API key could not be saved to the system keychain; \
Lapis will try again the next time it starts.";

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
    /// A plain `webApiKey` setting: the key is stored in the config.
    Store,
    /// A `format: "secret"` setting: the key goes to the keychain.
    Secret,
    /// No schema, or no `webApiKey` in it.
    Unsupported,
}

/// How the move ended. The key is in no variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Stored now; the legacy file may go.
    Kept,
    /// The engine already holds a key; nothing was written.
    AlreadyStored,
    /// The keychain could not be used.
    KeychainUnavailable,
    /// The engine refused it for another reason.
    Failed,
    /// The extension has no `webApiKey` setting (or is not installed).
    Unsupported,
}

fn legacy_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("extension-data").join(STEAM_EXTENSION)
}

fn config_path(data_dir: &Path) -> PathBuf {
    legacy_dir(data_dir).join(FILE)
}

fn marker_path(data_dir: &Path) -> PathBuf {
    legacy_dir(data_dir).join(SHOWN_MARKER)
}

fn is_key(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The key of a legacy file; `None` for no file or one without a valid key.
pub fn read_legacy(data_dir: &Path) -> Option<SecretKey> {
    let path = config_path(data_dir);
    if !std::fs::metadata(&path).is_ok_and(|m| m.is_file()) {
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

/// Stores the key unless the engine already holds one.
async fn keep(engine: &LapisEngine, key: &SecretKey) -> Outcome {
    let current = match engine.extension_config(STEAM_EXTENSION).await {
        Ok(current) => current,
        Err(error) if error.code == NOT_FOUND => return Outcome::Unsupported,
        Err(_) => return Outcome::Failed,
    };
    let secret = format!("/{KEY_MEMBER}");
    let stored = current.secrets_set.contains(&secret)
        || current.value.get(KEY_MEMBER).is_some_and(Value::is_string);
    if stored {
        return Outcome::AlreadyStored;
    }
    if plan(current.schema.as_ref()) == KeyPlan::Unsupported {
        return Outcome::Unsupported;
    }
    // The engine replaces the whole config. Secrets left out are untouched.
    let mut members: Map<String, Value> = match current.value {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    members.insert(KEY_MEMBER.to_owned(), Value::String(key.0.clone()));
    match engine
        .set_extension_config(STEAM_EXTENSION, Value::Object(members))
        .await
    {
        Ok(()) => Outcome::Kept,
        Err(error) if error.code == KEYCHAIN_UNAVAILABLE => Outcome::KeychainUnavailable,
        Err(_) => Outcome::Failed,
    }
}

/// The "enter it again" notice, once: a marker next to the legacy file records it was shown.
fn notice_once(data_dir: &Path) -> Option<String> {
    let marker = marker_path(data_dir);
    if marker.exists() {
        return None;
    }
    // Best effort: without the marker the notice shows again next start.
    let _ = std::fs::write(&marker, b"");
    Some(NOTICE.to_owned())
}

/// Removes `webApiKey` from the legacy file and keeps its other members. lapis-meta-steam
/// falls back to that key when no secret is set, so a key left there would come back after
/// the player clears the setting. A file left with no members is deleted.
pub(crate) fn strip_legacy_key(data_dir: &Path) -> std::io::Result<()> {
    let path = config_path(data_dir);
    let bytes = std::fs::read(&path)?;
    let mut members = match serde_json::from_slice::<Value>(&bytes) {
        Ok(Value::Object(map)) => map,
        _ => return Ok(()),
    };
    if members.remove(KEY_MEMBER).is_none() {
        return Ok(());
    }
    if members.is_empty() {
        return std::fs::remove_file(&path);
    }
    let text = serde_json::to_vec_pretty(&Value::Object(members)).map_err(std::io::Error::other)?;
    std::fs::write(&path, text)
}

/// Carries the key into the engine when it can. Strips it from the legacy file (and removes
/// the notice marker) only once the engine holds a key. Returns a notice when one is needed.
pub async fn migrate(engine: &LapisEngine, data_dir: &Path, key: SecretKey) -> Option<String> {
    match keep(engine, &key).await {
        Outcome::Kept | Outcome::AlreadyStored => {
            // Best effort: a key that stays is found already stored at the next start.
            let _ = strip_legacy_key(data_dir);
            let _ = std::fs::remove_file(marker_path(data_dir));
            None
        }
        Outcome::KeychainUnavailable | Outcome::Failed => Some(RETRY_NOTICE.to_owned()),
        Outcome::Unsupported => notice_once(data_dir),
    }
}

#[cfg(test)]
#[path = "legacy_provider_key_tests.rs"]
mod tests;
