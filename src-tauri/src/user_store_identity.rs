//! Changes the ids of a store identity without losing the rest of it. Pure: the engine
//! keeps it (see `commands::user_identity`).

use lapis_engine::StoreIdentity;
use serde::Deserialize;

/// What the window passes to `set_store_identity`: the per-user path values of one store.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreIdentityInput {
    pub platform: String,
    pub user_id: String,
    #[serde(default)]
    pub account_id: Option<String>,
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
