//! One game's page: the banner, tabs and what each tab shows.

use rune::{El, ScrollSpec, Spring, Transition, col, el, icon, row, text};

use super::widgets::*;
use crate::areas;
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
        .child(tabs(s, index, game))
        .child(body(s, index, game, room, height))
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(8.0)
                .gap(16.0)
                .child(text("More from your library").font(HEADING).color(ink()))
                .child(super::home::shelf(s, room)),
        )
}

fn tabs(s: &State, index: usize, game: &Game) -> El {
    let p = game.art.palette;
    let mut bar = row().w_full().px(PAD).gap(21.0);
    for (tab, key, glyph, label) in [
        (Tab::Overview, "tab-overview", &icons::INFO, "Overview"),
        (
            Tab::Achievements,
            "tab-achievements",
            &icons::STAR,
            "Achievements",
        ),
        (
            Tab::Media,
            "tab-media",
            &icons::FILM,
            "Trailers & screenshots",
        ),
        (Tab::Activity, "tab-activity", &icons::CLOCK, "Activity"),
        (Tab::Saves, "tab-saves", &icons::SAVE, "Saves"),
        (Tab::Launch, "tab-launch", &icons::CONTROLLER, "Launch"),
        (Tab::Discord, "tab-discord", &icons::DISCORD, "Discord"),
        (Tab::Edit, "tab-edit", &icons::EDIT, "Edit"),
    ] {
        // Steam may know of some that were not fetched yet; the tab has the button for that.
        if tab == Tab::Achievements && s.records.achievements.is_empty() && game.meta.app.is_none()
        {
            continue;
        }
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
                .on_press(move |s: &mut State| s.show_tab(index, tab))
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(icon(glyph, 15.0).color(if on { p.accent() } else { muted() }))
                        .child(
                            text(label)
                                .font(STRONG)
                                .color(if on { ink() } else { muted() }),
                        ),
                )
                .child(line),
        );
    }
    col()
        .w_full()
        .child(bar)
        .child(el().w_full().h(1.0).fill(edge()))
}

fn week(game: &Game) -> El {
    panel()
        .padding(22.0)
        .gap(16.0)
        .child(text("Last 7 days").font(STRONG).color(ink()))
        .child(week_chart(&game.week, game.art.palette, 140.0))
}

fn body(s: &State, index: usize, game: &Game, room: f32, height: f32) -> El {
    let (key, page) = match s.tab {
        Tab::Overview => (
            "overview",
            col()
                .gap(20.0)
                .child(super::summary::view(s, index, game, room))
                .child(super::info::overview(s, index, game, room, week(game))),
        ),
        Tab::Media => ("media", super::media::view(s, index, game, room, height)),
        Tab::Achievements => ("achievements", super::achievements::view(s, index, room)),
        Tab::Activity => (
            "activity",
            col()
                .gap(20.0)
                .child(week(game))
                .child(super::achievements::sessions(game, &s.records)),
        ),
        Tab::Saves => ("saves", areas::launch::saves_tab(s, index, room)),
        Tab::Launch => ("launch", areas::launch::tab(s, index, room)),
        Tab::Discord => ("discord", areas::discord::tab(s, index, room)),
        Tab::Edit => ("edit", areas::edit::tab(s, index, room)),
    };
    col().w_full().px(PAD).py(20.0).child(
        page.key(key)
            .w_full()
            .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
            .transition_motion(Spring::new(0.4, 0.1), Spring::new(0.01, 0.0)),
    )
}
