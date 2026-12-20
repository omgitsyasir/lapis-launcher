//! Pure helpers for guarded sync remote calls. The window may only reach the five
//! methods of a remote listed in [`REMOTE_METHODS`].

use lapis_engine::EngineError;
use serde_json::{Map, Value};

use crate::error::engine_error;

/// The only methods of a remote the window may call.
pub const REMOTE_METHODS: [&str; 5] = ["authorize", "test", "unlock", "lock", "status"];

fn not_allowed(message: &str) -> EngineError {
    engine_error("extension.callNotAllowed", message)
}

/// Refuses any method outside [`REMOTE_METHODS`] before the engine is reached.
pub fn check_remote_method(method: &str) -> Result<(), EngineError> {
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
pub fn check_remote_owner<'a>(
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
    Err(engine_error(
        "sync.remoteNotFound",
        "that sync remote does not exist for this extension",
    ))
}

/// The call's params with `remoteId` set; `null` is read as no params, other shapes are refused.
pub fn with_remote_id(params: Value, remote_id: &str) -> Result<Value, EngineError> {
    let mut object = match params {
        Value::Null => Map::new(),
        Value::Object(object) => object,
        _ => return Err(not_allowed("the params of a remote call are an object")),
    };
    object.insert("remoteId".to_owned(), Value::String(remote_id.to_owned()));
    Ok(Value::Object(object))
}

#[cfg(test)]
#[path = "sync_remotes_tests.rs"]
mod tests;
