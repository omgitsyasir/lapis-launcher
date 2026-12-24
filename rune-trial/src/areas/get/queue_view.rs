//! The Downloads page: what is on its way, then what has ended.

use lapis_domain::TransferState;
use lapis_engine::TransferJob;
use rune::{Color, El, Icon, Spring, col, el, icon, row, spacer, text};

use super::queue::{self, finished};
use super::queue_rules::*;
use super::{act, bytes, empty, page, trouble};
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::*;
use crate::views::widgets::{outline, panel, picture};

pub fn state(job: &TransferJob) -> (&'static Icon, &'static str, Color) {
    match job.state {
        TransferState::Queued => (&icons::CLOCK, "Queued", muted()),
        TransferState::Running => (&icons::DOWNLOAD, "Downloading", blue()),
        TransferState::Paused => (&icons::PAUSE, "Paused", amber()),
        TransferState::Completed => (&icons::CHECK, "Finished", green()),
        TransferState::Failed => (&icons::WARNING, "Failed", red()),
        TransferState::Cancelled => (&icons::STOP, "Cancelled", muted()),
        TransferState::Interrupted => (&icons::WARNING, "Interrupted", amber()),
    }
}

/// `6.2 of 14.1 GB · 48.0 MB/s · 2 h 5 min left`.
pub fn amounts(job: &TransferJob) -> String {
    let mut parts = vec![match job.bytes_total {
        Some(total) => format!("{} of {}", bytes(job.bytes_done), bytes(total)),
        None => bytes(job.bytes_done),
    }];
    if job.state == TransferState::Running {
        if let Some(speed) = job.bytes_per_second.filter(|s| *s > 0.0) {
            parts.push(format!("{}/s", bytes(speed as u64)));
        }
        parts.extend(time_left(job));
    }
    parts.join("  ·  ")
}

pub fn bar(job: &TransferJob, width: f32) -> El {
    let (_, _, tint) = state(job);
    let full = width * share(job).unwrap_or(0.0);
    el().w(width).h(6.0).radius(3.0).fill(edge()).child(
        el().h(6.0)
            .radius(3.0)
            .fill(tint)
            .animated_width(full, Spring::new(0.4, 0.0)),
    )
}

/// What went wrong and what the engine suggests.
pub fn problem(job: &TransferJob) -> Option<String> {
    if from_depot(job) && job.state != TransferState::Completed {
        return Some(
            "Started by the depot extension in the installed launcher. It cannot be carried \
             on here; get the game from Steam or from your own server."
                .into(),
        );
    }
    let error = job.error.as_ref()?;
    let mut words = error.message.clone();
    if let Some(action) = &error.action {
        words = format!("{words} {action}");
    }
    Some(words)
}

/// A small icon button with a name for its tooltip.
fn tool(key: String, glyph: &'static Icon, name: &str) -> El {
    outline(&key, glyph, "", muted())
        .label(name.to_string())
        .help(name.to_string())
}

fn tools(s: &State, job: &TransferJob, place: Option<(usize, usize)>) -> El {
    let id = job.id;
    let free = !s.areas.get.queue.busy.contains(&id);
    let mut line = row().gap(6.0).center_y();
    if let Some((at, count)) = place.filter(|(_, count)| *count > 1) {
        line = line
            .child(act(
                tool(format!("up-{id}"), &icons::UP, "Move up"),
                at > 0,
                move |s| queue::reorder(s, id, true),
            ))
            .child(act(
                tool(format!("down-{id}"), &icons::DOWN, "Move down"),
                at + 1 < count,
                move |s| queue::reorder(s, id, false),
            ));
    }
    if can_pause(job) {
        line = line.child(act(
            tool(format!("pause-{id}"), &icons::PAUSE, "Pause"),
            free,
            move |s| queue::pause(s, id),
        ));
    }
    if can_resume(job) {
        let name = if job.state == TransferState::Failed {
            "Try again"
        } else {
            "Resume"
        };
        line = line.child(act(
            tool(format!("resume-{id}"), &icons::PLAY, name),
            free,
            move |s| queue::resume(s, id),
        ));
    }
    line = line.child(if job.state.is_active() {
        act(
            tool(format!("cancel-{id}"), &icons::STOP, "Cancel"),
            free,
            move |s| queue::cancel(s, id),
        )
    } else {
        let name = if loses_files(job) {
            "Delete the partial download"
        } else {
            "Remove from the list"
        };
        act(
            tool(format!("discard-{id}"), &icons::TRASH, name),
            free,
            move |s| queue::discard(s, id),
        )
    });
    line.child(
        tool(format!("details-{id}"), &icons::INFO, "Details")
            .on_press(move |s: &mut State| queue::show(s, id)),
    )
}

fn card(s: &State, job: &TransferJob, room: f32, place: Option<(usize, usize)>) -> El {
    let (glyph, name, tint) = state(job);
    let game = job.game_id.and_then(|id| s.find(&id.to_string()));
    let art = game.and_then(|g| s.games.get(g)).map(|g| &g.art.thumb);
    let mut head = row().w_full().gap(14.0).center_y();
    head = head.child(match art {
        Some(art) => picture(art).size(98.0, 56.0).radius(9.0),
        None => el()
            .size(98.0, 56.0)
            .radius(9.0)
            .center()
            .fill(veil(0.04))
            .child(icon(&icons::PACKAGE, 22.0).color(muted())),
    });
    let from = job.source_label.clone().unwrap_or(job.driver_key.clone());
    let line = if from.is_empty() {
        amounts(job)
    } else {
        format!("{}  ·  from {from}", amounts(job))
    };
    head = head
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(6.0)
                .child(text(job.title.clone()).font(STRONG).color(ink()).truncate())
                .child(text(line).font(LABEL).color(muted()).truncate()),
        )
        .child(pill(glyph, name, tint))
        .child(tools(s, job, place));
    let mut card = panel()
        .key(format!("transfer-{}", job.id))
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .child(head);
    if job.state.is_active() {
        card = card.child(bar(job, room - 28.0));
        let speeds = s.areas.get.queue.speeds.get(&job.id);
        if let Some(graph) = super::graph::view(speeds, 44.0, tint) {
            card = card.child(graph);
        }
    }
    if let Some(words) = problem(job) {
        card = card.child(note(words));
    }
    card
}

fn heading(name: &str, detail: String) -> El {
    row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text(name.to_string()).font(HEADING).color(ink()))
        .child(text(detail).font(LABEL).color(muted()))
}

fn summary(now: &[&TransferJob]) -> String {
    let left: u64 = now.iter().map(|j| left(j)).sum();
    let speed: f64 = now
        .iter()
        .filter(|j| j.state == TransferState::Running)
        .filter_map(|j| j.bytes_per_second)
        .sum();
    let mut words = format!("{} left", bytes(left));
    if speed > 0.0 {
        words += &format!("  ·  {}/s", bytes(speed as u64));
    }
    words
}

pub fn view(s: &State, width: f32) -> El {
    let queue = &s.areas.get.queue;
    let room = width - super::PAD * 2.0;
    let now = active(&queue.jobs, &s.ui.transfer_priority);
    let past = past(&queue.jobs);
    let running = now.iter().any(|j| can_pause(j));
    let paused = now
        .iter()
        .any(|j| j.state == TransferState::Paused && can_resume(j));
    let (clearable, _) = finished(&queue.jobs);
    let mut buttons = row().gap(8.0).center_y();
    if !now.is_empty() {
        buttons = buttons
            .child(act(
                button("pause-all", &icons::PAUSE, "Pause all"),
                running,
                queue::pause_all,
            ))
            .child(act(
                button("resume-all", &icons::PLAY, "Resume all"),
                paused,
                queue::resume_all,
            ));
    }
    if clearable > 0 {
        let name = if queue.clearing {
            "Clearing…"
        } else {
            "Clear finished"
        };
        buttons = buttons.child(act(
            button("clear-finished", &icons::TRASH, name),
            !queue.clearing,
            queue::clear_finished,
        ));
    }
    buttons = buttons.child(
        button("download-settings", &icons::SETTINGS, "Settings").on_press(|s: &mut State| {
            s.section = crate::areas::Section::Downloads;
            s.visit(Page::Settings);
        }),
    );
    let mut body = col().w_full().gap(12.0);
    if let Some(error) = &queue.error {
        body = body.child(trouble(format!("The downloads could not be read. {error}")));
    } else if !queue.loaded {
        body = body.child(note("Reading the downloads…"));
    } else if queue.jobs.is_empty() {
        body = body.child(empty(
            "Nothing is downloading",
            "Choose Install on a game that one of your Lapis servers has, and it shows here.",
        ));
    }
    if !now.is_empty() {
        body = body.child(heading("On their way", summary(&now)));
        for (at, job) in now.iter().enumerate() {
            body = body.child(card(s, job, room, Some((at, now.len()))));
        }
        body = body.child(note(
            "Two run at a time; the rest wait. The order here is the order Resume all starts \
             them in. Downloads that already wait keep their place.",
        ));
    }
    if !past.is_empty() {
        body = body
            .child(el().h(6.0))
            .child(heading("Ended", String::new()));
        for job in past {
            body = body.child(card(s, job, room, None));
        }
    }
    page("transfers", "Downloads", buttons, body.child(spacer()))
}
