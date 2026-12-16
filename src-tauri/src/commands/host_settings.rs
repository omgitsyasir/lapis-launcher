//! Synced settings of this launcher (the "Match my other devices" appearance keys).

use std::collections::BTreeMap;

use lapis_engine::EngineError;
use serde_json::{Map, Value};
use tauri::State;

use crate::engine::EngineState;

/// The host id this launcher stores its settings under. Fixed here, never taken from the
/// webview, so a page cannot write another host's settings.
pub const HOST_ID: &str = "lapis-launcher";

#[tauri::command]
pub async fn host_settings(
    state: State<'_, EngineState>,
) -> Result<Map<String, Value>, EngineError> {
    state.engine()?.host_settings(HOST_ID).await
}

/// Sets each key in `changes`; a JSON `null` removes the key (core's `None`). Resolves to the
/// stored settings.
#[tauri::command]
pub async fn set_host_settings(
    state: State<'_, EngineState>,
    changes: BTreeMap<String, Option<Value>>,
) -> Result<Map<String, Value>, EngineError> {
    state.engine()?.set_host_settings(HOST_ID, changes).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_id_is_a_valid_fixed_name() {
        assert_eq!(HOST_ID, "lapis-launcher");
        assert!(lapis_domain::check_host_name(HOST_ID).is_ok());
    }

    #[test]
    fn a_json_null_becomes_a_removal() {
        let parsed: BTreeMap<String, Option<Value>> =
            serde_json::from_str(r#"{"a":null,"b":1,"c":"x"}"#).unwrap_or_default();
        assert_eq!(parsed.get("a"), Some(&None));
        assert_eq!(parsed.get("b"), Some(&Some(Value::from(1))));
        assert_eq!(parsed.len(), 3);
    }
}
