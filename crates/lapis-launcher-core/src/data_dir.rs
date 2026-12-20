//! Which folder the engine opens.
//!
//! A debug build opens `LAPIS_DATA_DIR` when it is set, so a test run can use a scratch
//! folder. A release build never redirects; when the variable is set it refuses to open
//! anything rather than quietly opening the player's real data instead.

use std::ffi::OsString;
use std::path::PathBuf;

use lapis_engine::EngineError;

use crate::error::engine_error;

/// The variable that points a debug build at another data folder.
pub const OVERRIDE_VAR: &str = "LAPIS_DATA_DIR";

/// The folder name used under the OS application data directory.
pub const APP_IDENTIFIER: &str = "dev.lapis.launcher-gpui";

/// The folder to open. `requested` is the override variable's value, `honour` says whether
/// this build follows it, and `default` gives the app's own data folder.
pub fn pick_data_dir(
    requested: Option<OsString>,
    honour: bool,
    default: impl FnOnce() -> Result<PathBuf, EngineError>,
) -> Result<PathBuf, EngineError> {
    match requested.filter(|dir| !dir.is_empty()) {
        Some(dir) if honour => Ok(PathBuf::from(dir)),
        Some(_) => Err(engine_error(
            "internal",
            format!(
                "{OVERRIDE_VAR} is set, but a release build does not use it. Lapis opened \
                 nothing so your own data stays untouched. Unset {OVERRIDE_VAR}, or use a \
                 debug build for a test folder."
            ),
        )),
        None => default(),
    }
}

fn non_empty(lookup: &impl Fn(&str) -> Option<OsString>, key: &str) -> Option<PathBuf> {
    lookup(key)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Resolves the OS-default app data folder using the provided environment lookup.
pub fn default_app_data_dir_from(
    lookup: impl Fn(&str) -> Option<OsString>,
) -> Result<PathBuf, EngineError> {
    if cfg!(target_os = "windows") {
        let base = non_empty(&lookup, "LOCALAPPDATA")
            .or_else(|| non_empty(&lookup, "APPDATA"))
            .ok_or_else(|| {
                engine_error("internal", "no app data folder: LOCALAPPDATA is not set")
            })?;
        Ok(base.join(APP_IDENTIFIER))
    } else if cfg!(target_os = "macos") {
        let home = non_empty(&lookup, "HOME")
            .ok_or_else(|| engine_error("internal", "no app data folder: HOME is not set"))?;
        Ok(home
            .join("Library")
            .join("Application Support")
            .join(APP_IDENTIFIER))
    } else if let Some(xdg) = non_empty(&lookup, "XDG_DATA_HOME") {
        Ok(xdg.join(APP_IDENTIFIER))
    } else {
        let home = non_empty(&lookup, "HOME").ok_or_else(|| {
            engine_error(
                "internal",
                "no app data folder: XDG_DATA_HOME and HOME are not set",
            )
        })?;
        Ok(home.join(".local").join("share").join(APP_IDENTIFIER))
    }
}

/// Resolves the OS-default app data folder from process environment variables.
pub fn default_app_data_dir() -> Result<PathBuf, EngineError> {
    default_app_data_dir_from(|key| std::env::var_os(key))
}

#[cfg(test)]
#[path = "data_dir_tests.rs"]
mod tests;
