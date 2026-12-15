//! The player's fake Steam identity: what the emulator's `configs.user.ini` says and what
//! `{StoreUserId}` save paths resolve to. Pure: the engine keeps it (see `identity_store`).
//! Only the language, which `StoreIdentity` has no field for, lives in the launcher's own
//! `emulator-prefs.json`.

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

pub const DEFAULT_NAME: &str = "Player";
pub const DEFAULT_LANGUAGE: &str = "english";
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

/// The default made on first use: a random id and the name `Player`.
pub fn fresh() -> Identity {
    let account = new_account(*Uuid::new_v4().as_bytes());
    Identity {
        account_name: DEFAULT_NAME.to_owned(),
        steam_id64: steam_id_from_account(account).to_string(),
        language: DEFAULT_LANGUAGE.to_owned(),
        generated: true,
    }
}

/// A new fake id with the name and language kept; an explicit player action.
pub fn regenerated(current: &Identity) -> Identity {
    Identity {
        steam_id64: fresh().steam_id64,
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
        // A default nobody chose stays nameless, so it reads back as `generated`.
        display_name: (!identity.generated).then(|| identity.account_name.clone()),
    }
}

/// The identity the engine keeps, with the launcher's `language`. `None` when its user id
/// is not a Steam ID64 of a personal account.
pub fn from_store_identity(store: &StoreIdentity, language: &str) -> Option<Identity> {
    let id = store.user_id.trim();
    let digits = !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
    if !digits || id.parse::<u64>().ok().and_then(account_of).is_none() {
        return None;
    }
    let name = store.display_name.clone().filter(|n| !n.trim().is_empty());
    Some(Identity {
        generated: name.is_none(),
        account_name: name.unwrap_or_else(|| DEFAULT_NAME.to_owned()),
        steam_id64: id.to_owned(),
        language: language.to_owned(),
    })
}

#[cfg(test)]
#[path = "identity_tests.rs"]
mod tests;
