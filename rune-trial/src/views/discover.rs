//! Discover: the library by theme, mood and genre.

use rune::{El, ScrollSpec, col, el, row, text};

use super::chips::{chip, is_genre};
use super::widgets::*;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;
const GAP: f32 = 18.0;

fn group(s: &State, title: &'static str, tags: &[(String, usize)]) -> El {
    let mut line = row().w_full().flex_wrap().gap(10.0);
    for (name, count) in tags {
        let on = s.tag.as_deref() == Some(name.as_str());
        let tag = name.clone();
        line = line.child(
            chip(name, Some(*count), on)
                .key(format!("tag-{name}"))
                .role("button")
                .label(name.clone())
                .focusable(true)
                .press_scale(0.96)
                .hover(rune::Color::WHITE.alpha(0.05))
                .on_press(move |s: &mut State| {
                    // Pressing the chosen tag again clears it.
                    let same = s.tag.as_deref() == Some(tag.as_str());
                    s.tag = (!same).then(|| tag.clone());
                }),
        );
    }
    col()
        .w_full()
        .gap(10.0)
        .child(text(title).font(STRONG).color(muted()))
        .child(line)
}

pub fn view(s: &State, width: f32) -> El {
    let room = width - PAD * 2.0;
    let (genres, moods): (Vec<_>, Vec<_>) = s
        .tag_counts()
        .into_iter()
        .partition(|(name, _)| is_genre(name));
    let shown: Vec<usize> = (0..s.games.len())
        .filter(|&i| {
            let tags = &s.games[i].meta.tags;
            s.tag.as_ref().is_none_or(|t| tags.contains(t))
        })
        .collect();
    let columns = (((room + GAP) / 308.0) as usize).max(2);
    let card = (room - GAP * (columns - 1) as f32) / columns as f32;
    let mut grid = row().w_full().flex_wrap().gap(GAP);
    for (place, &index) in shown.iter().enumerate() {
        let tile = game_card(s, index, "discover", card, false);
        grid = grid.child(arrive(tile, place));
    }
    let heading = match &s.tag {
        Some(tag) => format!("{tag}  ·  {}", shown.len()),
        None => format!("All games  ·  {}", shown.len()),
    };
    let mut page = col()
        .w_full()
        .px(PAD)
        .py(24.0)
        .gap(18.0)
        .child(text("Discover").font(TITLE).color(ink()));
    if genres.is_empty() && moods.is_empty() {
        page = page.child(
            text("No store tags are cached for this library yet.")
                .font(BODY)
                .color(muted()),
        );
    } else {
        page = page
            .child(group(s, "Themes & Moods", &moods))
            .child(group(s, "Genres", &genres));
    }
    el().key("discover")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            page.child(text(heading).font(HEADING).color(ink()))
                .child(grid),
        )
}
