//! What Lapis said and did: the notifications and the activity log.

use std::collections::VecDeque;

use chrono::{DateTime, Local, Utc};
use lapis_engine::EngineEvent;
use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};

use crate::icons;
use crate::logic::diagnostics::{classify_level, export_log_file, format_log_report};
use crate::logic::i18n;
use crate::logic::routes::{LogEntry, LogFilter, LogLevel};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const TOLD: usize = 40;
const LOGGED: usize = 400;

pub struct Told {
    pub at: DateTime<Utc>,
    pub title: String,
    pub detail: String,
    pub bad: bool,
}

/// The newest first in both.
#[derive(Default)]
pub struct Journal {
    pub told: VecDeque<Told>,
    pub unread: usize,
    pub log: VecDeque<LogEntry>,
    filter: LogFilter,
    shows_log: bool,
}

impl Journal {
    fn write(&mut self, level: LogLevel, message: String) {
        self.log.push_front(LogEntry {
            at: Utc::now(),
            level,
            message,
        });
        self.log.truncate(LOGGED);
    }

    fn shown(&self) -> Vec<LogEntry> {
        let entries = self.log.iter().filter(|e| self.filter.matches(e.level));
        entries.cloned().collect()
    }
}

impl State {
    /// A line in the activity log.
    pub fn log(&mut self, message: impl Into<String>) {
        let message = message.into();
        let level = classify_level(&message);
        self.areas.system.journal.write(level, message);
    }

    /// Keeps what the corner showed.
    pub fn remember(&mut self, title: &str, detail: &str, bad: bool) {
        let journal = &mut self.areas.system.journal;
        let level = if bad { LogLevel::Error } else { LogLevel::Info };
        journal.write(level, format!("{title}: {detail}"));
        journal.told.push_front(Told {
            at: Utc::now(),
            title: title.into(),
            detail: detail.into(),
            bad,
        });
        journal.told.truncate(TOLD);
        journal.unread = (journal.unread + 1).min(TOLD);
    }
}

/// Writes down what no notice tells.
pub fn hear(s: &mut State, event: &EngineEvent) {
    let line = match event {
        EngineEvent::SyncStateChanged {
            state,
            remote_id,
            game_ids,
            error,
            ..
        } => {
            let started = matches!(state, lapis_engine::SyncEventState::Syncing);
            if started && error.is_none() && !s.ui.verbose_logs {
                return;
            }
            let mut line = format!("Sync: {state:?}");
            if let Some(error) = error {
                line += &format!(" · error: {}", error.message);
            }
            if s.ui.verbose_logs {
                let remote = remote_id.as_deref().unwrap_or("every remote");
                let games = game_ids.as_ref().map_or(0, Vec::len);
                line += &format!(" · {remote} · {games} games");
            }
            line
        }
        EngineEvent::ShutDown => "The engine is closing".into(),
        // Presence and counters change every few seconds.
        EngineEvent::RichPresence { .. } | EngineEvent::StatsUpdated { .. } => return,
        other if s.ui.verbose_logs => {
            let whole = format!("{other:?}");
            whole.chars().take(200).collect()
        }
        _ => return,
    };
    s.log(line);
}

pub fn open(s: &mut State) {
    s.areas.system.journal.unread = 0;
    s.areas.system.journal.shows_log = false;
    s.show(view);
}

pub fn open_log(s: &mut State) {
    open(s);
    s.areas.system.journal.shows_log = true;
}

fn context(s: &State) -> String {
    format!(
        "Lapis {} · {} games",
        lapis_launcher_core::updates::CURRENT_VERSION,
        s.games.len()
    )
}

fn export(s: &mut State) {
    let entries = s.areas.system.journal.shown();
    let note = context(s);
    let folder = crate::extensions::data_dir().filter(|_| !crate::mode::mocked());
    let work = move || export_log_file(&entries, &note, folder.as_deref(), Utc::now());
    s.aside(work, |s, done| match done {
        Ok(path) => s.toast("Log saved", path.display().to_string()),
        Err(error) => s.toast_bad("The log was not saved", error.to_string()),
    });
}

fn when(at: DateTime<Utc>) -> String {
    let at = at.with_timezone(&Local);
    let today = at.date_naive() == Local::now().date_naive();
    let form = if today { "%H:%M:%S" } else { "%d %b %H:%M" };
    at.format(form).to_string()
}

fn empty(words: &str) -> El {
    col()
        .w_full()
        .h(180.0)
        .center()
        .child(text(words.to_string()).font(BODY).color(muted()))
}

fn notices(journal: &Journal) -> El {
    if journal.told.is_empty() {
        return empty(i18n::or("Nothing to tell yet.", "toast_center.empty"));
    }
    let mut list = col().w_full().gap(4.0);
    for (at, told) in journal.told.iter().enumerate() {
        let (glyph, tint) = if told.bad {
            (&icons::WARNING, red())
        } else {
            (&icons::CHECK, green())
        };
        list = list.child(
            row()
                .key(format!("told-{at}"))
                .w_full()
                .py(9.0)
                .gap(12.0)
                .child(icon(glyph, 16.0).color(tint))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(3.0)
                        .child(text(told.title.clone()).font(STRONG).color(ink()).wrap())
                        .child(text(told.detail.clone()).font(LABEL).color(muted()).wrap()),
                )
                .child(text(when(told.at)).font(LABEL).color(muted())),
        );
    }
    list
}

fn log(journal: &Journal) -> El {
    let shown = journal
        .log
        .iter()
        .filter(|e| journal.filter.matches(e.level));
    let mut list = col().w_full().gap(6.0);
    let mut any = false;
    // Older lines are in the exported file.
    for (at, entry) in shown.take(150).enumerate() {
        any = true;
        let tint = match entry.level {
            LogLevel::Info => muted(),
            LogLevel::Warn => amber(),
            LogLevel::Error => red(),
        };
        list = list.child(
            row()
                .key(format!("log-{at}"))
                .w_full()
                .gap(12.0)
                .child(text(when(entry.at)).font(LABEL).color(muted()))
                .child(
                    el().w(38.0)
                        .child(text(entry.level.label()).font(LABEL).color(tint)),
                )
                .child(
                    text(entry.message.clone())
                        .font(LABEL.lh(17.0))
                        .color(ink())
                        .wrap()
                        .grow(1.0)
                        .shrink(),
                ),
        );
    }
    if any {
        list
    } else {
        empty("No lines of this kind.")
    }
}

pub fn view(s: &State) -> El {
    let journal = &s.areas.system.journal;
    let title = i18n::or("Notifications", "toast_center.title");
    let tabs = row()
        .gap(6.0)
        .child(
            chip("journal-told", title, !journal.shows_log)
                .on_press(|s: &mut State| s.areas.system.journal.shows_log = false),
        )
        .child(
            chip("journal-log", "Activity log", journal.shows_log)
                .on_press(|s: &mut State| s.areas.system.journal.shows_log = true),
        );
    let mut body = col().w_full().gap(14.0).child(tabs);
    if journal.shows_log {
        let mut filters = row().gap(6.0);
        for filter in LogFilter::ALL {
            let on = *filter == journal.filter;
            let name = filter.label();
            filters = filters.child(
                chip(&format!("log-filter-{name}"), name, on)
                    .on_press(move |s: &mut State| s.areas.system.journal.filter = *filter),
            );
        }
        body = body.child(filters);
    }
    let list = if journal.shows_log {
        log(journal)
    } else {
        notices(journal)
    };
    body = body.child(
        el().key(if journal.shows_log {
            "journal-lines"
        } else {
            "journal-notices"
        })
        .w_full()
        .h(330.0)
        .scroll(ScrollSpec::default())
        .child(list),
    );
    let mut buttons = row().gap(10.0);
    if journal.shows_log {
        buttons = buttons
            .child(
                button("log-copy", &icons::COPY, i18n::or("Copy", "common.copy")).on_press(
                    |s: &mut State, tx: &mut Tx| {
                        let shown = s.areas.system.journal.shown();
                        tx.copy(format_log_report(&shown, &context(s), Utc::now()));
                        s.toast("Copied", "The log is on the clipboard, without secrets");
                    },
                ),
            )
            .child(
                button(
                    "log-save",
                    &icons::SAVE,
                    i18n::or("Export", "common.export"),
                )
                .on_press(export),
            );
    } else if !journal.told.is_empty() {
        let clear = i18n::or("Clear history", "toast_center.clear");
        buttons = buttons.child(button("told-clear", &icons::TRASH, clear).on_press(
            |s: &mut State| {
                let journal = &mut s.areas.system.journal;
                journal.told.clear();
                journal.unread = 0;
            },
        ));
    }
    buttons = buttons.child(
        primary("journal-close", i18n::or("Close", "common.close")).on_press(State::close_dialog),
    );
    dialog_card(title, 640.0, body, buttons)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_are_kept_and_counted() {
        let mut s = State::default();
        for n in 0..50 {
            s.toast("Done", n.to_string());
        }
        s.toast_bad("Broken", "the last one");
        let journal = &s.areas.system.journal;
        assert_eq!((journal.told.len(), journal.unread), (TOLD, TOLD));
        assert!(journal.told[0].bad && journal.log[0].level == LogLevel::Error);
        open(&mut s);
        assert_eq!(s.areas.system.journal.unread, 0);
    }

    #[test]
    fn the_filter_picks_a_level() {
        let mut s = State::default();
        s.log("Everything is fine");
        s.log("The transfer failed");
        s.areas.system.journal.filter = LogFilter::Error;
        assert_eq!(s.areas.system.journal.shown().len(), 1);
    }
}
