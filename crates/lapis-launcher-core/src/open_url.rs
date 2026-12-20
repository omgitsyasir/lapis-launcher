//! Opening a sign-in address in the system browser. Only `https://` addresses, never a shell.

use std::process::{Command, Stdio};

use lapis_engine::EngineError;

use crate::error::engine_error;

/// The longest address accepted, in bytes.
pub const MAX_URL_BYTES: usize = 4096;

const SCHEME: &str = "https://";

fn invalid() -> EngineError {
    engine_error("url.invalid", "That is not a web address Lapis can open.")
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

/// The OS command that opens `url`: a program and its arguments.
///
/// On Windows this invokes `rundll32.exe` with `url.dll,FileProtocolHandler` rather than
/// `explorer`, because `explorer` mangles query strings containing `&`.
pub fn opener(url: &str) -> Result<(String, Vec<String>), EngineError> {
    check_url(url)?;
    if cfg!(target_os = "windows") {
        Ok((
            "rundll32.exe".to_owned(),
            vec!["url.dll,FileProtocolHandler".to_owned(), url.to_owned()],
        ))
    } else if cfg!(target_os = "macos") {
        Ok(("open".to_owned(), vec![url.to_owned()]))
    } else {
        Ok(("xdg-open".to_owned(), vec![url.to_owned()]))
    }
}

/// Starts the default browser on `url` and does not wait for it.
pub fn open_url(url: &str) -> Result<(), EngineError> {
    let (program, args) = opener(url)?;
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
        .spawn()
        .map(drop)
        .map_err(|_| engine_error("url.openFailed", "The browser could not be opened."))
}

#[cfg(test)]
#[path = "open_url_tests.rs"]
mod tests;
