//! Opening a folder in the file manager. Only existing directories, never a file or program.

use std::path::Path;
use std::process::{Command, Stdio};

use lapis_engine::EngineError;

use crate::error::engine_error;

/// The OS command that shows `path`, as a program and its arguments.
pub fn opener(path: &Path) -> Result<(String, Vec<String>), EngineError> {
    if !path.is_dir() {
        return Err(engine_error("path.notFolder", "That is not a folder."));
    }
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Ok((
        program.to_owned(),
        vec![path.to_string_lossy().into_owned()],
    ))
}

/// Starts the file manager on `path` and does not wait for it.
pub fn open_dir(path: &Path) -> Result<(), EngineError> {
    let (program, args) = opener(path)?;
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|_| engine_error("path.openFailed", "The folder could not be opened."))
}

#[cfg(test)]
#[path = "open_path_tests.rs"]
mod tests;
