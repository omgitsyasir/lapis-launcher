//! Whether this build can update itself: only when `plugins.updater.pubkey` holds a real key
//! and not the placeholder committed in `tauri.conf.json`.

use serde_json::Value;

pub const PLACEHOLDER_PREFIX: &str = "REPLACE_WITH";
const NOT_SET_UP: &str = "Updates are not set up in this build.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdaterState {
    pub enabled: bool,
    pub reason: Option<&'static str>,
}

pub fn updater_state(plugins_updater: Option<&Value>) -> UpdaterState {
    let key = plugins_updater
        .and_then(|section| section.get("pubkey"))
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if key.is_empty() || key.starts_with(PLACEHOLDER_PREFIX) {
        UpdaterState {
            enabled: false,
            reason: Some(NOT_SET_UP),
        }
    } else {
        UpdaterState {
            enabled: true,
            reason: None,
        }
    }
}

#[cfg(test)]
#[path = "update_config_tests.rs"]
mod tests;
