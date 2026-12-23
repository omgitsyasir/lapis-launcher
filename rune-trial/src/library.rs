//! The library: a featured banner over a virtualised cover grid.

use rune::{Color, El, GrowthSpec, ScrollSpec, col, el, row, spacer, text, text_input};

use crate::state::{State, picture};
use crate::theme::*;
use crate::ui::{button, shade};

const CARD_W: f32 = 168.0;
const CARD_H: f32 = 252.0;
const GAP: f32 = 20.0;
const PAD: f32 = 32.0;

pub fn view(s: &State, width: f32) -> El {
    let visible = s.visible();
    let columns = (((width - PAD * 2.0 + GAP) / (CARD_W + GAP)) as usize).max(1);
    let banner = s.query.text.is_empty() && !s.games.is_empty();
    let lead = usize::from(banner);
    let lines = visible.len().div_ceil(columns);
    let rows = col()
        .key("library-rows")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            lead + lines,
            CARD_H + 60.0,
            |_: &State, i| format!("row-{i}").into(),
            move |s: &State, i| {
                if i < lead {
                    return featured(s);
                }
                let start = (i - lead) * columns;
                let mut line = row().w_full().px(PAD).py(10.0).gap(GAP);
                for &game in s.visible().iter().skip(start).take(columns) {
                    line = line.child(card(s, game));
                }
                line
            },
        );
    let list = col()
        .key("library-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(rows);
    col()
        .w_full()
        .h_full()
        .child(toolbar(s, visible.len()))
        .child(list)
}

fn toolbar(s: &State, count: usize) -> El {
    let search = text_input(&s.query, BODY.lh(22.0))
        .key("search")
        .label("Search library")
        .single_line()
        .w(260.0)
        .color(TEXT)
        .placeholder("Search library", MUTED)
        .on_edit(|s: &mut State| &mut s.query);
    let filter = |key: &'static str, label: &'static str, on: bool, value: bool| {
        button(key, label, if on { ACCENT } else { SURFACE })
            .on_press(move |s: &mut State| s.installed_only = value)
    };
    row()
        .w_full()
        .h(64.0)
        .px(PAD)
        .gap(10.0)
        .center_y()
        .child(text("Library").font(HEADING).color(TEXT))
        .child(
            text(format!(
                "{count} {}",
                if count == 1 { "game" } else { "games" }
            ))
            .font(LABEL)
            .color(MUTED),
        )
        .child(spacer())
        .child(filter("all", "All", !s.installed_only, false))
        .child(filter("installed", "Installed", s.installed_only, true))
        .child(
            row()
                .px(12.0)
                .h(36.0)
                .radius(10.0)
                .center_y()
                .fill(SURFACE)
                .child(search),
        )
}

fn featured(s: &State) -> El {
    let Some((index, game)) = s.games.iter().enumerate().find(|(_, g)| g.installed) else {
        return el();
    };
    let copy = col()
        .pin(Some(28.0), None, Some(28.0), Some(24.0))
        .gap(8.0)
        .child(text("CONTINUE PLAYING").font(LABEL).color(TEXT.alpha(0.7)))
        .child(text(game.title.clone()).font(DISPLAY).color(TEXT))
        .child(text(game.genres.clone()).font(BODY).color(TEXT.alpha(0.75)))
        .child(
            row().mt(6.0).child(
                button("featured-open", "View game", ACCENT)
                    .on_press(move |s: &mut State| s.open = Some(index)),
            ),
        );
    el().w_full().px(PAD).py(10.0).child(
        el().key("featured")
            .w_full()
            .h(280.0)
            .clip_rounded(20.0)
            .child(picture(&game.hero).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            .child(shade(Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.82)))
            .child(copy),
    )
}

fn card(s: &State, index: usize) -> El {
    let game = &s.games[index];
    let dot = if game.installed {
        INSTALLED
    } else {
        MUTED.alpha(0.5)
    };
    let status = if game.installed {
        "Installed"
    } else {
        "Not installed"
    };
    col()
        .key(game.id.clone())
        .role("button")
        .label(game.title.clone())
        .focusable(true)
        .w(CARD_W)
        .gap(8.0)
        .hover_scale(1.04)
        .press_scale(0.97)
        .on_press(move |s: &mut State| s.open = Some(index))
        .child(
            picture(&game.cover)
                .size(CARD_W, CARD_H)
                .radius(14.0)
                .border(1.0, Color::WHITE.alpha(0.1))
                .shadow(10.0, 24.0, Color::BLACK.alpha(0.5)),
        )
        .child(text(game.title.clone()).font(BODY).color(TEXT).truncate())
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(el().size(6.0, 6.0).radius(3.0).fill(dot))
                .child(text(status).font(LABEL).color(MUTED)),
        )
}
