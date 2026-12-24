//! A game's achievements with how rare each is, and its recent play sessions.

use rune::{Color, El, col, el, icon, row, spacer, text};

use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::records::{Achievement, Records};
use crate::theme::*;

const GAP: f32 = 12.0;
const CARD_W: f32 = 380.0;

fn tier(rarity: f32) -> (&'static str, Color) {
    match rarity {
        r if r < 5.0 => ("Very rare", rgb(251, 191, 36)),
        r if r < 20.0 => ("Rare", rgb(167, 139, 250)),
        r if r < 50.0 => ("Uncommon", blue()),
        _ => ("Common", muted()),
    }
}

fn card(item: &Achievement, width: f32) -> El {
    let secret = item.hidden && item.description.is_empty();
    let art = match &item.icon {
        Some(pixels) => el()
            .size(52.0, 52.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .child(picture(pixels).size(52.0, 52.0)),
        None => el()
            .size(52.0, 52.0)
            .radius(10.0)
            .center()
            .fill(surface())
            .child(icon(&icons::STAR, 20.0).color(muted())),
    };
    let mut words = col()
        .grow(1.0)
        .shrink()
        .gap(5.0)
        .child(text(item.name.clone()).font(STRONG).color(ink()).truncate())
        .child(
            text(if secret {
                "Hidden achievement".to_string()
            } else {
                item.description.clone()
            })
            .font(LABEL)
            .color(muted())
            .wrap(),
        );
    if let Some(rarity) = item.rarity {
        let (label, tint) = tier(rarity);
        words = words.child(
            text(format!("{label}  ·  {rarity:.1}% of players"))
                .font(LABEL)
                .color(tint),
        );
    }
    row()
        .w(width)
        .padding(12.0)
        .gap(12.0)
        .radius(12.0)
        .fill(Color::WHITE.alpha(0.015))
        .border(1.0, edge())
        .hover(Color::WHITE.alpha(0.03))
        .child(art)
        .child(words)
}

pub fn view(records: &Records, room: f32) -> El {
    let columns = (((room + GAP) / (CARD_W + GAP)) as usize).max(1);
    let each = (room - GAP * (columns - 1) as f32) / columns as f32;
    let mut grid = row().w_full().flex_wrap().gap(GAP);
    for (place, item) in records.achievements.iter().enumerate() {
        let tile = card(item, each).key(format!("achievement-{place}"));
        grid = grid.child(arrive(tile, place));
    }
    col()
        .w_full()
        .gap(14.0)
        .child(
            text(format!(
                "{} achievements, commonest first. Which ones you have is not stored by Lapis yet.",
                records.achievements.len()
            ))
            .font(BODY)
            .color(muted()),
        )
        .child(grid)
}

pub fn sessions(game: &Game, records: &Records) -> El {
    let mut card = panel()
        .padding(22.0)
        .gap(8.0)
        .child(text("Recent sessions").font(STRONG).color(ink()));
    if records.sessions.is_empty() {
        card = card.child(text("No sessions recorded.").font(BODY).color(muted()));
    }
    for (place, session) in records.sessions.iter().enumerate() {
        let length = match session.seconds {
            s if s < 60 => format!("{s}s"),
            s if s < 3600 => format!("{}m {:02}s", s / 60, s % 60),
            s => format!("{}h {:02}m", s / 3600, s % 3600 / 60),
        };
        let line = row()
            .key(format!("session-{place}"))
            .w_full()
            .py(8.0)
            .gap(10.0)
            .center_y()
            .child(icon(&icons::CLOCK, 14.0).color(game.art.palette.accent()))
            .child(text(session.started.clone()).font(BODY).color(ink()))
            .child(spacer())
            .child(text(length).font(STRONG).color(ink()));
        card = card.child(arrive(line, place));
    }
    card
}
