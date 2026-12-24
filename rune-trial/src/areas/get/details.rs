//! Everything the engine says about one transfer.

use chrono::{DateTime, Local, Utc};
use lapis_engine::TransferJob;
use rune::{El, ScrollSpec, col, el, icon, row, spacer, text};

use super::queue;
use super::queue_rules::LIMITS;
use super::queue_view::{amounts, bar, problem, state};
use super::trouble;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::*;

const WIDTH: f32 = 640.0;
const LOG_LINES: usize = 14;

fn when(at: Option<DateTime<Utc>>) -> String {
    at.map_or("Not yet".into(), |at| {
        at.with_timezone(&Local)
            .format("%-d %b %Y, %H:%M:%S")
            .to_string()
    })
}

fn steps(job: &TransferJob) -> El {
    let mut list = col().w_full().gap(6.0);
    for step in &job.steps {
        use lapis_domain::TransferState::*;
        let (glyph, tint) = match step.state {
            Completed => (&icons::CHECK, green()),
            Running => (&icons::DOWNLOAD, blue()),
            Failed => (&icons::WARNING, red()),
            _ => (&icons::CLOCK, muted()),
        };
        let mut line = row()
            .w_full()
            .gap(9.0)
            .center_y()
            .child(icon(glyph, 14.0).color(tint))
            .child(text(step.name.clone()).font(BODY).color(ink()))
            .child(spacer());
        if let Some(share) = step.progress {
            let percent = format!("{:.0}%", share * 100.0);
            line = line.child(text(percent).font(LABEL).color(muted()));
        }
        list = list.child(line);
    }
    list
}

fn limits(s: &State, job: &TransferJob) -> El {
    let id = job.id;
    let own = s.ui.transfer_speed_limits.get(&id.to_string());
    let now = own.map_or("shared".to_string(), u32::to_string);
    let mut options = vec![("shared", "As in Settings")];
    options.extend(LIMITS);
    labelled(
        "Speed limit",
        super::settings::LIMIT_NOTE,
        choice("get-limit", &options, &now, move |s, value| {
            queue::limit(s, id, value.parse().ok());
        }),
    )
}

/// Lines of output in a dark box of their own.
pub fn console(lines: impl Iterator<Item = String>) -> El {
    let mut log = col()
        .w_full()
        .padding(12.0)
        .gap(3.0)
        .radius(10.0)
        .fill(surface())
        .border(1.0, edge());
    for line in lines {
        log = log.child(text(line).font(LABEL.mono()).color(muted()).wrap_anywhere());
    }
    log
}

pub fn dialog(s: &State) -> El {
    let queue = &s.areas.get.queue;
    let Some(job) = queue.open.and_then(|id| queue.job(id)) else {
        let gone = note("This download is no longer in the list.");
        return dialog_card("Download", 420.0, gone, close());
    };
    let (glyph, name, tint) = state(job);
    let mut body = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(pill(glyph, name, tint))
                .child(text(amounts(job)).font(BODY).color(muted()).truncate()),
        )
        .child(bar(job, WIDTH - 48.0));
    if let Some(graph) = super::graph::view(queue.speeds.get(&job.id), 70.0, tint) {
        body = body.child(graph);
    }
    if let Some(words) = problem(job) {
        body = body.child(trouble(words));
    }
    if !job.steps.is_empty() {
        body = body.child(steps(job));
    }
    let from = job.source_label.clone().unwrap_or(job.driver_key.clone());
    let mut facts = col()
        .w_full()
        .child(fact("From", from))
        .child(fact(
            "Into",
            job.destination.clone().unwrap_or("Not chosen yet".into()),
        ))
        .child(fact("Queued", when(Some(job.created_at))))
        .child(fact("Started", when(job.started_at)))
        .child(fact("Ended", when(job.ended_at)))
        .child(fact("Attempt", job.attempt.to_string()));
    if let Some(error) = &job.error {
        facts = facts.child(fact("Error code", error.code.clone()));
    }
    if let Some(hash) = &job.expected_tree_hash {
        facts = facts.child(fact("Expected contents", hash.to_string()));
    }
    body = body.child(facts);
    if job.state.is_active() {
        body = body.child(limits(s, job));
    }
    if let Some(state) = &job.driver_state {
        body = body.child(folding(s, "get.transfer.state", "Driver notes", || {
            console(std::iter::once(state.clone()))
        }));
    }
    if !job.log_tail.is_empty() {
        let from = job.log_tail.len().saturating_sub(LOG_LINES);
        body = body.child(console(job.log_tail[from..].iter().cloned()));
    }
    let scrolled = el()
        .w_full()
        .max_h(480.0)
        .scroll(ScrollSpec::default())
        .child(body);
    let mut buttons = row().gap(10.0);
    if let Some(folder) = job.destination.clone() {
        buttons = buttons.child(
            button("transfer-folder", &icons::FOLDER, "Open folder")
                .h(38.0)
                .on_press(move |s: &mut State| open_folder(s, &folder)),
        );
    }
    dialog_card(&job.title, WIDTH, scrolled, buttons.child(close()))
}

fn open_folder(s: &mut State, folder: &str) {
    let folder = std::path::PathBuf::from(folder);
    s.aside(
        move || {
            let there = folder.is_dir();
            crate::system::open_folder(&folder);
            there
        },
        |s, there| {
            if !there {
                s.toast_bad(
                    "The folder is not there yet",
                    "It is made once the files are complete",
                );
            }
        },
    );
}

pub fn close() -> El {
    primary("dialog-close", "Close").on_press(|s: &mut State| s.close_dialog())
}
