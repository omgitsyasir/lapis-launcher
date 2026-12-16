//! The live status of the `lapis-discord` extension, for Settings > Discord. The generic
//! `extension_call` is not a command: this one only ever calls `status` of `lapis-discord`.

use lapis_engine::EngineError;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::State;

use crate::engine::EngineState;
use crate::host_params::DISCORD_ID;

/// A standing problem the extension reports, such as `discord.application-id-missing`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiscordProblem {
    pub code: String,
    pub message: String,
}

/// What the extension says, plus whether it could be asked at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordStatus {
    /// `connected` or `disconnected`.
    pub discord: &'static str,
    /// Whether a presence is on Discord now.
    pub showing: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<DiscordProblem>,
    /// `running`, `notRunning` (disabled, stopped or unresponsive) or `notInstalled`.
    pub extension: &'static str,
}

fn unreachable_status(extension: &'static str) -> DiscordStatus {
    DiscordStatus {
        discord: "disconnected",
        showing: false,
        problem: None,
        extension,
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Reads the extension's answer; anything unexpected reads as disconnected and hidden.
pub(crate) fn parse_status(answer: &Value) -> DiscordStatus {
    let problem = answer.get("problem").and_then(|problem| {
        Some(DiscordProblem {
            code: text(problem, "code")?,
            message: text(problem, "message").unwrap_or_default(),
        })
    });
    DiscordStatus {
        discord: if answer.get("discord").and_then(Value::as_str) == Some("connected") {
            "connected"
        } else {
            "disconnected"
        },
        showing: answer.get("showing").and_then(Value::as_bool) == Some(true),
        problem,
        extension: "running",
    }
}

/// An extension that is missing or not running is a state, not an error; any other failure
/// stays one.
pub(crate) fn status_from(
    answer: Result<Value, EngineError>,
) -> Result<DiscordStatus, EngineError> {
    match answer {
        Ok(value) => Ok(parse_status(&value)),
        Err(error) => match error.code {
            "extension.notFound" => Ok(unreachable_status("notInstalled")),
            "extension.disabled"
            | "extension.notUsable"
            | "extension.notRunning"
            | "extension.callTimeout" => Ok(unreachable_status("notRunning")),
            _ => Err(error),
        },
    }
}

/// Asks `lapis-discord` for its status.
#[tauri::command]
pub async fn discord_status(state: State<'_, EngineState>) -> Result<DiscordStatus, EngineError> {
    let engine = state.engine()?;
    status_from(engine.extension_call(DISCORD_ID, "status", json!({})).await)
}

#[cfg(test)]
#[path = "discord_status_tests.rs"]
mod tests;
