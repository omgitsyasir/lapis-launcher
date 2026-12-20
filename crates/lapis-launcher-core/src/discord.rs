//! Discord status DTO, local IPC pipe/socket detection, and launcher window visibility debounce.

use std::path::PathBuf;
use std::time::Duration;

use lapis_engine::EngineError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::time::Instant;

/// How long a new launcher visibility state must hold before being sent to `lapis-discord`.
pub const VISIBILITY_DEBOUNCE: Duration = Duration::from_secs(1);

/// A standing problem the extension reports, such as `discord.application-id-missing`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscordProblem {
    pub code: String,
    pub message: String,
}

/// Live Discord status combining local OS detection and the `lapis-discord` extension state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordStatus {
    pub detected: bool,
    pub discord: String,
    pub showing: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<DiscordProblem>,
    pub extension: String,
    pub application_id_configured: bool,
}

/// Interprets a `std::fs::metadata` result on a Windows Discord named pipe.
///
/// `Ok(())`, `ERROR_PIPE_BUSY` (`231`), or `ERROR_ACCESS_DENIED` (`5`) means Discord is actively
/// holding the IPC pipe (even if elevated or busy serving another client).
pub fn is_pipe_metadata_detected(result: &std::io::Result<()>) -> bool {
    match result {
        Ok(()) => true,
        Err(err) => matches!(err.raw_os_error(), Some(5 | 231)),
    }
}

/// Returns candidate Unix domain socket paths for Discord IPC across flatpak, snap, and native dirs.
pub fn unix_ipc_candidates(runtime_dirs: &[PathBuf]) -> Vec<PathBuf> {
    const SUBDIRS: [&str; 4] = [
        "",
        "app/com.discordapp.Discord",
        "snap.discord",
        ".flatpak/dev.vencord.Vesktop/xdg-run",
    ];
    let mut candidates = Vec::with_capacity(runtime_dirs.len() * SUBDIRS.len() * 10);
    for base in runtime_dirs {
        for subdir in SUBDIRS {
            let dir = if subdir.is_empty() {
                base.clone()
            } else {
                base.join(subdir)
            };
            for index in 0..10 {
                candidates.push(dir.join(format!("discord-ipc-{index}")));
            }
        }
    }
    candidates
}

/// Probes the local OS for a running Discord client's IPC pipe, socket, or local RPC TCP port.
pub fn detect_local_discord() -> bool {
    let pipe_found = {
        #[cfg(windows)]
        {
            (0..10).any(|index| {
                let path = format!(r"\\.\pipe\discord-ipc-{index}");
                is_pipe_metadata_detected(&std::fs::metadata(&path).map(drop))
            })
        }
        #[cfg(unix)]
        {
            let mut dirs: Vec<PathBuf> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
                .into_iter()
                .filter_map(|key| std::env::var_os(key).filter(|v| !v.is_empty()))
                .map(PathBuf::from)
                .collect();
            let tmp = PathBuf::from("/tmp");
            if !dirs.contains(&tmp) {
                dirs.push(tmp);
            }
            unix_ipc_candidates(&dirs)
                .into_iter()
                .any(|path| std::fs::metadata(&path).is_ok())
        }
        #[cfg(not(any(windows, unix)))]
        {
            false
        }
    };
    pipe_found || detect_local_rpc_tcp()
}

/// Checks Discord's local RPC TCP/WebSocket ports (`127.0.0.1:6463..=6472`).
pub fn detect_local_rpc_tcp() -> bool {
    let timeout = Duration::from_millis(80);
    (6463u16..=6472).any(|port| {
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        std::net::TcpStream::connect_timeout(&addr, timeout).is_ok()
    })
}

fn unreachable_status(
    extension: &str,
    detected: bool,
    application_id_configured: bool,
) -> DiscordStatus {
    DiscordStatus {
        detected,
        discord: "disconnected".to_owned(),
        showing: false,
        problem: None,
        extension: extension.to_owned(),
        application_id_configured,
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Parses the `lapis-discord` `status` response; unexpected shapes read as disconnected/hidden.
pub fn parse_status(
    answer: &Value,
    detected: bool,
    application_id_configured: bool,
) -> DiscordStatus {
    let problem = answer.get("problem").and_then(|problem| {
        Some(DiscordProblem {
            code: text(problem, "code")?,
            message: text(problem, "message").unwrap_or_default(),
        })
    });
    DiscordStatus {
        detected,
        discord: if answer.get("discord").and_then(Value::as_str) == Some("connected") {
            "connected"
        } else {
            "disconnected"
        }
        .to_owned(),
        showing: answer.get("showing").and_then(Value::as_bool) == Some(true),
        problem,
        extension: "running".to_owned(),
        application_id_configured,
    }
}

/// Maps the engine's `extension_call` result into [`DiscordStatus`], treating missing or stopped
/// extensions as non-error states.
pub fn status_from(
    answer: Result<Value, EngineError>,
    detected: bool,
    application_id_configured: bool,
) -> Result<DiscordStatus, EngineError> {
    match answer {
        Ok(value) => Ok(parse_status(&value, detected, application_id_configured)),
        Err(error) => match error.code {
            "extension.notFound" => Ok(unreachable_status(
                "notInstalled",
                detected,
                application_id_configured,
            )),
            "extension.disabled"
            | "extension.notUsable"
            | "extension.notRunning"
            | "extension.callTimeout" => Ok(unreachable_status(
                "notRunning",
                detected,
                application_id_configured,
            )),
            _ => Err(error),
        },
    }
}

/// True when the launcher window is shown and not minimised.
pub fn decide_visible(shown: bool, minimised: bool) -> bool {
    shown && !minimised
}

/// Remembers the last sent launcher visibility and holds changes until [`VISIBILITY_DEBOUNCE`].
#[derive(Debug, Clone, Copy)]
pub struct VisibilityTracker {
    sent: bool,
    pending: Option<(bool, Instant)>,
}

impl VisibilityTracker {
    pub fn new(sent: bool) -> Self {
        Self {
            sent,
            pending: None,
        }
    }

    pub fn observe(&mut self, visible: bool, now: Instant) -> Option<bool> {
        if visible == self.sent {
            self.pending = None;
            return None;
        }
        let since = match self.pending {
            Some((value, since)) if value == visible => since,
            _ => {
                self.pending = Some((visible, now));
                now
            }
        };
        if now.duration_since(since) >= VISIBILITY_DEBOUNCE {
            self.sent = visible;
            self.pending = None;
            return Some(visible);
        }
        None
    }
}

#[cfg(test)]
#[path = "discord_tests.rs"]
mod tests;
