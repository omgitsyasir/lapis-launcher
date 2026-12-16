//! Opening a sign-in address in the system browser. Only `https://` addresses, never a shell.

use std::process::{Command, Stdio};

use lapis_engine::EngineError;

use crate::library_edit::error;

/// The longest address accepted, in bytes.
pub const MAX_URL_BYTES: usize = 4096;

const SCHEME: &str = "https://";

fn invalid() -> EngineError {
    error("url.invalid", "That is not a web address Lapis can open.")
}

/// Accepts `https://` addresses of at most [`MAX_URL_BYTES`] bytes with something after the
/// scheme and no whitespace, quotes or control characters.
pub fn check_url(url: &str) -> Result<(), EngineError> {
    let bad_char =
        |c: char| c.is_whitespace() || c.is_control() || c == '"' || c == '\'' || c == '`';
    let scheme_ok = url
        .get(..SCHEME.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(SCHEME));
    if url.len() > MAX_URL_BYTES
        || !scheme_ok
        || url.len() == SCHEME.len()
        || url.chars().any(bad_char)
    {
        return Err(invalid());
    }
    Ok(())
}

/// The OS command that opens `url`: a program and its one argument.
pub fn opener(url: &str) -> Result<(String, Vec<String>), EngineError> {
    check_url(url)?;
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Ok((program.to_owned(), vec![url.to_owned()]))
}

/// Starts the default browser on `url` and does not wait for it.
pub fn open_url(url: &str) -> Result<(), EngineError> {
    let (program, args) = opener(url)?;
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|_| error("url.openFailed", "The browser could not be opened."))
}

#[cfg(test)]
#[path = "open_url_tests.rs"]
mod tests;
