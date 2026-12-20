//! Host-owned parameters for extension processes. This is the ONE place that builds and sends
//! `set_extension_host_params`. Every send replaces the whole set: each extension id holds its
//! complete params object here, and one call per id goes to the engine.
//!
//! The values (OAuth client ids and secrets, the Discord application id) are never logged and
//! never put in an error, an event or a DTO. A failed send is logged by extension id and error
//! code only.

use std::collections::BTreeMap;

use lapis_engine::{EngineError, LapisEngine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::error::engine_error;

/// The host id under which the launcher persists its own host settings.
pub const HOST_ID: &str = "lapis-launcher";

/// The host-settings key storing a custom Discord Application ID override.
pub const DISCORD_APP_ID_KEY: &str = "discordAppId";

/// The remote store extension and the providers it can sign in to.
pub const REMOTE_STORE_ID: &str = "lapis-remote-store";

/// The Discord presence extension.
pub const DISCORD_ID: &str = "lapis-discord";

/// The whole params object of each extension, by extension id.
pub type HostParams = BTreeMap<String, Map<String, Value>>;

/// Which providers have a client id in this build. Booleans only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthProviders {
    pub gdrive: bool,
    pub onedrive: bool,
    pub dropbox: bool,
}

/// `(provider key, id env name, secret env name)`.
const PROVIDERS: [(&str, &str, &str); 3] = [
    (
        "gdrive",
        "LAPIS_OAUTH_GDRIVE_CLIENT_ID",
        "LAPIS_OAUTH_GDRIVE_CLIENT_SECRET",
    ),
    (
        "onedrive",
        "LAPIS_OAUTH_ONEDRIVE_CLIENT_ID",
        "LAPIS_OAUTH_ONEDRIVE_CLIENT_SECRET",
    ),
    (
        "dropbox",
        "LAPIS_OAUTH_DROPBOX_CLIENT_ID",
        "LAPIS_OAUTH_DROPBOX_CLIENT_SECRET",
    ),
];

/// The build-time value of one of the known env variables; `option_env!` needs literal names.
pub fn build_env(name: &str) -> Option<String> {
    let value = match name {
        "LAPIS_OAUTH_GDRIVE_CLIENT_ID" => option_env!("LAPIS_OAUTH_GDRIVE_CLIENT_ID"),
        "LAPIS_OAUTH_GDRIVE_CLIENT_SECRET" => option_env!("LAPIS_OAUTH_GDRIVE_CLIENT_SECRET"),
        "LAPIS_OAUTH_ONEDRIVE_CLIENT_ID" => option_env!("LAPIS_OAUTH_ONEDRIVE_CLIENT_ID"),
        "LAPIS_OAUTH_ONEDRIVE_CLIENT_SECRET" => option_env!("LAPIS_OAUTH_ONEDRIVE_CLIENT_SECRET"),
        "LAPIS_OAUTH_DROPBOX_CLIENT_ID" => option_env!("LAPIS_OAUTH_DROPBOX_CLIENT_ID"),
        "LAPIS_OAUTH_DROPBOX_CLIENT_SECRET" => option_env!("LAPIS_OAUTH_DROPBOX_CLIENT_SECRET"),
        "LAPIS_DISCORD_APP_ID" => option_env!("LAPIS_DISCORD_APP_ID"),
        _ => None,
    };
    value.map(str::to_owned)
}

fn trimmed_non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn env_or_build_with(
    name: &str,
    runtime: impl Fn(&str) -> Option<String>,
    build: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    trimmed_non_empty(runtime(name)).or_else(|| trimmed_non_empty(build(name)))
}

/// Checks runtime environment first, then falls back to the compile-time `option_env!` value.
pub fn env_or_build(name: &str) -> Option<String> {
    env_or_build_with(name, |k| std::env::var(k).ok(), build_env)
}

/// Resolves `LAPIS_DISCORD_APP_ID` with strict priority:
/// (a) non-empty trimmed `override_id`, then (b)/(c) `lookup("LAPIS_DISCORD_APP_ID")`.
pub fn resolve_discord_app_id(
    override_id: Option<&str>,
    lookup: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    override_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| trimmed_non_empty(lookup("LAPIS_DISCORD_APP_ID")))
}

/// Reads a trimmed, non-empty Discord application ID override from saved host settings.
pub fn extract_discord_override(settings: &Map<String, Value>) -> Option<String> {
    settings
        .get(DISCORD_APP_ID_KEY)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Validates a custom Discord Application ID (15..=24 ASCII digits, or empty/None to clear).
pub fn validate_discord_app_id(raw: Option<&str>) -> Result<Option<String>, EngineError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if (15..=24).contains(&trimmed.len()) && trimmed.bytes().all(|b| b.is_ascii_digit()) {
        Ok(Some(trimmed.to_owned()))
    } else {
        Err(engine_error(
            "discord.invalidAppId",
            "A Discord Application ID must be 15 to 24 digits.",
        ))
    }
}

fn present(lookup: &impl Fn(&str) -> Option<String>, name: &str) -> Option<String> {
    trimmed_non_empty(lookup(name))
}

/// Which providers have a non-empty client id.
pub fn providers_from(lookup: impl Fn(&str) -> Option<String>) -> OauthProviders {
    let has = |index: usize| present(&lookup, PROVIDERS[index].1).is_some();
    OauthProviders {
        gdrive: has(0),
        onedrive: has(1),
        dropbox: has(2),
    }
}

fn remote_store_params(lookup: &impl Fn(&str) -> Option<String>) -> Option<Map<String, Value>> {
    let mut clients = Map::new();
    for (key, id_name, secret_name) in PROVIDERS {
        let Some(client_id) = present(lookup, id_name) else {
            continue;
        };
        let mut client = Map::new();
        client.insert("clientId".to_owned(), json!(client_id));
        if let Some(secret) = present(lookup, secret_name) {
            client.insert("clientSecret".to_owned(), json!(secret));
        }
        clients.insert(key.to_owned(), Value::Object(client));
    }
    if clients.is_empty() {
        return None;
    }
    let mut params = Map::new();
    params.insert("oauthClients".to_owned(), Value::Object(clients));
    Some(params)
}

fn discord_params(
    lookup: &impl Fn(&str) -> Option<String>,
    discord_override: Option<&str>,
    launcher_visible: bool,
) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("launcherVisible".to_owned(), json!(launcher_visible));
    if let Some(id) = resolve_discord_app_id(discord_override, lookup) {
        params.insert("applicationId".to_owned(), json!(id));
    }
    params
}

/// Builds the `lapis-discord` host params alone with an optional Discord application ID override.
pub fn build_discord_with_override(
    lookup: impl Fn(&str) -> Option<String>,
    discord_override: Option<&str>,
    launcher_visible: bool,
) -> HostParams {
    let mut all = HostParams::new();
    all.insert(
        DISCORD_ID.to_owned(),
        discord_params(&lookup, discord_override, launcher_visible),
    );
    all
}

/// Builds every extension's host params with an optional Discord application ID override.
pub fn build_with_discord_override(
    lookup: impl Fn(&str) -> Option<String>,
    discord_override: Option<&str>,
    launcher_visible: bool,
) -> HostParams {
    let mut all = HostParams::new();
    if let Some(params) = remote_store_params(&lookup) {
        all.insert(REMOTE_STORE_ID.to_owned(), params);
    }
    all.insert(
        DISCORD_ID.to_owned(),
        discord_params(&lookup, discord_override, launcher_visible),
    );
    all
}

/// Builds every extension's host params without a custom Discord application ID override.
pub fn build(lookup: impl Fn(&str) -> Option<String>, launcher_visible: bool) -> HostParams {
    build_with_discord_override(lookup, None, launcher_visible)
}

/// Builds the `lapis-discord` host params alone without a custom Discord application ID override.
pub fn build_discord(
    lookup: impl Fn(&str) -> Option<String>,
    launcher_visible: bool,
) -> HostParams {
    build_discord_with_override(lookup, None, launcher_visible)
}

/// Sends the whole set. Logs the extension id and error code of a failure, never a value.
pub async fn send(engine: &LapisEngine, all: HostParams) {
    for (extension_id, params) in all {
        if let Err(error) = engine
            .set_extension_host_params(&extension_id, params)
            .await
        {
            eprintln!(
                "could not send host params for {extension_id}: {}",
                error.code
            );
        }
    }
}

#[cfg(test)]
#[path = "host_params_tests.rs"]
mod tests;
