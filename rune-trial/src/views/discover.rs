//! Discover: the library by theme, mood and genre.

use rune::{El, GrowthSpec, ScrollSpec, col, el, row, text};

use super::chips::{chip, is_genre};
use super::controls::button;
use super::widgets::*;
use crate::areas::library::{front::front, memo};
use crate::icons;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;
const GAP: f32 = 18.0;
/// Tags a group shows before it is opened in full.
const SHORT: usize = 24;

fn group(s: &State, title: &'static str, tags: &[&(String, usize)]) -> El {
    let whole = s.areas.library.whole.contains(title);
    let mut line = row().w_full().flex_wrap().gap(10.0);
    for (at, (name, count)) in tags.iter().enumerate() {
        let on = s.tag.as_deref() == Some(name.as_str());
        if !whole && at >= SHORT && !on {
            continue;
        }
        let tag = name.clone();
        line = line.child(
            chip(name, Some(*count), on)
                .key(format!("tag-{name}"))
                .role("button")
                .label(name.clone())
                .focusable(true)
                .press_scale(0.96)
                .hover(veil(0.05))
                .on_press(move |s: &mut State| {
                    // Pressing the chosen tag again clears it.
                    let same = s.tag.as_deref() == Some(tag.as_str());
                    s.tag = (!same).then(|| tag.clone());
                }),
        );
    }
    if tags.len() > SHORT {
        let (glyph, words) = if whole {
            (&icons::UP, "Show fewer".to_string())
        } else {
            (&icons::DOWN, format!("Show all {}", tags.len()))
        };
        line = line.child(
            button(&format!("more-{title}"), glyph, &words)
                .h(34.0)
                .on_press(move |s: &mut State| {
                    let open = &mut s.areas.library.whole;
                    if !open.remove(title) {
                        open.insert(title);
                    }
                }),
        );
    }
    col()
        .w_full()
        .gap(10.0)
        .child(text(title).font(STRONG).color(muted()))
        .child(line)
}

/// The games the chosen tag leaves; hidden ones stay out.
fn shown(s: &State) -> Vec<usize> {
    let index = memo::index(s);
    let has = |i: &usize| {
        let Some(tag) = &s.tag else {
            return true;
        };
        let tags = index.facts.get(*i).map(|f| &f.tags);
        tags.is_some_and(|tags| tags.iter().any(|t| t.eq_ignore_ascii_case(tag)))
    };
    front(s).all.iter().copied().filter(has).collect()
}

pub fn view(s: &State, width: f32) -> El {
    let room = width - PAD * 2.0;
    let index = memo::index(s);
    let (genres, moods): (Vec<_>, Vec<_>) =
        index.tags().iter().partition(|(name, _)| is_genre(name));
    let games: std::rc::Rc<[usize]> = shown(s).into();
    let columns = (((room + GAP) / 308.0) as usize).max(2);
    let card = (room - GAP * (columns - 1) as f32) / columns as f32;
    let heading = match &s.tag {
        Some(tag) => format!("{tag}  ·  {}", games.len()),
        None => format!("All games  ·  {}", games.len()),
    };
    let mut top = col().w_full().px(PAD).py(24.0).gap(18.0).child(
        row()
            .w_full()
            .center_y()
            .child(text("Discover").font(TITLE).color(ink()))
            .child(rune::spacer())
            .child(
                button("to-catalogue", &icons::SEARCH, "Find new games")
                    .help("Search the store catalogues of your extensions")
                    .on_press(|s: &mut State| s.visit(crate::state::Page::Add)),
            ),
    );
    if genres.is_empty() && moods.is_empty() {
        top = top.child(
            text("No game carries a tag yet. Refresh a game's details from its right-click menu.")
                .font(BODY)
                .color(muted()),
        );
    } else {
        top = top
            .child(group(s, "Themes & Moods", &moods))
            .child(group(s, "Genres", &genres));
    }
    if games.is_empty() {
        top = top.child(
            text("No game fits. Press the chosen tag again to see every game.")
                .font(BODY)
                .color(muted()),
        );
    }
    let rows = col()
        .key("discover-rows")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            games.len().div_ceil(columns),
            card * crate::art::CARD.1 as f32 / crate::art::CARD.0 as f32 + 66.0,
            |_: &State, i| format!("row-{i}").into(),
            move |s: &State, i| {
                let mut line = row().w_full().px(PAD).py(9.0).gap(GAP);
                for &game in games.iter().skip(i * columns).take(columns) {
                    if game < s.games.len() {
                        line = line.child(game_card(s, game, "discover", card, false));
                    }
                }
                line
            },
        );
    el().key("discover")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .child(top.child(text(heading).font(HEADING).color(ink())))
                .child(rows),
        )
}
