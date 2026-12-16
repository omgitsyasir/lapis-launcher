//! Sync instances (remotes), their extension processes and the guarded `remote_call`. The
//! generic `extension_call` is deliberately not a command: the window may only reach the five
//! methods of a remote that `remote_call` allows.

use lapis_engine::{Dataset, EngineError, ExtensionProcessDto, RemoteDto};
use serde_json::{Map, Value};
use tauri::State;

use crate::engine::EngineState;
use crate::host_params::{providers_from, OauthProviders};
use crate::open_url;
use crate::remote_schema::{self, RemoteSchemaDto};

/// The only methods of a remote the window may call.
pub(crate) const REMOTE_METHODS: [&str; 5] = ["authorize", "test", "unlock", "lock", "status"];

/// Refuses any method outside [`REMOTE_METHODS`] before the engine is reached.
pub(crate) fn check_remote_method(method: &str) -> Result<(), EngineError> {
    if REMOTE_METHODS.contains(&method) {
        return Ok(());
    }
    Err(not_allowed(
        "that method of a sync remote is not available to the window",
    ))
}

/// Refuses a call unless remote `remote_id` exists and is served by `extension_id`, so the
/// window cannot reach another extension through a remote id that is not its own. Each item
/// is a remote's id and the id of the extension that serves it.
pub(crate) fn check_remote_owner<'a>(
    remotes: impl IntoIterator<Item = (&'a str, &'a str)>,
    extension_id: &str,
    remote_id: &str,
) -> Result<(), EngineError> {
    if remotes
        .into_iter()
        .any(|(remote, extension)| remote == remote_id && extension == extension_id)
    {
        return Ok(());
    }
    Err(EngineError {
        code: "sync.remoteNotFound",
        message: "that sync remote does not exist for this extension".to_owned(),
        notices: Vec::new(),
        data: None,
    })
}

fn not_allowed(message: &str) -> EngineError {
    EngineError {
        code: "extension.callNotAllowed",
        message: message.to_owned(),
        notices: Vec::new(),
        data: None,
    }
}

/// The call's params with `remoteId` set; `null` is read as no params, other shapes are refused.
pub(crate) fn with_remote_id(params: Value, remote_id: &str) -> Result<Value, EngineError> {
    let mut object = match params {
        Value::Null => Map::new(),
        Value::Object(object) => object,
        _ => return Err(not_allowed("the params of a remote call are an object")),
    };
    object.insert("remoteId".to_owned(), Value::String(remote_id.to_owned()));
    Ok(Value::Object(object))
}

#[tauri::command]
pub async fn remotes(state: State<'_, EngineState>) -> Result<Vec<RemoteDto>, EngineError> {
    state.engine()?.remotes().await
}

#[tauri::command]
pub async fn add_remote(
    state: State<'_, EngineState>,
    extension_id: String,
    config: Value,
    name: Option<String>,
) -> Result<RemoteDto, EngineError> {
    state
        .engine()?
        .add_remote(&extension_id, config, name)
        .await
}

#[tauri::command]
pub async fn update_remote(
    state: State<'_, EngineState>,
    remote_id: String,
    config: Value,
) -> Result<RemoteDto, EngineError> {
    state.engine()?.update_remote(&remote_id, config).await
}

#[tauri::command]
pub async fn rename_remote(
    state: State<'_, EngineState>,
    remote_id: String,
    name: String,
) -> Result<RemoteDto, EngineError> {
    state.engine()?.rename_remote(&remote_id, &name).await
}

#[tauri::command]
pub async fn set_remote_datasets(
    state: State<'_, EngineState>,
    remote_id: String,
    datasets: Vec<Dataset>,
) -> Result<RemoteDto, EngineError> {
    state
        .engine()?
        .set_remote_datasets(&remote_id, datasets)
        .await
}

#[tauri::command]
pub async fn remove_remote(
    state: State<'_, EngineState>,
    remote_id: String,
) -> Result<(), EngineError> {
    state.engine()?.remove_remote(&remote_id).await
}

#[tauri::command]
pub async fn extension_processes(
    state: State<'_, EngineState>,
) -> Result<Vec<ExtensionProcessDto>, EngineError> {
    state.engine()?.extension_processes().await
}

/// Calls `authorize`, `test`, `unlock`, `lock` or `status` of one instance. Params and
/// results carry secrets (passphrases, tokens), so they are never logged here.
#[tauri::command]
pub async fn remote_call(
    state: State<'_, EngineState>,
    extension_id: String,
    remote_id: String,
    method: String,
    params: Value,
) -> Result<Value, EngineError> {
    check_remote_method(&method)?;
    let params = with_remote_id(params, &remote_id)?;
    let engine = state.engine()?;
    let remotes = engine.remotes().await?;
    let pairs = remotes
        .iter()
        .map(|r| (r.remote_id.as_str(), r.extension_id.as_str()));
    check_remote_owner(pairs, &extension_id, &remote_id)?;
    engine.extension_call(&extension_id, &method, params).await
}

/// Which OAuth providers this build has a client id for. Booleans only, never the ids.
#[tauri::command]
pub async fn oauth_providers() -> OauthProviders {
    providers_from(crate::host_params::build_env)
}

/// The instance schema of an installed `Remote` extension, read from its manifest. Read-only.
#[tauri::command]
pub async fn remote_schema(
    state: State<'_, EngineState>,
    extension_id: String,
) -> Result<RemoteSchemaDto, EngineError> {
    let overview = state.engine()?.extensions().await?;
    let extension = overview
        .extensions
        .iter()
        .find(|e| e.id == extension_id)
        .ok_or_else(|| EngineError {
            code: "extension.notFound",
            message: "that extension is not installed".to_owned(),
            notices: Vec::new(),
            data: None,
        })?;
    remote_schema::read(extension)
}

/// Opens an `https://` address (a sign-in page) in the system browser. Anything else is `url.invalid`.
#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), EngineError> {
    open_url::open_url(&url)
}

#[cfg(test)]
#[path = "sync_remotes_tests.rs"]
mod tests;
