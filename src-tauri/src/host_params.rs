//! Host-owned parameters for extension processes. This is the ONE place that builds and sends
//! `set_extension_host_params`. Every send replaces the whole set: each extension id holds its
//! complete params object here, and one call per id goes to the engine.
//!
//! The values (OAuth client ids and secrets, the Discord application id) are never logged and never put in an error, an
//! event or a DTO. A failed send is logged by extension id and error code only.

use std::collections::BTreeMap;

use lapis_engine::LapisEngine;
use serde::Serialize;
use serde_json::{json, Map, Value};
use tauri::{AppHandle, Manager, Runtime};

use crate::engine::EngineState;

/// The remote store extension and the providers it can sign in to.
pub const REMOTE_STORE_ID: &str = "lapis-remote-store";

/// The Discord presence extension; its only host param is the build's application id.
pub const DISCORD_ID: &str = "lapis-discord";

/// The whole params object of each extension, by extension id.
pub type HostParams = BTreeMap<String, Map<String, Value>>;

/// Which providers have a client id in this build. Booleans only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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

/// The build-time value of one of the six variables; `option_env!` needs literal names.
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

fn present(lookup: &impl Fn(&str) -> Option<String>, name: &str) -> Option<String> {
    lookup(name).filter(|value| !value.is_empty())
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

/// `{oauthClients: {provider: {clientId, clientSecret?}}}`, only for providers with a client id;
/// `None` when there is none.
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

/// `{launcherVisible, applicationId?}`: always sent; the id only when the build has one.
fn discord_params(
    lookup: &impl Fn(&str) -> Option<String>,
    launcher_visible: bool,
) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("launcherVisible".to_owned(), json!(launcher_visible));
    if let Some(id) = present(lookup, "LAPIS_DISCORD_APP_ID") {
        params.insert("applicationId".to_owned(), json!(id));
    }
    params
}

/// The whole `lapis-discord` params alone, for a change of `launcherVisible`.
pub fn build_discord(
    lookup: impl Fn(&str) -> Option<String>,
    launcher_visible: bool,
) -> HostParams {
    let mut all = HostParams::new();
    all.insert(
        DISCORD_ID.to_owned(),
        discord_params(&lookup, launcher_visible),
    );
    all
}

/// Every extension's params for a lookup of build-time values. Another extension's entry
/// (a later phase) is added here without touching the others.
pub fn build(lookup: impl Fn(&str) -> Option<String>, launcher_visible: bool) -> HostParams {
    let mut all = HostParams::new();
    if let Some(params) = remote_store_params(&lookup) {
        all.insert(REMOTE_STORE_ID.to_owned(), params);
    }
    all.insert(
        DISCORD_ID.to_owned(),
        discord_params(&lookup, launcher_visible),
    );
    all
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

/// Once, after the engine opens: sends every extension's params (`lapis-discord` always), then
/// lets `launcher_visible` re-send the Discord params when the window's visibility changes.
pub fn send_after_open<R: Runtime>(app: &AppHandle<R>) {
    let visible = crate::launcher_visible::current(app);
    let all = build(build_env, visible);
    let Some(state) = app.try_state::<EngineState>() else {
        return;
    };
    let Ok(engine) = state.engine().cloned() else {
        return;
    };
    let watcher = app.clone();
    tauri::async_runtime::spawn(async move {
        send(&engine, all).await;
        crate::launcher_visible::watch(watcher, engine, visible).await;
    });
}

#[cfg(test)]
#[path = "host_params_tests.rs"]
mod tests;
