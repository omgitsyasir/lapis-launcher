//! One wide row for each game: its picture, what it is, and two weeks of play.

use rune::{Color, El, GrowthSpec, SurfaceFit, col, el, row, spacer, text};

use super::{PAD, title};
use crate::areas::library::days::SPARK;
use crate::areas::library::memo;
use crate::data::Game;
use crate::state::State;
use crate::theme::*;
use crate::views::card::{alive, chosen, marks, state_line, tick, under_cursor};
use crate::views::widgets::{fill, size_text};

/// The picture's size before the size slider.
fn base(density: &str) -> (f32, f32) {
    match density {
        "compact" => (184.0, 86.0),
        "tall" => (392.0, 184.0),
        _ => (280.0, 131.0),
    }
}

pub fn view(s: &State, count: usize, width: f32) -> El {
    s.areas.library.columns.set(1);
    let (wide, high) = base(&s.ui.library_banner_density);
    // The words beside the picture need their room.
    let scale = s.ui.poster_scale.min((width * 0.5) / wide);
    let size = (wide * scale, (high * scale).max(74.0));
    col()
        .key("rows-banners")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            size.1 + 10.0,
            |_: &State, i| format!("row-{i}").into(),
            move |s: &State, i| {
                let shown = memo::shown(s);
                let line = row().w_full().px(PAD).py(5.0);
                match shown.get(i) {
                    Some(&game) => line.child(banner(s, game, size)),
                    None => line,
                }
            },
        )
}

fn art(s: &State, game: &Game, index: usize, size: (f32, f32)) -> El {
    let (pixels, fit) = match s.ui.library_banner_art.as_str() {
        "hero" => (&game.art.hero, SurfaceFit::Fill),
        "poster" => (&game.art.poster, SurfaceFit::Fill),
        _ => (&game.art.card, SurfaceFit::Fill),
    };
    let image = fill(el().pixels_fit(pixels, fit));
    let image = if s.ui.library_banner_hover == "expand" {
        image.group_scale(1.08)
    } else {
        image
    };
    el().size(size.0, size.1)
        .clip_rounded(11.0)
        .child(image)
        .child(
            el().pin(Some(8.0), Some(8.0), None, None)
                .child(tick(s, index)),
        )
}

fn banner(s: &State, index: usize, size: (f32, f32)) -> El {
    let game = &s.games[index];
    let p = game.art.palette;
    let (state, tint) = state_line(s, game);
    let roomy = size.1 > 100.0;
    let made = [game.genres.as_str(), game.year.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("  ·  ");
    let mut words = col()
        .grow(1.0)
        .shrink()
        .gap(7.0)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(title(s, index))
                .child(marks(s, index)),
        )
        .child(text(made).font(LABEL).color(muted()).truncate())
        .child(
            text(match game.seconds {
                0 => state,
                _ => format!("{state}  ·  {}", game.last_played()),
            })
            .font(LABEL)
            .color(tint)
            .truncate(),
        );
    if roomy && s.ui.library_banner_badges {
        words = words.child(tags(game));
    }
    let edge_tint = if chosen(s, game) {
        blue()
    } else if under_cursor(s, game) {
        ink()
    } else if s.run(game).is_some() {
        green()
    } else {
        edge()
    };
    let mut line = row()
        .key(game.id.clone())
        .role("button")
        .label(game.title.clone())
        .focusable(true)
        .w_full()
        .h(size.1)
        .gap(18.0)
        .radius(12.0)
        .center_y()
        .fill(veil(0.02))
        .border(1.0, edge_tint)
        .hover_group()
        .child(art(s, game, index, size))
        .child(words)
        .child(spark(s, game))
        .child(col().w(92.0).gap(7.0).child(size_line(game)))
        .child(el().w(6.0));
    if s.ui.library_banner_hover != "none" {
        line = line.hover(p.accent().alpha(0.08));
    }
    alive(line, index)
}

fn size_line(game: &Game) -> El {
    let size = game
        .size_gb
        .map_or_else(String::new, |gb| size_text(gb * 1e9));
    text(size).font(LABEL).color(muted())
}

fn tags(game: &Game) -> El {
    let mut line = row().gap(6.0);
    for tag in game.meta.tags.iter().take(4) {
        line = line.child(
            row()
                .h(22.0)
                .px(8.0)
                .radius(6.0)
                .center()
                .fill(veil(0.05))
                .child(text(tag.clone()).font(LABEL).color(muted())),
        );
    }
    line.child(spacer())
        .child(crate::views::badges::marks(&game.meta))
}

/// The last fourteen days as small bars, today at the end.
fn spark(s: &State, game: &Game) -> El {
    let days = s.areas.library.days.sparks.get(game.record());
    let days = days.copied().unwrap_or([0; SPARK]);
    let peak = days.iter().copied().max().unwrap_or(0).max(1);
    let total: u64 = days.iter().sum();
    let mut bars = row().h(24.0).gap(3.0).items_end().label(if total == 0 {
        "Not played in the last two weeks".to_string()
    } else {
        format!("{} min in the last two weeks", total / 60)
    });
    for seconds in days {
        let share = seconds as f32 / peak as f32;
        bars = bars.child(el().w(5.0).h((share * 24.0).max(3.0)).radius(1.5).fill(
            if seconds > 0 {
                game.art.palette.accent()
            } else {
                Color::WHITE.alpha(0.08)
            },
        ));
    }
    bars
}
