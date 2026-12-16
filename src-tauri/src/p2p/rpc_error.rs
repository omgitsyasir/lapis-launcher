//! The error every daemon call can end in.

use lapis_engine::EngineError;

/// Why a call failed. The codes are the launcher's own (`p2p.*`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcError {
    pub code: &'static str,
    pub message: String,
    /// The daemon's own numeric code, when it sent an error object.
    pub rpc_code: Option<i64>,
}

impl RpcError {
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self {
            code: "p2p.daemon-unavailable",
            message: message.into(),
            rpc_code: None,
        }
    }

    pub(super) fn timeout(method: &str) -> Self {
        Self {
            code: "p2p.timeout",
            message: format!("{method} did not answer in time"),
            rpc_code: None,
        }
    }

    pub(super) fn daemon(code: i64, message: &str) -> Self {
        Self {
            code: "p2p.rpc-error",
            message: format!("{message} (daemon code {code})"),
            rpc_code: Some(code),
        }
    }
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for RpcError {}

impl From<RpcError> for EngineError {
    fn from(error: RpcError) -> Self {
        EngineError {
            code: error.code,
            message: error.message,
            notices: Vec::new(),
            data: None,
        }
    }
}
