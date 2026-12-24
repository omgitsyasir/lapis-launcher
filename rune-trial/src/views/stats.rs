//! Stats & Playtime: totals, the most played games and ninety days of play.

use rune::{Color, El, Icon, ScrollSpec, Spring, col, el, icon, row, spacer, text};

use super::widgets::*;
use crate::activity::DAYS;
use crate::icons;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;
const TOP: usize = 5;
const CHART_H: f32 = 160.0;

fn span(seconds: u64) -> String {
    match seconds {
        0 => "0m".into(),
        s if s < 60 => "< 1m".into(),
        s if s < 3600 => format!("{}m", s / 60),
        s => format!("{}h {:02}m", s / 3600, s % 3600 / 60),
    }
}

fn tile(glyph: &'static Icon, name: &'static str, value: String, note: String, tint: Color) -> El {
    panel().grow(1.0).shrink().padding(18.0).child(
        row()
            .w_full()
            .center_y()
            .child(
                col()
                    .gap(12.0)
                    .child(text(name).font(STRONG).color(muted()))
                    .child(text(value).font(TITLE).color(ink()))
                    .child(text(note).font(LABEL).color(muted())),
            )
            .child(spacer())
            .child(
                el().size(48.0, 48.0)
                    .radius(11.0)
                    .center()
                    .fill(tint.alpha(0.14))
                    .child(icon(glyph, 22.0).color(tint)),
            ),
    )
}

fn totals(s: &State, room: f32) -> El {
    let seconds = s.games.iter().map(|g| g.seconds).sum();
    let installed = s.games.iter().filter(|g| g.installed).count();
    let disk: f64 = s.games.iter().filter_map(|g| g.size_gb).sum();
    let tiles = [
        tile(
            &icons::CLOCK,
            "Total playtime",
            span(seconds),
            format!("Across {} games", s.games.len()),
            blue(),
        ),
        tile(
            &icons::CONTROLLER,
            "Installed games",
            installed.to_string(),
            format!("{} in the library", s.games.len()),
            green(),
        ),
        tile(
            &icons::DRIVE,
            "Size on disk",
            format!("{disk:.0} GB"),
            "Installed here".into(),
            blue(),
        ),
        tile(
            &icons::CLOUD,
            "Sync remotes",
            s.activity.remotes.to_string(),
            "Set up in Lapis".into(),
            green(),
        ),
    ];
    let mut line = row().w_full().gap(14.0);
    if room < 900.0 {
        line = line.flex_wrap();
    }
    for (place, tile) in tiles.into_iter().enumerate() {
        line = line.child(arrive(tile.key(format!("tile-{place}")), place));
    }
    line
}

fn ranking(s: &State, room: f32) -> El {
    let mut ranked: Vec<usize> = (0..s.games.len())
        .filter(|&i| s.games[i].seconds > 0)
        .collect();
    ranked.sort_by_key(|&i| std::cmp::Reverse(s.games[i].seconds));
    ranked.truncate(TOP);
    let most = ranked.first().map_or(1, |&i| s.games[i].seconds);
    // The panel's padding, the rank, the name and the time take the rest.
    let track = (room - 36.0 - 28.0 - 230.0 - 70.0 - 48.0).max(80.0);
    let mut card = panel()
        .padding(18.0)
        .gap(6.0)
        .child(text("Top games").font(HEADING).color(ink()));
    if ranked.is_empty() {
        card = card.child(text("Nothing played yet.").font(BODY).color(muted()));
    }
    for (place, &index) in ranked.iter().enumerate() {
        let game = &s.games[index];
        let share = game.seconds as f32 / most as f32;
        card = card.child(
            row()
                .key(format!("top-{}", game.id))
                .role("button")
                .label(game.title.clone())
                .focusable(true)
                .w_full()
                .h(36.0)
                .px(6.0)
                .gap(12.0)
                .radius(8.0)
                .center_y()
                .hover(Color::WHITE.alpha(0.04))
                .on_press(move |s: &mut State| s.open(index, "stats"))
                .child(
                    text(format!("#{}", place + 1))
                        .font(LABEL)
                        .color(muted())
                        .w(24.0),
                )
                .child(picture(&game.art.thumb).size(46.0, 26.0).radius(5.0))
                .child(
                    text(game.title.clone())
                        .font(STRONG)
                        .color(ink())
                        .w(172.0)
                        .truncate(),
                )
                .child(
                    el().w(track)
                        .h(8.0)
                        .radius(4.0)
                        .fill(Color::WHITE.alpha(0.04))
                        .child(
                            el().h(8.0)
                                .animated_width((track * share).max(8.0), Spring::new(0.8, 0.15))
                                .radius(4.0)
                                .fill(game.art.palette.accent()),
                        ),
                )
                .child(text(span(game.seconds)).font(STRONG).color(ink())),
        );
    }
    card
}

/// One stacked column per day, in each game's colour.
fn cadence(s: &State, room: f32) -> El {
    let totals: Vec<f32> = s.activity.days.iter().map(|d| d.values().sum()).collect();
    let peak = totals.iter().copied().fold(1.0_f32, f32::max);
    let active = totals.iter().filter(|&&t| t > 0.0).count();
    let gap = 3.0;
    let wide = ((room - 36.0 - gap * (DAYS - 1) as f32) / DAYS as f32).max(2.0);
    let mut chart = row().h(CHART_H).gap(gap).items_end();
    for (day, played) in s.activity.days.iter().enumerate() {
        let mut bar = col().w(wide).justify_end().gap(1.0);
        for (index, game) in s.games.iter().enumerate() {
            let id = game.id.rsplit_once('-').map_or("", |(id, _)| id);
            // `LAPIS_TRIAL_COPIES` repeats ids; only the first copy is drawn.
            if let Some(&seconds) = played.get(id)
                && game.id.ends_with("-0")
            {
                bar = bar.child(
                    el().key(format!("bar-{day}-{index}"))
                        .w(wide)
                        .h((seconds / peak * (CHART_H - 16.0)).max(3.0))
                        .radius(2.0)
                        .fill(game.art.palette.accent()),
                );
            }
        }
        if played.is_empty() {
            bar = bar.child(el().w(wide).h(2.0).fill(edge()));
        }
        chart = chart.child(bar);
    }
    let mut axis = row().w_full().justify_between();
    for label in &s.activity.labels {
        axis = axis.child(text(label.clone()).font(LABEL).color(muted()));
    }
    panel()
        .padding(18.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text("Last 90 days").font(HEADING).color(ink()))
                .child(spacer())
                .child(
                    text(format!(
                        "{} total  ·  {active} / {DAYS} active days  ·  peak {}",
                        span(totals.iter().sum::<f32>() as u64),
                        span(if active > 0 { peak as u64 } else { 0 }),
                    ))
                    .font(LABEL)
                    .color(muted()),
                ),
        )
        .child(chart)
        .child(axis)
}

pub fn view(s: &State, width: f32) -> El {
    let room = width - PAD * 2.0;
    col()
        .key("stats")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(24.0)
                .gap(18.0)
                .child(text("Stats & Playtime").font(TITLE).color(ink()))
                .child(totals(s, room))
                .child(ranking(s, room))
                .child(cadence(s, room)),
        )
}
