//! Every game, as wide banners or tall posters, in a virtualised grid.

use rune::{El, GrowthSpec, ScrollSpec, col, el, row, spacer, text, text_input};

use super::widgets::*;
use crate::art::{CARD, POSTER};
use crate::icons;
use crate::state::{Filter, State};
use crate::theme::*;

const GAP: f32 = 18.0;
const PAD: f32 = 28.0;

pub fn view(s: &State, width: f32) -> El {
    let count = s.visible().len();
    let tall = s.posters;
    // Cards grow a little on large screens, and the column count does the rest.
    let grow = (width / 1400.0).clamp(1.0, 1.25);
    let target = grow * if tall { 182.0 } else { 290.0 };
    let room = width - PAD * 2.0;
    let columns = (((room + GAP) / (target + GAP)).round() as usize).max(1);
    let card = (room - GAP * (columns - 1) as f32) / columns as f32;
    let size = if tall { POSTER } else { CARD };
    let rows = col()
        .key(if tall { "rows-tall" } else { "rows-wide" })
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            count.div_ceil(columns),
            card * size.1 as f32 / size.0 as f32 + 66.0,
            |_: &State, i| format!("row-{i}").into(),
            move |s: &State, i| {
                let mut line = row().w_full().px(PAD).py(9.0).gap(GAP);
                for &game in s.visible().iter().skip(i * columns).take(columns) {
                    line = line.child(game_card(s, game, "grid", card, tall));
                }
                line
            },
        );
    let mut list = col()
        .key("library-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(rows);
    if count == 0 {
        list = list.child(
            col()
                .w_full()
                .py(80.0)
                .center_y()
                .gap(8.0)
                .child(text("Nothing here yet").font(HEADING).color(ink()))
                .child(
                    text("Try another filter or search.")
                        .font(BODY)
                        .color(muted()),
                ),
        );
    }
    col()
        .w_full()
        .h_full()
        .child(header(s, count))
        .child(filters(s))
        .child(list)
}

fn header(s: &State, count: usize) -> El {
    let sort = if s.by_title {
        "Sort: Title"
    } else {
        "Sort: Last played"
    };
    row()
        .w_full()
        .px(PAD)
        .py(18.0)
        .gap(10.0)
        .center_y()
        .child(text("Library").font(HEADING).color(ink()))
        .child(
            row()
                .h(22.0)
                .px(9.0)
                .radius(7.0)
                .center()
                .fill(blue().alpha(0.14))
                .child(text(count.to_string()).font(LABEL).color(blue())),
        )
        .child(
            text(format!("of {} titles", s.games.len()))
                .font(BODY)
                .color(muted()),
        )
        .child(spacer())
        .child(
            tab_chip("sort", &icons::SORT, sort, false)
                .on_press(|s: &mut State| s.by_title = !s.by_title),
        )
        .child(el().w(10.0))
        .child(
            tab_chip("banners", &icons::GRID, "Banners", !s.posters)
                .on_press(|s: &mut State| s.posters = false),
        )
        .child(
            tab_chip("posters", &icons::LIBRARY, "Posters", s.posters)
                .on_press(|s: &mut State| s.posters = true),
        )
}

fn filters(s: &State) -> El {
    let mut bar = row().w_full().px(PAD).gap(8.0).center_y();
    for (filter, key, glyph, label) in [
        (Filter::All, "f-all", &icons::LIBRARY, "All"),
        (Filter::Favourites, "f-fav", &icons::STAR, "Favorites"),
        (Filter::Installed, "f-installed", &icons::DRIVE, "Installed"),
    ] {
        bar = bar.child(
            tab_chip(key, glyph, label, s.filter == filter)
                .on_press(move |s: &mut State| s.filter = filter),
        );
    }
    let search = text_input(&s.query, BODY.lh(20.0))
        .key("search")
        .label("Search library")
        .single_line()
        .w(250.0)
        .color(ink())
        .placeholder("Search title or genre", muted())
        .on_edit(|s: &mut State| &mut s.query);
    bar.child(spacer()).child(
        row()
            .h(36.0)
            .px(12.0)
            .radius(9.0)
            .center_y()
            .fill(surface())
            .border(1.0, edge())
            .child(search),
    )
}
