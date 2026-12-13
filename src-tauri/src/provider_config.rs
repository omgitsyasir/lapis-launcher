//! The Steam Web API key of the `lapis-meta-steam` provider.
//!
//! Decision: the engine has no channel to hand settings to a sidecar, and it clears the
//! sidecar's environment, so an environment variable cannot work. `lapis-meta-steam` reads
//! `config.json` (`{"webApiKey": "<32 hex>"}`; empty or null means no key) from its own data
//! folder, `<engine data dir>/extension-data/lapis-meta-steam/`. The launcher writes that
//! file and it is the single source of truth. An OS keyring copy would be unreadable by the
//! sidecar, so none is kept.
//!
//! The key is write-only: nothing here returns it, `SecretKey` has no `Serialize` and a
//! redacting `Debug`, and nothing logs the key or the file's contents. On unix the file is
//! `0o600`; on Windows it relies on the per-user AppData folder's ACL.

use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

use lapis_engine::EngineError;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::library_edit::error;

pub const STEAM_EXTENSION: &str = "lapis-meta-steam";
const KEY_MEMBER: &str = "webApiKey";
const FILE: &str = "config.json";

/// A key as typed. Cannot be printed or serialized.
pub struct SecretKey(String);

impl SecretKey {
    pub fn new(key: String) -> Self {
        Self(key)
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey(<redacted>)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderKeyStatus {
    pub configured: bool,
}

pub fn config_path(data_dir: &Path) -> PathBuf {
    data_dir
        .join("extension-data")
        .join(STEAM_EXTENSION)
        .join(FILE)
}

fn is_key(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether a valid key is set. A missing or unreadable file means no.
pub fn key_status(data_dir: &Path) -> ProviderKeyStatus {
    let configured = std::fs::read_to_string(config_path(data_dir))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.get(KEY_MEMBER)?.as_str().map(is_key))
        .unwrap_or(false);
    ProviderKeyStatus { configured }
}

fn unreadable() -> EngineError {
    error(
        "providers.configUnreadable",
        "The provider's config file could not be read; it was left as it is.",
    )
}

fn write_failed() -> EngineError {
    error("providers.writeFailed", "The key could not be saved.")
}

fn existing(path: &Path) -> Result<Map<String, Value>, EngineError> {
    match std::fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(map)) => Ok(map),
            _ => Err(unreadable()),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Map::new()),
        Err(_) => Err(unreadable()),
    }
}

fn write_atomically(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(folder)?;
    let temp = folder.join(format!("{FILE}.tmp"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = (|| {
        let mut file = options.open(&temp)?;
        #[cfg(unix)]
        file.set_permissions(
            <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o600),
        )?;
        file.write_all(bytes)?;
        file.sync_all()
    })();
    if let Err(e) = written.and_then(|()| std::fs::rename(&temp, path)) {
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }
    Ok(())
}

/// Sets the key; an empty one clears it. Other members of the file are kept.
pub fn set_steam_key(data_dir: &Path, key: SecretKey) -> Result<(), EngineError> {
    let text = key.0.trim();
    let value = if text.is_empty() {
        Value::Null
    } else if is_key(text) {
        Value::String(text.to_owned())
    } else {
        return Err(error(
            "providers.invalidKey",
            "A Steam Web API key is 32 letters and digits (0-9, A-F).",
        ));
    };
    let path = config_path(data_dir);
    let mut members = existing(&path)?;
    members.insert(KEY_MEMBER.to_owned(), value);
    let bytes = serde_json::to_vec_pretty(&Value::Object(members)).map_err(|_| write_failed())?;
    write_atomically(&path, &bytes).map_err(|_| write_failed())
}

#[cfg(test)]
#[path = "provider_config_tests.rs"]
mod tests;
