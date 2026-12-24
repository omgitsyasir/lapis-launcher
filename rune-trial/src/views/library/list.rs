//! The library as a table.

use rune::{El, GrowthSpec, col, row, text};

use super::{PAD, title};
use crate::areas::library::{choose, memo};
use crate::logic::filter::LibrarySort;
use crate::state::State;
use crate::theme::*;
use crate::views::card::{alive, chosen, marks, state_line, tick, under_cursor};
use crate::views::widgets::{picture, size_text};

const ROW: f32 = 50.0;
/// The columns after the title, which takes the rest: name, width and what it sorts by.
const COLUMNS: [(&str, f32, Option<LibrarySort>); 5] = [
    ("Status", 150.0, None),
    ("Played", 96.0, Some(LibrarySort::Playtime)),
    ("Last played", 118.0, Some(LibrarySort::LastPlayed)),
    ("Marks", 78.0, None),
    ("On disk", 80.0, Some(LibrarySort::OnDisk)),
];

pub fn view(s: &State, count: usize, _: f32) -> El {
    s.areas.library.columns.set(1);
    col().w_full().child(heads(s)).child(
        col()
            .key("rows-list")
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows(
                count,
                ROW,
                |_: &State, i| format!("row-{i}").into(),
                |s: &State, i| {
                    let shown = memo::shown(s);
                    let line = row().w_full().h(ROW).px(PAD);
                    match shown.get(i) {
                        Some(&game) => line.child(entry(s, game, i % 2 == 1)),
                        None => line,
                    }
                },
            ),
    )
}

/// Pressing the name of a column sorts by it, and once more turns the order round.
fn head(s: &State, name: &'static str, sort: Option<LibrarySort>) -> El {
    let on = sort.is_some_and(|sort| sort.as_str() == s.ui.library_sort);
    let mark = match (on, s.ui.library_sort_asc) {
        (false, _) => "",
        (true, true) => " ↓",
        (true, false) => " ↑",
    };
    let words = text(format!("{name}{mark}"))
        .font(LABEL)
        .color(if on { blue() } else { muted() });
    match sort {
        None => row().child(words),
        Some(sort) => row()
            .key(format!("head-{name}"))
            .role("button")
            .label(format!("Sort by {}", sort.label()))
            .focusable(true)
            .on_press(move |s: &mut State| {
                if s.ui.library_sort == sort.as_str() {
                    choose::natural(s, !s.ui.library_sort_asc);
                } else {
                    choose::sort(s, sort);
                }
            })
            .child(words),
    }
}

fn heads(s: &State) -> El {
    let mut line = row()
        .w_full()
        .h(32.0)
        .px(PAD + 10.0)
        .gap(14.0)
        .center_y()
        .child(row().w(38.0))
        .child(head(s, "Title", Some(LibrarySort::Title)).grow(1.0));
    for (name, wide, sort) in COLUMNS {
        line = line.child(head(s, name, sort).w(wide));
    }
    line
}

fn entry(s: &State, index: usize, odd: bool) -> El {
    let game = &s.games[index];
    let (state, tint) = state_line(s, game);
    let state = match (s.run(game).is_some(), game.installed) {
        (false, true) if state == game.played() => "Installed".to_string(),
        _ => state,
    };
    let played = match game.seconds {
        0 => "—".to_string(),
        t if t < 3600 => format!("{} min", (t / 60).max(1)),
        t => format!("{:.1} h", t as f64 / 3600.0),
    };
    let last = game.days_ago.map_or("Never".into(), |_| game.last_date());
    let size = game
        .size_gb
        .map_or("—".to_string(), |gb| size_text(gb * 1e9));
    let cell =
        |words: String, wide: f32, tint| text(words).font(LABEL).color(tint).w(wide).truncate();
    let back = if chosen(s, game) {
        blue().alpha(0.16)
    } else if odd {
        veil(0.02)
    } else {
        veil(0.0)
    };
    let line = row()
        .key(game.id.clone())
        .role("button")
        .label(game.title.clone())
        .focusable(true)
        .w_full()
        .h(ROW - 4.0)
        .px(10.0)
        .gap(14.0)
        .radius(9.0)
        .center_y()
        .fill(back)
        .border(
            1.5,
            if under_cursor(s, game) {
                ink()
            } else {
                veil(0.0)
            },
        )
        .hover(veil(0.05))
        .hover_group()
        .child(
            row()
                .w(38.0)
                .center()
                .child(picture(&game.art.thumb).size(38.0, 22.0).radius(4.0))
                .child(
                    row()
                        .pin(Some(7.0), Some(-1.0), None, None)
                        .child(tick(s, index)),
                ),
        )
        .child(row().grow(1.0).shrink().child(title(s, index)))
        .child(cell(state, COLUMNS[0].1, tint))
        .child(cell(played, COLUMNS[1].1, muted()))
        .child(cell(last, COLUMNS[2].1, muted()))
        .child(row().w(COLUMNS[3].1).child(marks(s, index)))
        .child(cell(size, COLUMNS[4].1, muted()));
    alive(line, index)
}
