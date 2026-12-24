//! What happened since the launcher opened, for the Activity drawer.

use std::collections::VecDeque;

use chrono::Utc;
use lapis_domain::{Diagnostic, DiagnosticLevel};
use lapis_engine::{SaveLineageEntry, SyncEventState};
use rune::{FileDialogOptions, Tx};

use crate::logic::diagnostics::{classify_level, format_log_report, redact};
use crate::logic::routes::{DrawerTab, LogEntry, LogFilter, LogLevel};
use crate::state::State;

const KEPT: usize = 500;
/// How many saves the drawer lists.
const SAVES: usize = 20;

#[derive(Default)]
pub struct Log {
    /// Newest first.
    pub lines: VecDeque<LogEntry>,
    pub filter: LogFilter,
    /// The drawer's open tab.
    pub open: Option<DrawerTab>,
    pub saves: Vec<SaveLineageEntry>,
    pub saves_state: Loading,
    /// Errors that came since the logs were last looked at.
    pub unseen: usize,
    /// How much wider than usual the drawer was dragged.
    pub wider: f32,
}

#[derive(Default, Clone, PartialEq, Eq)]
pub enum Loading {
    #[default]
    Idle,
    Busy,
    Failed(String),
}

fn push(s: &mut State, level: LogLevel, message: String) {
    let log = &mut s.areas.library.log;
    // What repeats is one line; a remote that is offline says so every minute.
    if let Some(last) = log.lines.front_mut()
        && last.message == message
    {
        last.at = Utc::now();
        return;
    }
    if level == LogLevel::Error && log.open != Some(DrawerTab::Logs) {
        log.unseen += 1;
    }
    log.lines.push_front(LogEntry {
        at: Utc::now(),
        level,
        message,
    });
    log.lines.truncate(KEPT);
}

pub fn note(s: &mut State, message: impl Into<String>) {
    let message = message.into();
    push(s, classify_level(&message), message);
}

/// Every corner notice is also a line of the log.
pub fn notice(s: &mut State, title: &str, detail: &str, bad: bool) {
    let message = if detail.is_empty() {
        title.to_string()
    } else {
        format!("{title}: {detail}")
    };
    let level = if bad { LogLevel::Error } else { LogLevel::Info };
    push(s, level, message);
}

pub fn diagnostic(s: &mut State, entry: &Diagnostic) {
    let level = match entry.level {
        DiagnosticLevel::Info => LogLevel::Info,
        DiagnosticLevel::Warning => LogLevel::Warn,
        DiagnosticLevel::Error => LogLevel::Error,
    };
    push(s, level, format!("{} ({})", entry.message, entry.code));
}

pub fn sync(
    s: &mut State,
    state: SyncEventState,
    remote: Option<&str>,
    error: Option<&lapis_engine::SyncEventError>,
) {
    let said = match state {
        SyncEventState::Syncing if s.ui.verbose_logs => "Sync started",
        SyncEventState::Syncing => return,
        SyncEventState::Synced => "Sync finished",
        SyncEventState::Idle => "Sync is idle",
        SyncEventState::Offline => "Sync is offline",
        SyncEventState::Error => "Sync stopped with an error",
        SyncEventState::AuthRequired => "Sync needs you to sign in again",
        SyncEventState::Locked => "Sync is locked until its passphrase is entered",
        SyncEventState::Degraded => "Sync finished while part of the remote was down",
    };
    let level = match state {
        _ if error.is_some() => LogLevel::Error,
        SyncEventState::Error => LogLevel::Error,
        SyncEventState::AuthRequired
        | SyncEventState::Locked
        | SyncEventState::Offline
        | SyncEventState::Degraded => LogLevel::Warn,
        _ => LogLevel::Info,
    };
    let mut message = said.to_string();
    if let Some(remote) = remote.filter(|_| s.ui.verbose_logs) {
        message += &format!(" on {remote}");
    }
    if let Some(error) = error {
        message += &format!(": {}", error.message);
    }
    push(s, level, message);
}

pub fn open(s: &mut State, tab: DrawerTab) {
    s.palette_open = false;
    s.areas.library.log.open = Some(tab);
    match tab {
        DrawerTab::Saves => read_saves(s),
        DrawerTab::Logs => s.areas.library.log.unseen = 0,
        DrawerTab::Transfers => {}
    }
}

pub fn toggle(s: &mut State) {
    match s.areas.library.log.open.take() {
        Some(_) => {}
        None if s.areas.library.log.unseen > 0 => open(s, DrawerTab::Logs),
        None => open(s, DrawerTab::Transfers),
    }
}

fn read_saves(s: &mut State) {
    if s.areas.library.log.saves_state == Loading::Busy {
        return;
    }
    s.areas.library.log.saves_state = Loading::Busy;
    s.ask(
        |backend| async move { backend.list_saves(3).await },
        |s, found| {
            let log = &mut s.areas.library.log;
            match found {
                Ok(mut found) => {
                    found.truncate(SAVES);
                    log.saves = found;
                    log.saves_state = Loading::Idle;
                }
                Err(why) => log.saves_state = Loading::Failed(why),
            }
        },
    );
}

/// The lines the filter lets through, newest first.
pub fn lines(s: &State) -> impl Iterator<Item = &LogEntry> {
    let log = &s.areas.library.log;
    log.lines.iter().filter(|l| log.filter.matches(l.level))
}

pub fn copy(s: &mut State, tx: &mut Tx) {
    let text: Vec<String> = lines(s)
        .map(|l| {
            let at = l.at.format("%Y-%m-%d %H:%M:%S UTC");
            format!("[{at}] [{}] {}", l.level.label(), redact(&l.message))
        })
        .collect();
    let count = text.len();
    tx.copy(text.join("\n"));
    let detail = format!("{count} lines, without secrets and folder names");
    s.toast("Copied the log", detail);
}

/// Asks where to, then writes the filtered lines without secrets.
pub fn export(s: &mut State, tx: &mut Tx) {
    let now = Utc::now();
    let entries: Vec<LogEntry> = lines(s).cloned().collect();
    let report = format_log_report(&entries, &format!("{} games", s.games.len()), now);
    let options = FileDialogOptions {
        title: "Save the log".into(),
        file_name: Some(format!("lapis-log-{}.log", now.format("%Y%m%d-%H%M%S"))),
        filters: vec![("Log".into(), vec!["log".into(), "txt".into()])],
        add_to_recent: false,
        ..FileDialogOptions::default()
    };
    tx.save_file(options, move |s: &mut State, answer, _| match answer {
        Ok(Some(path)) => {
            let shown = path.display().to_string();
            s.aside(
                move || std::fs::write(path, report),
                move |s, written| match written {
                    Ok(()) => s.toast("The log was saved", shown),
                    Err(error) => s.toast_bad("The log was not saved", error.to_string()),
                },
            );
        }
        Ok(None) => {}
        Err(error) => s.toast_bad("The log was not saved", format!("{error:?}")),
    });
}
