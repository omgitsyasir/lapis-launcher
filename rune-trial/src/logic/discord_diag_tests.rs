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
