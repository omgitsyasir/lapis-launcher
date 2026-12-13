//! The player's fake Steam identity: what the emulator's `configs.user.ini` says and what
//! `{StoreUserId}` save paths resolve to. The engine has no getter for its `StoreIdentity`,
//! so the launcher keeps its own copy beside the engine's data.

use std::path::{Path, PathBuf};

use lapis_engine::{EngineError, StoreIdentity};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::library_edit::error;

/// The SteamID64 of account number 0 of the public universe.
pub const STEAM_ID_BASE: u64 = 76_561_197_960_265_728;

pub const STEAM_LANGUAGES: &[&str] = &[
    "english",
    "german",
    "french",
    "spanish",
    "latam",
    "italian",
    "japanese",
    "koreana",
    "polish",
    "brazilian",
    "portuguese",
    "russian",
    "schinese",
    "tchinese",
    "turkish",
    "ukrainian",
    "dutch",
    "swedish",
    "danish",
    "norwegian",
    "finnish",
    "czech",
    "hungarian",
    "thai",
    "vietnamese",
    "arabic",
    "greek",
    "romanian",
    "bulgarian",
    "indonesian",
];

const MAX_NAME_CHARS: usize = 32;
const MAX_ACCOUNT: u32 = 0x7fff_ffff;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Identity {
    pub account_name: String,
    pub steam_id64: String,
    pub language: String,
    /// Still the default made on first use, not something the player chose.
    #[serde(default)]
    pub generated: bool,
}

pub fn steam_id_from_account(account: u32) -> u64 {
    STEAM_ID_BASE + u64::from(account)
}

/// The account number of an individual-account id; `None` for anything else or account 0.
pub fn account_of(steam_id: u64) -> Option<u32> {
    let account = steam_id.checked_sub(STEAM_ID_BASE)?;
    u32::try_from(account).ok().filter(|account| *account != 0)
}

/// An account number in `1..=0x7fff_ffff` from random bytes; never 0.
pub fn new_account(seed: [u8; 16]) -> u32 {
    let [a, b, c, d, ..] = seed;
    let number = u32::from_le_bytes([a, b, c, d]);
    number % MAX_ACCOUNT + 1
}

fn fresh(generated: bool) -> Identity {
    let account = new_account(*Uuid::new_v4().as_bytes());
    Identity {
        account_name: "Player".to_owned(),
        steam_id64: steam_id_from_account(account).to_string(),
        language: "english".to_owned(),
        generated,
    }
}

/// A new fake id with the name and language kept; an explicit player action.
pub fn regenerated(current: &Identity) -> Identity {
    Identity {
        steam_id64: fresh(false).steam_id64,
        generated: false,
        ..current.clone()
    }
}

fn invalid(message: &str) -> EngineError {
    error("identity.invalid", message)
}

/// The identity as it will be stored: trimmed, and checked to be safe inside an INI file.
pub fn validate(identity: &Identity) -> Result<Identity, EngineError> {
    let name = identity.account_name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(invalid("The account name is 1 to 32 characters."));
    }
    let unsafe_char = |c: char| c.is_control() || c == '=';
    if name.chars().any(unsafe_char) || name.starts_with(['[', '#', ';']) {
        return Err(invalid(
            "The account name cannot have '=', control characters or start with '[', '#' or ';'.",
        ));
    }
    let id = identity.steam_id64.trim();
    let digits = !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
    if !digits || id.parse::<u64>().ok().and_then(account_of).is_none() {
        return Err(invalid("That is not a Steam ID64 of a personal account."));
    }
    let language = identity.language.trim();
    if !STEAM_LANGUAGES.contains(&language) {
        return Err(invalid("That language is not one Steam knows."));
    }
    Ok(Identity {
        account_name: name.to_owned(),
        steam_id64: id.to_owned(),
        language: language.to_owned(),
        generated: false,
    })
}

pub fn to_store_identity(identity: &Identity) -> StoreIdentity {
    let account = identity
        .steam_id64
        .parse::<u64>()
        .ok()
        .and_then(account_of)
        .map(|account| account.to_string());
    StoreIdentity {
        platform: "steam".to_owned(),
        user_id: identity.steam_id64.clone(),
        account_id: account,
        display_name: Some(identity.account_name.clone()),
    }
}

fn file(dir: &Path) -> PathBuf {
    dir.join("launcher").join("identity.json")
}

fn io(error_: std::io::Error) -> EngineError {
    error(
        "identity.unreadable",
        &format!("The identity file: {error_}"),
    )
}

/// Writes through a temp file so a crash never leaves half an identity.
pub fn save(dir: &Path, identity: &Identity) -> Result<(), EngineError> {
    let path = file(dir);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    let text = serde_json::to_vec_pretty(identity)
        .map_err(|e| error("identity.unreadable", &e.to_string()))?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, text).map_err(io)?;
    std::fs::rename(&temp, &path).map_err(io)
}

/// What is stored, or a default made and stored once, so the id is stable per install.
/// The second value is true when the default was just made.
pub fn load_or_create(dir: &Path) -> Result<(Identity, bool), EngineError> {
    let path = file(dir);
    match std::fs::read(&path) {
        Ok(bytes) => {
            if let Ok(found) = serde_json::from_slice::<Identity>(&bytes) {
                if validate(&found).is_ok() {
                    return Ok((found, false));
                }
            }
            // Keep what was there for the player, and start over.
            let _ = std::fs::rename(&path, path.with_extension("json.bad"));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(io(e)),
    }
    let made = fresh(true);
    save(dir, &made)?;
    Ok((made, true))
}

#[cfg(test)]
#[path = "identity_tests.rs"]
mod tests;
