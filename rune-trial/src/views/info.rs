//! The Overview tab: what the game is, its news, what it needs and where it lives.

use rune::{Color, El, Icon, col, icon, row, text};

use super::chips::chip;
use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;

/// Two columns once the side one can be this wide.
const WIDE: f32 = 1100.0;
/// Folds of this page, in `s.form`.
const ABOUT: &str = "about-full";
const NEWS: &str = "news-all";
/// Articles shown before the rest are asked for.
const FIRST: usize = 3;

fn titled(glyph: &'static Icon, title: &str, tint: Color) -> El {
    panel().padding(20.0).gap(14.0).child(
        row()
            .gap(10.0)
            .center_y()
            .child(icon(glyph, 16.0).color(tint))
            .child(text(title.to_string()).font(HEADING).color(ink())),
    )
}

fn paragraph(line: &str) -> El {
    text(line.to_string())
        .font(BODY.lh(22.0))
        .color(ink())
        .wrap()
}

fn about(s: &State, index: usize, game: &Game) -> El {
    let mut card = panel().padding(22.0).gap(12.0);
    let mut tags = row().w_full().flex_wrap().gap(8.0);
    for name in &game.meta.tags {
        let tag = name.clone();
        tags = tags.child(
            chip(name, None, false)
                .key(format!("about-{name}"))
                .role("button")
                .label(name.clone())
                .press_scale(0.96)
                .on_press(move |s: &mut State| s.browse(&tag)),
        );
    }
    if game.meta.tags.is_empty() {
        let tint = game.art.palette.accent();
        tags = tags.child(text(game.genres.clone()).font(LABEL).color(tint));
    }
    card = card.child(tags).child(super::badges::all(&game.meta));
    let facts = &game.meta.facts;
    // The store's short text first; the player's own is shown whole.
    let own = s
        .entity(index)
        .is_some_and(|e| e.user.description.is_some());
    let short = facts.short_description.as_deref().map(str::trim);
    let short = short.filter(|t| !own && !t.is_empty() && *t != game.description.trim());
    let open = s.form.unfolded.contains(ABOUT);
    if let Some(short) = short {
        card = card.child(paragraph(short));
    }
    if short.is_none() || open {
        let lines = game.description.lines();
        for line in lines.filter(|l| !l.trim().is_empty()) {
            card = card.child(paragraph(line).selectable(true));
        }
    }
    if short.is_some() {
        let label = if open {
            "Show less"
        } else {
            "Read the full description"
        };
        let glyph = if open { &icons::UP } else { &icons::DOWN };
        card = card.child(
            row().child(
                outline(ABOUT, glyph, label, muted())
                    .h(32.0)
                    .on_press(|s: &mut State| s.form.fold(ABOUT)),
            ),
        );
    }
    card
}

/// What the game offers, as the store sorts it, and any notes on it.
fn features(game: &Game) -> Option<El> {
    let facts = &game.meta.facts;
    let notes = facts.notes.as_deref().filter(|n| !n.trim().is_empty());
    if facts.categories.is_empty() && notes.is_none() {
        return None;
    }
    let mut card = titled(&icons::CHECK, "Features", game.art.palette.accent());
    if !facts.categories.is_empty() {
        let mut line = row().w_full().flex_wrap().gap(8.0);
        let mut shown: Vec<&String> = Vec::new();
        for name in &facts.categories {
            // The store lists some twice.
            if shown.contains(&name) {
                continue;
            }
            shown.push(name);
            line = line.child(
                row()
                    .h(28.0)
                    .px(11.0)
                    .radius(8.0)
                    .center()
                    .fill(veil(0.04))
                    .child(text(name.clone()).font(LABEL).color(ink())),
            );
        }
        card = card.child(line);
    }
    match notes {
        Some(notes) => Some(card.child(paragraph(notes.trim()))),
        None => Some(card),
    }
}

fn news(s: &State, game: &Game) -> El {
    let tint = game.art.palette.accent();
    let mut card = titled(&icons::NEWS, "Latest patch notes & news", tint);
    let all = s.form.unfolded.contains(NEWS);
    let items = &game.meta.details.news;
    let shown = if all { items.len() } else { FIRST };
    for (i, item) in items.iter().take(shown).enumerate() {
        let url = item.url.clone();
        let mut entry = col()
            .key(format!("news-{i}"))
            .role("button")
            .label(item.title.clone())
            .focusable(true)
            .w_full()
            .padding(14.0)
            .gap(8.0)
            .radius(10.0)
            .fill(Color::WHITE.alpha(0.025))
            .border(1.0, edge())
            .hover(Color::WHITE.alpha(0.03))
            .on_press(move |_: &mut State| system::open_url(&url))
            .child(text(item.title.clone()).font(STRONG).color(tint).wrap())
            .child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(
                        text(format!("{}  ·  {}", item.feed, item.date))
                            .font(LABEL)
                            .color(muted()),
                    )
                    .child(icon(&icons::EXTERNAL, 12.0).color(muted())),
            );
        if !item.summary.is_empty() {
            entry = entry.child(paragraph(&item.summary).max_lines(6));
        }
        card = card.child(entry);
    }
    if items.len() > FIRST {
        let label = if all {
            "Show fewer".to_string()
        } else {
            format!("Show all {}", items.len())
        };
        let glyph = if all { &icons::UP } else { &icons::DOWN };
        card = card.child(
            row().child(
                outline(NEWS, glyph, &label, muted())
                    .h(32.0)
                    .on_press(|s: &mut State| s.form.fold(NEWS)),
            ),
        );
    }
    card
}

fn requirements(game: &Game, room: f32) -> El {
    let details = &game.meta.details;
    let tint = game.art.palette.accent();
    let column = |title: &'static str, lines: &[String]| {
        let mut col = col()
            .gap(8.0)
            .padding(14.0)
            .radius(10.0)
            .fill(Color::WHITE.alpha(0.025))
            .child(text(title).font(STRONG).color(muted()));
        for line in lines {
            col = col.child(paragraph(line));
        }
        col
    };
    let mut pair = row().w_full().gap(14.0);
    let both = !details.minimum.is_empty() && !details.recommended.is_empty();
    let each = if both && room > 700.0 {
        (room - 40.0 - 14.0) / 2.0
    } else {
        room - 40.0
    };
    if !both || room <= 700.0 {
        pair = pair.flex_wrap();
    }
    for (title, lines) in [
        ("Minimum", &details.minimum),
        ("Recommended", &details.recommended),
    ] {
        if !lines.is_empty() {
            pair = pair.child(column(title, lines).w(each));
        }
    }
    titled(&icons::CPU, "System requirements (PC)", tint).child(pair)
}

fn main_column(s: &State, index: usize, game: &Game, room: f32) -> El {
    let details = &game.meta.details;
    let mut column = col().gap(20.0).child(about(s, index, game));
    if let Some(features) = features(game) {
        column = column.child(features);
    }
    if !details.news.is_empty() {
        column = column.child(news(s, game));
    }
    if !details.minimum.is_empty() || !details.recommended.is_empty() {
        column = column.child(requirements(game, room));
    }
    column
}

/// `week` is the playtime chart, which heads the side column.
pub fn overview(s: &State, index: usize, game: &Game, room: f32, week: El) -> El {
    if room < WIDE {
        return col()
            .w_full()
            .gap(20.0)
            .child(main_column(s, index, game, room))
            .child(week)
            .child(super::facts::view(s, index, game));
    }
    let side = (room * 0.3).clamp(340.0, 520.0);
    let main = room - side - 20.0;
    row()
        .w_full()
        .gap(20.0)
        .child(main_column(s, index, game, main).w(main))
        .child(
            col()
                .w(side)
                .gap(20.0)
                .child(week)
                .child(super::facts::view(s, index, game)),
        )
}
