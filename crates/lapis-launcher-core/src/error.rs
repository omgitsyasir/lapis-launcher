//! Shared error constructors for `lapis-launcher-core`.

use lapis_engine::EngineError;

/// Builds a plain [`EngineError`] with no notices or structured data.
pub fn engine_error(code: &'static str, message: impl Into<String>) -> EngineError {
    EngineError {
        code,
        message: message.into(),
        notices: Vec::new(),
        data: None,
    }
}
