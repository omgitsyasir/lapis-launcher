//! Shared error type for `xtask` subcommands.

use std::path::PathBuf;

/// Errors returned by `xtask` subcommands.
#[derive(Debug, thiserror::Error)]
pub enum XtaskError {
    #[error("{0}")]
    Usage(String),

    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("JSON parse error at {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("HTTP request failed for {url}: {message}")]
    Http { url: String, message: String },

    #[error("ZIP verification failed for {name}: {message}")]
    Zip { name: String, message: String },

    #[error("validation failed:\n{0}")]
    Validation(String),
}
