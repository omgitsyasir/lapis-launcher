//! One game's page: the banner, tabs and what each tab shows.

use rune::{El, ScrollSpec, Spring, Transition, col, el, icon, row, text};

use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::state::{State, Tab};
use crate::theme::*;

const PAD: f32 = 28.0;

pub fn view(s: &State, index: usize, width: f32, height: f32) -> El {
    let Some(game) = s.games.get(index) else {
        return el();
    };
    let room = width - PAD * 2.0;
    col()
        .key(format!("game-{index}"))
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(super::banner::view(s, game, index, room, height + 51.0))
        .child(tabs(s, game))
        .child(body(s, game, room, height))
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(8.0)
                .gap(16.0)
                .child(text("More from your library").font(HEADING).color(TEXT))
                .child(super::home::shelf(s, room)),
        )
}

fn tabs(s: &State, game: &Game) -> El {
    let p = game.art.palette;
    let mut bar = row().w_full().px(PAD).gap(24.0);
    for (tab, key, glyph, label) in [
        (Tab::Overview, "tab-overview", &icons::INFO, "Overview"),
        (
            Tab::Media,
            "tab-media",
            &icons::FILM,
            "Trailers & screenshots",
        ),
        (Tab::Activity, "tab-activity", &icons::CLOCK, "Activity"),
    ] {
        let on = s.tab == tab;
        let mut line = el().w_full().h(2.0).radius(1.0);
        if on {
            line = line.fill(p.accent());
        }
        bar = bar.child(
            col()
                .key(key)
                .role("tab")
                .label(label)
                .focusable(true)
                .gap(9.0)
                .on_press(move |s: &mut State| s.tab = tab)
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(icon(glyph, 15.0).color(if on { p.accent() } else { MUTED }))
                        .child(
                            text(label)
                                .font(STRONG)
                                .color(if on { TEXT } else { MUTED }),
                        ),
                )
                .child(line),
        );
    }
    col()
        .w_full()
        .child(bar)
        .child(el().w_full().h(1.0).fill(LINE))
}

/// Wide windows show the description and the week side by side under Overview.
fn body(s: &State, game: &Game, room: f32, height: f32) -> El {
    let about = || {
        let mut card = panel().padding(22.0).gap(12.0).child(
            text(game.genres.clone())
                .font(LABEL)
                .color(game.art.palette.accent()),
        );
        card = card.child(super::badges::all(&game.meta));
        for line in game.description.lines().filter(|l| !l.trim().is_empty()) {
            card = card.child(
                text(line.to_string())
                    .font(BODY.lh(23.0))
                    .color(TEXT)
                    .max_w(720.0)
                    .wrap(),
            );
        }
        card
    };
    let week = || {
        panel()
            .padding(22.0)
            .gap(16.0)
            .child(text("Last 7 days").font(STRONG).color(TEXT))
            .child(week_chart(&game.week, game.art.palette, 140.0))
    };
    let (key, page) = match s.tab {
        Tab::Overview if room >= 1250.0 => (
            "overview",
            row()
                .gap(20.0)
                .child(about().grow(1.0).shrink())
                .child(week().w(room * 0.38)),
        ),
        Tab::Overview => ("overview", about()),
        Tab::Media => ("media", super::media::view(s, game, room, height)),
        Tab::Activity => ("activity", week()),
    };
    col().w_full().px(PAD).py(20.0).child(
        page.key(key)
            .w_full()
            .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
            .transition_motion(Spring::new(0.4, 0.1), Spring::new(0.01, 0.0)),
    )
}
