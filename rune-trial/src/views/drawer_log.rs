//! The log's tab of the Activity drawer.

use chrono::Local;
use rune::{El, Tx, col, el, row, text};

use super::controls::{button, chip, note};
use super::drawer::scrolled;
use crate::areas::library::log;
use crate::icons;
use crate::logic::routes::{LogFilter, LogLevel};
use crate::state::State;
use crate::theme::*;

/// Lines of the log that are drawn; Copy and Save take all of them.
const LINES: usize = 200;

pub fn view(s: &State) -> El {
    let now = s.areas.library.log.filter;
    let mut levels = row().w_full().gap(6.0);
    for level in LogFilter::ALL {
        let name = match level {
            LogFilter::Warn => "Warnings",
            LogFilter::Error => "Errors",
            _ => level.label(),
        };
        levels = levels.child(
            chip(&format!("log-{name}"), name, *level == now)
                .h(28.0)
                .on_press(move |s: &mut State| s.areas.library.log.filter = *level),
        );
    }
    let mut list = col().w_full().gap(9.0);
    let mut count = 0;
    for entry in log::lines(s) {
        count += 1;
        if count > LINES {
            continue;
        }
        let tint = match entry.level {
            LogLevel::Info => muted(),
            LogLevel::Warn => amber(),
            LogLevel::Error => red(),
        };
        let at = entry.at.with_timezone(&Local).format("%H:%M:%S");
        list = list.child(
            row()
                .w_full()
                .gap(10.0)
                .child(
                    text(at.to_string())
                        .font(LABEL.lh(18.0))
                        .color(muted())
                        .w(54.0),
                )
                .child(
                    row()
                        .h(18.0)
                        .center_y()
                        .child(el().size(7.0, 7.0).radius(3.5).fill(tint)),
                )
                .child(
                    text(entry.message.clone())
                        .font(LABEL.lh(18.0))
                        .color(ink())
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                ),
        );
    }
    if count == 0 {
        list = list.child(note(if now == LogFilter::All {
            "Nothing happened yet since Lapis opened."
        } else {
            "No lines of this kind."
        }));
    } else if count > LINES {
        list = list.child(note(format!(
            "{} older lines are not drawn. Copy and Save take them too.",
            count - LINES
        )));
    }
    let mut ways = row().w_full().gap(8.0);
    if count > 0 {
        ways = ways
            .child(
                button("log-copy", &icons::COPY, "Copy")
                    .help("Passwords, tokens and folder names are taken out")
                    .on_press(|s: &mut State, tx: &mut Tx| log::copy(s, tx)),
            )
            .child(
                button("log-save", &icons::SAVE, "Save to a file")
                    .help("Passwords, tokens and folder names are taken out")
                    .on_press(|s: &mut State, tx: &mut Tx| log::export(s, tx)),
            );
    }
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .child(levels)
        .child(scrolled("activity-log", list))
        .child(ways)
}
