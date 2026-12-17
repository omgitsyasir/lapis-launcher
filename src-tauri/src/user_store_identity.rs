//! Changes the ids of a store identity without losing the rest of it. Pure: the engine
//! keeps it (see `commands::user_identity`).

use lapis_engine::{EngineError, StoreIdentity};
use serde::Deserialize;

use crate::identity::account_of;
use crate::library_edit::error;

/// What the window passes to `set_store_identity`: the per-user path values of one store.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreIdentityInput {
    pub platform: String,
    pub user_id: String,
    #[serde(default)]
    pub account_id: Option<String>,
}

/// `input` as it may be stored. A `steam` user id must be the Steam ID64 of a personal
/// account, and an absent `account_id` is derived from it. Other platforms pass as they are.
pub fn checked(mut input: StoreIdentityInput) -> Result<StoreIdentityInput, EngineError> {
    if !input.platform.eq_ignore_ascii_case("steam") {
        return Ok(input);
    }
    let id = input.user_id.as_str();
    let account = id
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| id.parse::<u64>().ok().and_then(account_of))
        .flatten();
    let Some(account) = account else {
        return Err(error(
            "identity.invalid",
            "That is not a Steam ID64 of a personal account.",
        ));
    };
    input.account_id.get_or_insert_with(|| account.to_string());
    Ok(input)
}

/// `current` with the ids of `input`. Both ids are replaced, so an absent `account_id`
/// clears one that belonged to the old user id. Every other field is kept.
pub fn merge(current: Option<StoreIdentity>, input: StoreIdentityInput) -> StoreIdentity {
    let mut identity = current.unwrap_or_else(|| StoreIdentity {
        platform: input.platform,
        ..StoreIdentity::default()
    });
    identity.user_id = input.user_id;
    identity.account_id = input.account_id;
    identity
}

#[cfg(test)]
#[path = "user_store_identity_tests.rs"]
mod tests;
