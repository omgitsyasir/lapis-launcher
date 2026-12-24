//! Launcher-side Discord status diagnostics: recent status transitions and a copyable report.

use chrono::{DateTime, Utc};
use lapis_launcher_core::{DiscordProblem, DiscordStatus};

/// Most status transitions kept in memory for the diagnostics panel.
pub const MAX_HISTORY: usize = 12;

/// One recorded Discord status transition (latest timestamp wins for repeated states).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscordDiagnosticSnapshot {
    pub at: DateTime<Utc>,
    pub detected: bool,
    pub discord: String,
    pub showing: bool,
    pub extension: String,
    pub application_id_configured: bool,
    pub problem: Option<DiscordProblem>,
}

impl DiscordDiagnosticSnapshot {
    pub fn from_status(status: &DiscordStatus, at: DateTime<Utc>) -> Self {
        Self {
            at,
            detected: status.detected,
            discord: status.discord.clone(),
            showing: status.showing,
            extension: status.extension.clone(),
            application_id_configured: status.application_id_configured,
            problem: status.problem.clone(),
        }
    }

    fn same_state(&self, other: &Self) -> bool {
        self.detected == other.detected
            && self.discord == other.discord
            && self.showing == other.showing
            && self.extension == other.extension
            && self.application_id_configured == other.application_id_configured
            && self.problem == other.problem
    }

    /// Short human summary of the connection state.
    pub fn summary(&self) -> String {
        let link = match self.discord.as_str() {
            "connected" => "Discord connected",
            _ => "Discord disconnected",
        };
        let showing = if self.showing {
            "showing"
        } else {
            "not showing"
        };
        let ext = match self.extension.as_str() {
            "running" => "extension running",
            "notRunning" => "extension stopped",
            "notInstalled" => "extension not installed",
            other => other,
        };
        format!(
            "{link} · {showing} · {ext} · app id {}",
            if self.application_id_configured {
                "set"
            } else {
                "missing"
            }
        )
    }

    /// `code: message` for a standing problem.
    pub fn problem_text(&self) -> Option<String> {
        self.problem
            .as_ref()
            .map(|p| format!("{}: {}", p.code, p.message))
    }
}

/// Records a status observation: appends when the state changed, otherwise refreshes the time.
pub fn record_snapshot(
    history: &mut Vec<DiscordDiagnosticSnapshot>,
    snapshot: DiscordDiagnosticSnapshot,
) {
    if let Some(last) = history.last_mut()
        && last.same_state(&snapshot)
    {
        last.at = snapshot.at;
        return;
    }
    history.push(snapshot);
    if history.len() > MAX_HISTORY {
        let excess = history.len().saturating_sub(MAX_HISTORY);
        history.drain(0..excess);
    }
}

/// Everything the diagnostics report needs (all local state, no network).
pub struct DiagnosticReportInput<'a> {
    pub generated_at: DateTime<Utc>,
    pub launcher_version: Option<&'a str>,
    pub extension: Option<ExtensionSummary<'a>>,
    pub app_id_configured: bool,
    pub status: Option<&'a DiscordStatus>,
    pub checked_at: Option<DateTime<Utc>>,
    pub last_error: Option<&'a str>,
    pub history: &'a [DiscordDiagnosticSnapshot],
    pub settings_summary: Option<&'a str>,
}

/// Installed `lapis-discord` extension info from the extensions overview.
#[derive(Debug, Clone)]
pub struct ExtensionSummary<'a> {
    pub version: &'a str,
    pub enabled: bool,
    pub problem: Option<&'a str>,
}

/// Formats a plain-text diagnostic report suitable for pasting into a bug report.
pub fn format_report(input: &DiagnosticReportInput<'_>) -> String {
    let mut out = String::new();
    out.push_str("Lapis Launcher — Discord Rich Presence diagnostics\n");
    out.push_str(&format!(
        "Generated: {}\n",
        input.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
    ));
    if let Some(version) = input.launcher_version {
        out.push_str(&format!("Launcher: {version}\n"));
    }
    match &input.extension {
        Some(ext) => out.push_str(&format!(
            "lapis-discord extension: v{} · {} · {}\n",
            ext.version,
            if ext.enabled { "enabled" } else { "disabled" },
            ext.problem.unwrap_or("no load problem")
        )),
        None => out.push_str("lapis-discord extension: not listed\n"),
    }
    out.push_str(&format!(
        "Application ID configured: {}\n",
        if input.app_id_configured { "yes" } else { "no" }
    ));
    match input.status {
        Some(status) => {
            out.push_str(&format!(
                "Local Discord detected: {}\nDiscord link: {}\nPresence showing: {}\nExtension state: {}\n",
                if status.detected { "yes" } else { "no" },
                status.discord,
                if status.showing { "yes" } else { "no" },
                status.extension
            ));
            if let Some(problem) = &status.problem {
                out.push_str(&format!("Problem: {}: {}\n", problem.code, problem.message));
            } else {
                out.push_str("Problem: none\n");
            }
        }
        None => out.push_str("Status: not polled yet\n"),
    }
    if let Some(checked) = input.checked_at {
        out.push_str(&format!(
            "Last checked: {}\n",
            checked.format("%Y-%m-%d %H:%M:%S UTC")
        ));
    }
    out.push_str(&format!(
        "Last status error: {}\n",
        input.last_error.unwrap_or("none")
    ));
    out.push_str("Reconnect/backoff: managed inside lapis-discord (not reported in status)\n");
    if let Some(summary) = input.settings_summary {
        out.push_str(&format!("Settings: {summary}\n"));
    }
    out.push_str("Recent status transitions:\n");
    if input.history.is_empty() {
        out.push_str("- (none recorded)\n");
    } else {
        for entry in input.history.iter().rev() {
            let problem = entry
                .problem_text()
                .map(|p| format!(" · problem {p}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "- {} · {}{}\n",
                entry.at.format("%Y-%m-%d %H:%M:%S UTC"),
                entry.summary(),
                problem
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(showing: bool, code: Option<&str>) -> DiscordStatus {
        DiscordStatus {
            detected: true,
            discord: if showing { "connected" } else { "disconnected" }.to_owned(),
            showing,
            problem: code.map(|code| DiscordProblem {
                code: code.to_owned(),
                message: "msg".to_owned(),
            }),
            extension: "running".to_owned(),
            application_id_configured: true,
        }
    }

    #[test]
    fn snapshots_collapse_repeated_states_and_cap_history() {
        let mut history = Vec::new();
        let t0 = DateTime::from_timestamp(1_700_000_000, 0).unwrap_or_else(Utc::now);
        record_snapshot(
            &mut history,
            DiscordDiagnosticSnapshot::from_status(&status(false, None), t0),
        );
        record_snapshot(
            &mut history,
            DiscordDiagnosticSnapshot::from_status(
                &status(false, None),
                t0 + chrono::Duration::seconds(5),
            ),
        );
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].at, t0 + chrono::Duration::seconds(5));

        record_snapshot(
            &mut history,
            DiscordDiagnosticSnapshot::from_status(
                &status(true, Some("discord.handshake")),
                t0 + chrono::Duration::seconds(10),
            ),
        );
        assert_eq!(history.len(), 2);
        assert_eq!(
            history[1].problem_text().as_deref(),
            Some("discord.handshake: msg")
        );
        assert!(history[1].summary().contains("Discord connected"));
        assert!(history[1].summary().contains("app id set"));

        for i in 0..(MAX_HISTORY + 5) {
            let mut s = status(true, None);
            s.showing = i % 2 == 0;
            record_snapshot(
                &mut history,
                DiscordDiagnosticSnapshot::from_status(
                    &s,
                    t0 + chrono::Duration::seconds(100 + i as i64),
                ),
            );
        }
        assert_eq!(history.len(), MAX_HISTORY);
    }

    #[test]
    fn report_lists_status_history_and_settings() {
        let t0 = DateTime::from_timestamp(1_700_000_000, 0).unwrap_or_else(Utc::now);
        let current = status(true, Some("discord.handshake"));
        let history = vec![DiscordDiagnosticSnapshot::from_status(&current, t0)];
        let input = DiagnosticReportInput {
            generated_at: t0,
            launcher_version: Some("0.1.6-pre.2"),
            extension: Some(ExtensionSummary {
                version: "0.1.0-beta.6",
                enabled: true,
                problem: None,
            }),
            app_id_configured: true,
            status: Some(&current),
            checked_at: Some(t0),
            last_error: None,
            history: &history,
            settings_summary: Some("privacy=full rules=1 buttons=2"),
        };
        let report = format_report(&input);
        assert!(report.contains("lapis-discord extension: v0.1.0-beta.6 · enabled"));
        assert!(report.contains("Problem: discord.handshake: msg"));
        assert!(report.contains("Settings: privacy=full rules=1 buttons=2"));
        assert!(report.contains("Recent status transitions:"));
        assert!(report.contains("discord.handshake"));
        assert!(report.contains("Last status error: none"));

        let empty = DiagnosticReportInput {
            generated_at: t0,
            launcher_version: None,
            extension: None,
            app_id_configured: false,
            status: None,
            checked_at: None,
            last_error: Some("boom"),
            history: &[],
            settings_summary: None,
        };
        let report = format_report(&empty);
        assert!(report.contains("Status: not polled yet"));
        assert!(report.contains("Last status error: boom"));
        assert!(report.contains("- (none recorded)"));
    }
}
