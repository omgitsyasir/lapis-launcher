//! Where the engine is and the secret of this run, from the environment.

use std::env;

const ENDPOINT: &str = "LAPIS_IPC_ENDPOINT";
const TOKEN: &str = "LAPIS_IPC_TOKEN";

/// Not `Debug`: it holds the run's secret.
pub struct Config {
    pub endpoint: String,
    pub token: String,
}

impl Config {
    /// `None` when neither variable is set: started without Lapis. No error holds a value.
    pub fn from_env() -> Result<Option<Self>, String> {
        let read = |name| env::var(name).ok().filter(|value| !value.is_empty());
        match (read(ENDPOINT), read(TOKEN)) {
            (None, None) => Ok(None),
            (Some(endpoint), Some(token)) if is_local(&endpoint) => {
                Ok(Some(Self { endpoint, token }))
            }
            (Some(_), Some(_)) => Err(format!("{ENDPOINT} is not a local Lapis endpoint")),
            (None, Some(_)) => Err(format!("{ENDPOINT} is not set")),
            (Some(_), None) => Err(format!("{TOKEN} is not set")),
        }
    }
}

/// A pipe on this machine: the token is never sent to another one.
fn is_local(endpoint: &str) -> bool {
    if cfg!(windows) {
        let name = endpoint.strip_prefix(r"\\.\pipe\lapis-");
        name.is_some_and(|name| !name.is_empty() && !name.contains(['\\', '/']))
    } else {
        endpoint.starts_with('/')
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn only_local_pipes_are_taken() {
        assert!(is_local(r"\\.\pipe\lapis-0a1b"));
        for endpoint in [
            r"\\server\pipe\lapis-0a1b",
            r"\\.\pipe\other",
            r"\\.\pipe\lapis-",
            r"\\.\pipe\lapis-a\b",
        ] {
            assert!(!is_local(endpoint), "{endpoint}");
        }
    }
}
