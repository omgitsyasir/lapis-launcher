//! Icons, buttons, cards and the other shared pieces.

use rune::{Color, El, Icon, Spring, col, el, icon, row, text};

use crate::art::{CARD, POSTER, Palette};
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::theme::*;

pub fn fill(el: El) -> El {
    el.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
}

pub fn picture(pixels: &rune::Pixels) -> El {
    el().pixels_fit(pixels, rune::SurfaceFit::Fill)
}

/// The main call to action, in the game's colour.
pub fn action(key: impl Into<String>, glyph: &'static Icon, label: &str, p: Palette) -> El {
    let key: String = key.into();
    row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(42.0)
        .px(22.0)
        .gap(9.0)
        .radius(10.0)
        .center()
        .fill(p.accent())
        .shadow(6.0, 24.0, p.accent().alpha(0.35))
        .hover_scale(1.04)
        .press_scale(0.96)
        .hover(Color::WHITE.alpha(0.12))
        .child(icon(glyph, 15.0).color(p.on_accent()))
        .child(text(label.to_string()).font(STRONG).color(p.on_accent()))
}

/// A quiet bordered button, faintly tinted. Without a label it is icon-only.
pub fn outline(key: &str, glyph: &'static Icon, label: &str, tint: Color) -> El {
    let button = row()
        .key(key.to_string())
        .role("button")
        .label(if label.is_empty() { key } else { label }.to_string())
        .focusable(true)
        .h(36.0)
        .px(12.0)
        .gap(8.0)
        .radius(9.0)
        .center()
        .fill(tint.alpha(0.07))
        .border(1.0, tint.alpha(0.22))
        .hover(Color::WHITE.alpha(0.07))
        .press_scale(0.95)
        .child(icon(glyph, 15.0).color(tint));
    if label.is_empty() {
        button
    } else {
        button.child(text(label.to_string()).font(STRONG).color(TEXT))
    }
}

/// A segmented chip, lit when selected.
pub fn tab_chip(key: &'static str, glyph: &'static Icon, label: &'static str, on: bool) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(32.0)
        .px(13.0)
        .radius(9.0)
        .center()
        .fill(if on { BLUE.alpha(0.12) } else { SURFACE })
        .border(
            1.0,
            if on {
                BLUE.alpha(0.55)
            } else {
                Color::TRANSPARENT
            },
        )
        .gap(8.0)
        .hover(Color::WHITE.alpha(0.05))
        .child(icon(glyph, 14.0).color(if on { BLUE } else { MUTED }))
        .child(text(label).font(STRONG).color(if on { BLUE } else { TEXT }))
}

/// A library tile: the wide capsule, or the tall poster.
pub fn game_card(s: &State, index: usize, slot: &str, width: f32, tall: bool) -> El {
    let game: &Game = &s.games[index];
    let p = game.art.palette;
    let (pixels, size) = if tall {
        (&game.art.poster, POSTER)
    } else {
        (&game.art.card, CARD)
    };
    let height = width * size.1 as f32 / size.0 as f32;
    let slot_name = slot.to_string();
    let glyph = if game.installed {
        &icons::PLAY
    } else {
        &icons::DOWNLOAD
    };
    // Hovering the tile brings up its play button and an accent rim.
    let frame = el()
        .key("frame")
        .size(width, height)
        .radius(12.0)
        .shadow(10.0, 28.0, p.accent().alpha(0.18))
        .child(
            fill(picture(pixels))
                .radius(12.0)
                .matched(format!("{slot}-{}", game.id)),
        )
        .child(
            fill(el())
                .radius(12.0)
                .border(1.5, p.accent())
                .group_opacity(0.0, 1.0),
        )
        .child(
            el().pin(None, None, Some(9.0), Some(9.0))
                .size(34.0, 34.0)
                .radius(9.0)
                .center()
                .fill(p.accent())
                .group_opacity(0.0, 1.0)
                .group_scale(1.08)
                .child(icon(glyph, 14.0).color(p.on_accent())),
        );
    col()
        .key(game.id.clone())
        .role("button")
        .label(game.title.clone())
        .focusable(true)
        .w(width)
        .gap(8.0)
        .hover_group()
        .hover_scale(1.035)
        .press_scale(0.97)
        .on_press(move |s: &mut State| s.open(index, &slot_name))
        .child(frame)
        .child(text(game.title.clone()).font(STRONG).color(TEXT).truncate())
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    text(if game.installed {
                        game.played()
                    } else {
                        "Not installed".into()
                    })
                    .font(LABEL)
                    .color(MUTED),
                )
                .child(el().grow(1.0))
                .child(super::badges::marks(&game.meta)),
        )
}

/// A week of play as bars that grow to their height.
pub fn week_chart(week: &[f32; 7], p: Palette, height: f32) -> El {
    let top = week.iter().fold(0.05_f32, |m, &v| m.max(v));
    let mut chart = row().w_full().gap(10.0).h(height + 24.0);
    for (day, (&hours, name)) in week
        .iter()
        .zip(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"])
        .enumerate()
    {
        chart = chart.child(
            col()
                .key(format!("day-{day}"))
                .grow(1.0)
                .h_full()
                .center_y()
                .gap(6.0)
                .child(el().grow(1.0))
                .child(
                    el().w_full()
                        .animated_height((hours / top * height).max(3.0), Spring::new(0.6, 0.25))
                        .radius(5.0)
                        .gradient(p.accent(), p.accent().alpha(0.35)),
                )
                .child(text(name).font(LABEL).color(MUTED)),
        );
    }
    chart
}

/// The game's own title art when it has one, set in type otherwise.
pub fn title_art(game: &Game, width: f32, height: f32) -> El {
    match &game.art.logo {
        Some((pixels, ratio)) => {
            let fitted = width.min(height * ratio);
            el().label(game.title.clone())
                .size(fitted, fitted / ratio)
                .pixels_fit(pixels, rune::SurfaceFit::Fit)
        }
        None => text(game.title.clone()).font(HUGE).color(TEXT),
    }
}

pub fn panel() -> El {
    col().radius(14.0).fill(PANEL).border(1.0, LINE)
}

pub fn status_dot(color: Color, label: String) -> El {
    row()
        .h(26.0)
        .px(10.0)
        .gap(7.0)
        .radius(8.0)
        .center()
        .fill(color.alpha(0.08))
        .border(1.0, color.alpha(0.2))
        .child(el().size(6.0, 6.0).radius(3.0).fill(color))
        .child(text(label).font(LABEL).color(color))
}

pub fn stat(label: &'static str, value: String) -> El {
    col()
        .gap(4.0)
        .child(text(label).font(LABEL).color(MUTED))
        .child(text(value).font(HEADING).color(TEXT))
}
