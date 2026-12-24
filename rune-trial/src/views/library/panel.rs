//! The filter panel: what a game is, how much it was played, its year and its size.

use rune::{El, ScrollSpec, col, row, text};

use super::PAD;
use crate::areas::library::{choose, memo};
use crate::icons;
use crate::logic::query::{LibraryQuery, STATE_FACETS, toggle_facet};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, chip};
use crate::views::widgets::panel;

const HOUR: u64 = 3600;
const GB: u64 = 1_000_000_000;
/// How many names a list shows before it is opened in full.
const SHORT: usize = 14;

const PLAYED: [(&str, Option<u64>, Option<u64>); 5] = [
    ("Unplayed", None, Some(0)),
    ("Under 1 h", None, Some(HOUR - 1)),
    ("1–10 h", Some(HOUR), Some(10 * HOUR)),
    ("10–100 h", Some(10 * HOUR), Some(100 * HOUR)),
    ("Over 100 h", Some(100 * HOUR), None),
];
const YEARS: [(&str, Option<i32>, Option<i32>); 5] = [
    ("Since 2024", Some(2024), None),
    ("Since 2020", Some(2020), None),
    ("2015–2019", Some(2015), Some(2019)),
    ("2010–2014", Some(2010), Some(2014)),
    ("Before 2010", None, Some(2009)),
];
const SIZES: [(&str, Option<u64>, Option<u64>); 4] = [
    ("Under 1 GB", None, Some(GB)),
    ("1–10 GB", Some(GB), Some(10 * GB)),
    ("10–50 GB", Some(10 * GB), Some(50 * GB)),
    ("Over 50 GB", Some(50 * GB), None),
];

fn line(name: &'static str, chips: El) -> El {
    row()
        .w_full()
        .gap(14.0)
        .child(text(name).font(LABEL.lh(32.0)).color(muted()).w(84.0))
        .child(chips.grow(1.0).shrink())
}

fn chips() -> El {
    row().flex_wrap().gap(6.0)
}

/// Ranges of which one at most is chosen; pressing it again lets it go.
fn ranges<T: Copy + PartialEq + 'static>(
    key: &'static str,
    options: &[(&'static str, Option<T>, Option<T>)],
    now: (Option<T>, Option<T>),
    set: fn(&mut LibraryQuery, Option<T>, Option<T>),
) -> El {
    let mut found = chips();
    for (at, &(name, from, to)) in options.iter().enumerate() {
        let on = now == (from, to);
        found = found.child(chip(&format!("{key}-{at}"), name, on).on_press(
            move |s: &mut State| {
                choose::query(s, |q| {
                    if on {
                        set(q, None, None)
                    } else {
                        set(q, from, to)
                    }
                });
            },
        ));
    }
    found
}

fn names(
    s: &State,
    key: &'static str,
    all: &[String],
    chosen: &[String],
    pick: fn(&mut LibraryQuery) -> &mut Vec<String>,
) -> El {
    let whole = s.areas.library.whole.contains(key);
    let is_on = |name: &String| chosen.iter().any(|c| c.eq_ignore_ascii_case(name));
    let mut found = chips();
    if all.is_empty() {
        return found.child(
            text("No game in the library says")
                .font(LABEL.lh(32.0))
                .color(muted()),
        );
    }
    for (at, name) in all.iter().enumerate() {
        // A chosen name stays in sight however far down the list it is.
        if !whole && at >= SHORT && !is_on(name) {
            continue;
        }
        let value = name.clone();
        found = found
            .child(chip(&format!("{key}-{name}"), name, is_on(name)).on_press(
                move |s: &mut State| choose::query(s, |q| toggle_facet(pick(q), &value)),
            ));
    }
    if all.len() > SHORT {
        let more = if whole {
            "Show fewer".to_string()
        } else {
            format!("Show all {}", all.len())
        };
        found = found.child(
            button(
                &format!("{key}-more"),
                if whole { &icons::UP } else { &icons::DOWN },
                &more,
            )
            .h(32.0)
            .on_press(move |s: &mut State| {
                let open = &mut s.areas.library.whole;
                if !open.remove(key) {
                    open.insert(key);
                }
            }),
        );
    }
    found
}

pub fn view(s: &State) -> El {
    let q = &s.ui.library_query;
    let index = memo::index(s);
    let facets = index.facets();
    let mut quick = chips()
        .child(
            chip("only-favourites", "Favourites only", q.favorites_only).on_press(
                |s: &mut State| choose::query(s, |q| q.favorites_only = !q.favorites_only),
            ),
        )
        .child(
            chip("only-unplayed", "Unplayed only", q.unplayed_only).on_press(|s: &mut State| {
                choose::query(s, |q| q.unplayed_only = !q.unplayed_only);
            }),
        );
    if !q.is_empty() {
        quick = quick.child(
            button("query-clear", &icons::CLOSE, "Clear these filters")
                .h(32.0)
                .on_press(|s: &mut State| choose::query(s, LibraryQuery::clear)),
        );
    }
    let mut states = chips();
    for (value, name) in STATE_FACETS {
        let on = q.states.iter().any(|v| v == value);
        states = states.child(chip(&format!("state-{value}"), name, on).on_press(
            move |s: &mut State| choose::query(s, |q| toggle_facet(&mut q.states, value)),
        ));
    }
    let played = ranges(
        "played",
        &PLAYED,
        (q.min_playtime_secs, q.max_playtime_secs),
        |q, from, to| (q.min_playtime_secs, q.max_playtime_secs) = (from, to),
    );
    let years = ranges("year", &YEARS, (q.year_from, q.year_to), |q, from, to| {
        (q.year_from, q.year_to) = (from, to);
    });
    let sizes = ranges(
        "size",
        &SIZES,
        (q.min_size_bytes, q.max_size_bytes),
        |q, from, to| (q.min_size_bytes, q.max_size_bytes) = (from, to),
    );
    let genres = names(s, "genre", &facets.genres, &q.genres, |q| &mut q.genres);
    let tags = names(s, "tag", &facets.tags, &q.tags, |q| &mut q.tags);
    let makers = names(s, "developer", &facets.developers, &q.developers, |q| {
        &mut q.developers
    });
    let publishers = names(s, "publisher", &facets.publishers, &q.publishers, |q| {
        &mut q.publishers
    });
    let platforms = names(s, "platform", &facets.platforms, &q.platforms, |q| {
        &mut q.platforms
    });
    let body = col()
        .w_full()
        .padding(16.0)
        .gap(9.0)
        .child(line("Quick", quick))
        .child(line("State", states))
        .child(line("Played", played))
        .child(line("Released", years))
        .child(line("Size", sizes))
        .child(line("Genre", genres))
        .child(line("Tag", tags))
        .child(line("Developer", makers))
        .child(line("Publisher", publishers))
        .child(line("Platform", platforms));
    // Never so tall that the games under it are out of sight.
    col().w_full().px(PAD).py(6.0).child(
        panel()
            .key("filter-panel")
            .w_full()
            .h(250.0)
            .scroll(ScrollSpec::default())
            .child(body),
    )
}
