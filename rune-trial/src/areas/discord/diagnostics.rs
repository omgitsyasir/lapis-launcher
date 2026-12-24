//! What happened lately between Lapis and Discord, and a report to copy.

use chrono::{DateTime, Local, Utc};
use rune::{El, Tx, col, row, text};

use super::connection::dot;
use super::{EXTENSION, status};
use crate::icons;
use crate::logic::discord_config::load;
use crate::logic::discord_diag::{
    DiagnosticReportInput, DiscordDiagnosticSnapshot, ExtensionSummary, format_report,
};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

fn local(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%d %b, %H:%M:%S")
        .to_string()
}

fn yes(is: bool) -> &'static str {
    if is { "Yes" } else { "No" }
}

/// The settings in one line, without texts or links: they may name things.
fn settings_line(s: &State) -> String {
    let map = serde_json::Value::Object(s.areas.discord.all.shown.clone());
    let form = load(&map).form;
    format!(
        "enabled={} privacy={} browsing={} hideAdult={} hideUnfocused={} idleHideMinutes={:?} timer={} largeImage={} smallImage={} clickable={} rules={} buttons={} name={}",
        form.enabled,
        form.privacy,
        form.browsing,
        form.hide_adult,
        form.hide_unfocused,
        form.idle_hide_minutes,
        form.timer,
        form.large_image,
        form.small_image,
        form.clickable,
        form.rules.len(),
        form.buttons.len(),
        form.name
    )
}

pub(super) fn report(s: &State) -> String {
    let store = &s.areas.discord;
    let extension = s.extensions.iter().find(|e| e.id == EXTENSION);
    let settings = settings_line(s);
    format_report(&DiagnosticReportInput {
        generated_at: Utc::now(),
        launcher_version: store.version.as_deref(),
        extension: extension.map(|e| ExtensionSummary {
            version: &e.version,
            enabled: e.enabled,
            problem: e.problem.as_deref(),
        }),
        app_id_configured: store
            .status
            .as_ref()
            .is_some_and(|status| status.application_id_configured),
        status: store.status.as_ref(),
        checked_at: store.checked,
        last_error: store.status_error.as_deref(),
        history: &store.history,
        settings_summary: Some(&settings),
    })
}

fn change(entry: &DiscordDiagnosticSnapshot) -> El {
    let tint = if entry.showing {
        green()
    } else if entry.discord == "connected" {
        blue()
    } else if entry.detected {
        amber()
    } else {
        muted()
    };
    let words = col()
        .grow(1.0)
        .shrink()
        .gap(3.0)
        .child(text(entry.summary()).font(BODY).color(ink()).wrap())
        .child(note(match entry.problem_text() {
            Some(problem) => format!("{} · {problem}", local(entry.at)),
            None => local(entry.at),
        }));
    row()
        .w_full()
        .py(5.0)
        .gap(12.0)
        .items_start()
        .child(row().h(20.0).center_y().child(dot(tint)))
        .child(words)
}

fn body(s: &State) -> El {
    let store = &s.areas.discord;
    let mut body = col().w_full().gap(2.0);
    if let Some(status) = &store.status {
        let extension = s.extensions.iter().find(|e| e.id == EXTENSION);
        let running = match status.extension.as_str() {
            "running" => "Running",
            "notRunning" => "Not running",
            "notInstalled" => "Not installed",
            other => other,
        };
        let extension = match extension {
            Some(e) => format!("{running}, version {}", e.version),
            None => running.to_owned(),
        };
        let connection = match status.discord.as_str() {
            "connected" => "Connected",
            _ => "Not connected",
        };
        body = body
            .child(fact("Discord is open here", yes(status.detected)))
            .child(fact("Connection", connection))
            .child(fact("A card is showing", yes(status.showing)))
            .child(fact("Extension", extension))
            .child(fact(
                "Application ID set",
                yes(status.application_id_configured),
            ))
            .child(fact(
                "Problem",
                match &status.problem {
                    Some(p) => format!("{}: {}", p.code, p.message),
                    None => "None".into(),
                },
            ));
    }
    let checked = store.checked.map_or_else(|| "Never".into(), local);
    body = body
        .child(fact("Last checked", checked))
        .child(note("Lapis checks when it starts, when you open this page, and shortly after a change. A lost connection is made again by itself."))
        .child(
            text("Recent changes")
                .font(STRONG)
                .color(ink())
                .pt(12.0),
        );
    if store.history.is_empty() {
        body = body.child(note("Nothing yet."));
    }
    for entry in store.history.iter().rev() {
        body = body.child(change(entry));
    }
    let copy = button("discord-copy-report", &icons::COPY, "Copy a report").on_press(
        |s: &mut State, tx: &mut Tx| {
            tx.copy(report(s));
            s.toast(
                "Report copied",
                "It holds this page's facts, not your texts, links or application ID.",
            );
        },
    );
    let again = button("discord-check", &icons::REFRESH, "Check again").on_press(status::look);
    body.child(row().pt(10.0).gap(8.0).child(copy).child(again))
}

pub fn card(s: &State) -> El {
    folding(
        s,
        "discord.diagnostics",
        "Details for troubleshooting",
        || body(s),
    )
}
