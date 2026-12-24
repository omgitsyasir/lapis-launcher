//! The Activity drawer: downloads under way, the last saves, and the log.

use chrono::{DateTime, Local, Utc};
use rune::{Color, El, ScrollSpec, Spring, Transition, Tx, col, el, icon, row, spacer, text};

use super::controls::{button, chip, note};
use super::widgets::*;
use crate::areas::library::log::{self, Loading};
use crate::areas::library::memo;
use crate::icons;
use crate::logic::routes::{DrawerTab, LogFilter, LogLevel};
use crate::state::{Page, State, Tab};
use crate::theme::*;

const WIDE: f32 = 400.0;
/// Lines of the log that are drawn; Copy and Save take all of them.
const LINES: usize = 200;

pub fn view(s: &State) -> Option<El> {
    let tab = s.areas.library.log.open?;
    let mut tabs = row().w_full().gap(6.0).center_y();
    for each in DrawerTab::ALL {
        let key = format!("activity-{}", each.label());
        tabs = tabs.child(
            chip(&key, each.label(), *each == tab)
                .on_press(move |s: &mut State| log::open(s, *each)),
        );
    }
    let close = el()
        .key("activity-close")
        .role("button")
        .label("Close Activity")
        .focusable(true)
        .size(32.0, 32.0)
        .radius(8.0)
        .center()
        .hover(veil(0.07))
        .on_press(|s: &mut State| s.areas.library.log.open = None)
        .child(icon(&icons::CLOSE, 13.0).color(muted()));
    let body = match tab {
        DrawerTab::Transfers => downloads(s),
        DrawerTab::Saves => saves(s),
        DrawerTab::Logs => logs(s),
    };
    Some(
        col()
            .key("activity")
            .role("complementary")
            .label("Activity")
            .pin(None, Some(super::shell::BAR_H + 1.0), Some(0.0), Some(0.0))
            .w(WIDE)
            .padding(18.0)
            .gap(14.0)
            .fill(elevated().alpha(0.97))
            .border(1.0, edge())
            .shadow(20.0, 70.0, Color::BLACK.alpha(0.5))
            .transition(Transition::offset(40.0, 0.0).combined(Transition::opacity()))
            .transition_motion(Spring::new(0.35, 0.05), Spring::new(0.18, 0.0))
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(text("Activity").font(HEADING).color(ink()))
                    .child(spacer())
                    .child(close),
            )
            .child(tabs)
            .child(body),
    )
}

fn scrolled(key: &'static str, list: El) -> El {
    col()
        .key(key)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(list)
}

fn downloads(s: &State) -> El {
    let mut list = col().w_full().gap(10.0);
    if s.live.jobs.is_empty() {
        list = list.child(note(
            "Nothing is downloading. Installs show their progress here.",
        ));
    }
    let index = memo::index(s);
    for job in &s.live.jobs {
        let title = index.place(&job.game).and_then(|i| s.games.get(i));
        let title = title.map_or("A game", |g| &g.title);
        let share = job
            .total
            .filter(|&t| t > 0)
            .map(|total| (job.done as f32 / total as f32).min(1.0));
        let speed = job.speed.map_or(String::new(), |bytes| {
            format!("  ·  {:.1} MB/s", bytes / 1e6)
        });
        let said = share.map_or("Starting".to_string(), |s| format!("{:.0}%", s * 100.0));
        let id = job.id;
        list = list.child(
            panel()
                .key(format!("job-{id}"))
                .w_full()
                .padding(14.0)
                .gap(9.0)
                .child(text(title.to_string()).font(STRONG).color(ink()).truncate())
                .child(
                    el().w(WIDE - 66.0)
                        .h(6.0)
                        .radius(3.0)
                        .fill(veil(0.08))
                        .child(
                            el().h(6.0)
                                .w((WIDE - 66.0) * share.unwrap_or(0.0))
                                .radius(3.0)
                                .fill(blue()),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(text(format!("{said}{speed}")).font(LABEL).color(muted()))
                        .child(spacer())
                        .child(
                            button(&format!("job-stop-{id}"), &icons::STOP, "Cancel")
                                .h(30.0)
                                .on_press(move |s: &mut State| s.cancel_job(id)),
                        ),
                ),
        );
    }
    let all = button("activity-downloads", &icons::DOWNLOAD, "Open Downloads").on_press(
        |s: &mut State| {
            s.areas.library.log.open = None;
            s.visit(Page::Transfers);
        },
    );
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .child(scrolled("activity-jobs", list))
        .child(all)
}

/// How long ago, in a word or two.
fn ago(at: DateTime<Utc>) -> String {
    let gone = Utc::now().signed_duration_since(at);
    match gone.num_minutes() {
        ..1 => "Just now".into(),
        m @ 1..60 => format!("{m} min ago"),
        m @ 60..1440 => format!("{} h ago", m / 60),
        m => format!("{} d ago", m / 1440),
    }
}

fn saves(s: &State) -> El {
    let log = &s.areas.library.log;
    let index = memo::index(s);
    let mut list = col().w_full().gap(4.0);
    match &log.saves_state {
        Loading::Busy if log.saves.is_empty() => list = list.child(note("Reading the saves…")),
        Loading::Failed(why) => {
            let words = format!("The saves could not be read: {why}");
            list = list.child(text(words).font(BODY).color(red()).wrap());
        }
        Loading::Idle if log.saves.is_empty() => {
            list = list.child(note(
                "No saves are kept yet. Lapis keeps a copy each time you finish playing.",
            ));
        }
        _ => {}
    }
    for (at, save) in log.saves.iter().enumerate() {
        let game = index.place(&save.game_id.to_string());
        let title = game.and_then(|i| s.games.get(i));
        let title = title.map_or("A game no longer here", |g| &g.title);
        let size = save
            .size_bytes
            .map_or(String::new(), |b| format!("  ·  {}", size_text(b as f64)));
        let label = save
            .label
            .as_ref()
            .map_or(String::new(), |label| format!("  ·  {label}"));
        let mut line = row()
            .key(format!("save-{at}"))
            .role("button")
            .label(format!("Saves of {title}"))
            .focusable(true)
            .w_full()
            .h(52.0)
            .px(10.0)
            .gap(10.0)
            .radius(9.0)
            .center_y()
            .hover(veil(0.05))
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(5.0)
                    .child(text(title.to_string()).font(STRONG).color(ink()).truncate())
                    .child(
                        text(format!("{}{size}{label}", ago(save.saved_at)))
                            .font(LABEL)
                            .color(muted())
                            .truncate(),
                    ),
            );
        if save.conflict {
            line = line.child(super::badges::pill(&icons::WARNING, "Set aside", amber()));
        }
        if let Some(i) = game {
            line = line.on_press(move |s: &mut State| {
                s.areas.library.log.open = None;
                s.open(i, "none");
                s.show_tab(i, Tab::Saves);
            });
        }
        list = list.child(line);
    }
    scrolled("activity-saves", list)
}

fn logs(s: &State) -> El {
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
