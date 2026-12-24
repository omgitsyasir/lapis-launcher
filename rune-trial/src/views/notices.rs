//! What the engine is doing: the corner notice and install progress.

use rune::{Color, El, Spring, Transition, col, el, row, text};

use super::widgets::*;
use crate::data::Game;
use crate::engine::Job;
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;

const BAR: f32 = 206.0;
/// More downloads than this wait their turn for a card.
const SHOWN: usize = 3;

fn shell(key: &str, game: Option<&Game>, tint: Color) -> El {
    let mut card = row()
        .key(key.to_string())
        .role("status")
        .w(360.0)
        .padding(12.0)
        .gap(14.0)
        .radius(round(20.0))
        .center_y()
        .fill(elevated().alpha(0.92))
        .border(1.0, tint.alpha(0.4))
        .backdrop_blur(30.0)
        .shadow(16.0, 50.0, tint.alpha(0.35))
        .transition(Transition::offset(0.0, 40.0).combined(Transition::opacity()))
        .transition_motion(Spring::new(0.45, 0.3), Spring::new(0.3, 0.0));
    if let Some(game) = game {
        card = card.child(
            picture(&game.art.thumb)
                .size(84.0, 48.0)
                .radius(round(10.0)),
        );
    }
    card
}

fn amount(job: &Job) -> String {
    let gb = |bytes: u64| bytes as f64 / 1e9;
    let mut line = match job.total {
        Some(total) => format!("{:.1} of {:.1} GB", gb(job.done), gb(total)),
        None => format!("{:.1} GB", gb(job.done)),
    };
    if let Some(speed) = job.speed.filter(|s| *s > 0.0) {
        line += &format!("  ·  {:.1} MB/s", speed / 1e6);
    }
    line
}

fn progress(s: &State, job: &Job) -> El {
    let game = s.games.iter().find(|g| g.record() == job.game);
    let tint = game.map_or(blue(), |g| g.art.palette.accent());
    let share = match job.total.filter(|&t| t > 0) {
        Some(total) => (job.done as f32 / total as f32).min(1.0),
        None => 0.0,
    };
    let id = job.id;
    let title = game.map_or("Installing", |g| g.title.as_str());
    shell(&format!("install-{id}"), game, tint)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(7.0)
                .child(text(title.to_string()).font(STRONG).color(ink()).truncate())
                .child(text(amount(job)).font(LABEL).color(muted()))
                .child(
                    el().w(BAR).h(5.0).radius(2.5).fill(edge()).child(
                        el().h(5.0)
                            .radius(2.5)
                            .fill(tint)
                            .animated_width((BAR * share).max(5.0), Spring::new(0.4, 0.0)),
                    ),
                ),
        )
        .child(
            outline(&format!("cancel-{id}"), &icons::STOP, "", muted())
                .label("Cancel install")
                .on_press(move |s: &mut State| s.cancel_job(id)),
        )
}

/// The stack in the bottom right corner.
pub fn corner(s: &State) -> Option<El> {
    // The Downloads page lists them itself, and a dialog's buttons must stay clear.
    let shown = if s.page == Page::Transfers || s.dialog.is_some() {
        0
    } else {
        SHOWN
    };
    if (s.live.jobs.is_empty() || shown == 0) && s.live.notice.is_none() {
        return None;
    }
    let mut stack = col().pin(None, None, Some(24.0), Some(24.0)).gap(12.0);
    for job in s.live.jobs.iter().take(shown) {
        stack = stack.child(progress(s, job));
    }
    if let Some(notice) = &s.live.notice {
        let game = notice.game.and_then(|g| s.games.get(g));
        let tint = match game {
            _ if notice.bad => red(),
            Some(game) => game.art.palette.accent(),
            None => blue(),
        };
        stack = stack.child(
            shell("notice", game, tint).child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(7.0)
                    .child(
                        text(notice.title.clone())
                            .font(STRONG)
                            .color(ink())
                            .truncate(),
                    )
                    .child(
                        text(notice.detail.clone())
                            .font(LABEL)
                            .color(muted())
                            .wrap(),
                    ),
            ),
        );
    }
    Some(stack)
}
