//! Which folder the engine opens.
//!
//! A debug build opens `LAPIS_DATA_DIR` when it is set, so a test run can use a scratch
//! folder. A release build never redirects; when the variable is set it refuses to open
//! anything rather than quietly opening the player's real data instead.

use std::ffi::OsString;
use std::path::PathBuf;

use lapis_engine::EngineError;

/// The variable that points a debug build at another data folder.
pub const OVERRIDE_VAR: &str = "LAPIS_DATA_DIR";

/// The folder to open. `requested` is the override variable's value, `honour` says whether
/// this build follows it, and `default` gives the app's own data folder.
pub fn pick_data_dir(
    requested: Option<OsString>,
    honour: bool,
    default: impl FnOnce() -> Result<PathBuf, EngineError>,
) -> Result<PathBuf, EngineError> {
    match requested.filter(|dir| !dir.is_empty()) {
        Some(dir) if honour => Ok(PathBuf::from(dir)),
        Some(_) => Err(EngineError {
            code: "internal",
            message: format!(
                "{OVERRIDE_VAR} is set, but a release build does not use it. Lapis opened \
                 nothing so your own data stays untouched. Unset {OVERRIDE_VAR}, or use a \
                 debug build for a test folder."
            ),
            notices: Vec::new(),
            data: None,
        }),
        None => default(),
    }
}

#[cfg(test)]
#[path = "data_dir_tests.rs"]
mod tests;
