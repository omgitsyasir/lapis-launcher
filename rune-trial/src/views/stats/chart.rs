//! One stacked column for each day, or for each week of a year.

use chrono::NaiveDate;
use rune::{Color, El, col, el, row, spacer, text};

use super::span;
use crate::areas::library::days::{Day, Series};
use crate::areas::library::memo;
use crate::state::State;
use crate::theme::*;
use crate::views::widgets::panel;

const TALL: f32 = 160.0;
/// Games with a colour of their own; the others share one.
const NAMED: usize = 6;
/// A column is a week once there are more days than this.
const DAILY: usize = 90;

/// A column: when it is, and the seconds of each game in it.
struct Column {
    name: String,
    played: Vec<(String, u64)>,
    total: u64,
}

fn day_name(date: NaiveDate) -> String {
    date.format("%a %-d %b").to_string()
}

fn columns(series: &Series) -> Vec<Column> {
    if series.days.len() <= DAILY {
        let day = |day: &Day| Column {
            name: day_name(day.date),
            played: day.played.clone(),
            total: day.total,
        };
        return series.days.iter().map(day).collect();
    }
    // Counted back from today, so that the last week is a whole one.
    let mut weeks: Vec<Column> = series.days.rchunks(7).map(week).collect();
    weeks.reverse();
    weeks
}

fn week(days: &[Day]) -> Column {
    let mut played: Vec<(String, u64)> = Vec::new();
    for (game, seconds) in days.iter().flat_map(|day| &day.played) {
        match played.iter_mut().find(|(known, _)| known == game) {
            Some((_, sum)) => *sum += seconds,
            None => played.push((game.clone(), *seconds)),
        }
    }
    played.sort_by_key(|(_, seconds)| std::cmp::Reverse(*seconds));
    let first = days.first().map(|d| day_name(d.date)).unwrap_or_default();
    Column {
        name: format!("Week from {first}"),
        total: played.iter().map(|(_, s)| s).sum(),
        played,
    }
}

/// The games with a colour of their own: record, title and colour.
fn named(s: &State, series: &Series) -> Vec<(String, String, Color)> {
    let index = memo::index(s);
    let known = series.games.iter().filter_map(|(record, _)| {
        let game = s.games.get(index.place(record)?)?;
        Some((
            record.clone(),
            game.title.clone(),
            game.art.palette.accent(),
        ))
    });
    known.take(NAMED).collect()
}

fn other() -> Color {
    muted().alpha(0.5)
}

pub fn view(s: &State, room: f32) -> El {
    let series = &s.areas.library.days.series;
    let columns = columns(series);
    let games = named(s, series);
    let peak = columns.iter().map(|c| c.total).max().unwrap_or(0).max(1);
    let gap = if columns.len() > 60 { 3.0 } else { 6.0 };
    let count = columns.len().max(1) as f32;
    let wide = ((room - 36.0 - gap * (count - 1.0)) / count).max(2.0);
    let mut chart = row().key("stats-chart").h(TALL).gap(gap).items_end();
    for (at, column) in columns.iter().enumerate() {
        chart = chart.child(stack(s, at, column, &games, peak, wide));
    }
    let every = columns.len().div_ceil(8).max(1);
    let mut axis = row().w_full().justify_between();
    if every == 1 {
        axis = axis.gap(gap);
    }
    for column in columns.iter().step_by(every) {
        let name = column.name.trim_start_matches("Week from ");
        let name = text(name.to_string()).font(LABEL).color(muted());
        axis = axis.child(if every == 1 {
            row().w(wide).justify_center().child(name)
        } else {
            name
        });
    }
    let head = row()
        .w_full()
        .center_y()
        .child(text("Each day of play").font(HEADING).color(ink()))
        .child(spacer())
        .child(
            text(format!(
                "{} in total  ·  {} of {} days played  ·  {} on the longest day",
                span(series.total),
                series.active,
                series.days.len(),
                span(series.peak),
            ))
            .font(LABEL)
            .color(muted()),
        );
    let mut card = panel()
        .w_full()
        .padding(18.0)
        .gap(12.0)
        .child(head)
        .child(chart)
        .child(axis);
    if series.total == 0 {
        card = card.child(
            text("Nothing was played in this range.")
                .font(BODY)
                .color(muted()),
        );
    } else {
        card = card.child(legend(&games, series.games.len() > games.len()));
    }
    card
}

/// A column with its games on top of each other. Resting the pointer on it says what they are.
fn stack(
    s: &State,
    at: usize,
    column: &Column,
    games: &[(String, String, Color)],
    peak: u64,
    wide: f32,
) -> El {
    let index = memo::index(s);
    let mut said = El::help(
        // The whole height answers the pointer, not only the coloured part.
        col()
            .key(format!("day-{at}"))
            .w(wide)
            .h(TALL)
            .justify_end()
            .gap(1.0),
        format!("{}: {}", column.name, span(column.total)),
    );
    for (record, seconds) in column.played.iter().take(5) {
        let title = index.place(record).and_then(|i| s.games.get(i));
        let title = title.map_or("A game no longer here", |g| &g.title);
        said = said.help_row(format!("{title}  {}", span(*seconds)));
    }
    said = said
        .role("img")
        .label(format!("{}: {}", column.name, span(column.total)))
        .hover(veil(0.05))
        .radius(2.0);
    if column.total == 0 {
        return said.child(el().w(wide).h(2.0).fill(edge()));
    }
    let high = |seconds: u64| seconds as f32 / peak as f32 * (TALL - 16.0);
    let mut rest = 0;
    let mut bars = Vec::new();
    for (record, seconds) in &column.played {
        match games.iter().find(|(known, _, _)| known == record) {
            Some((_, _, tint)) => bars.push((*seconds, *tint)),
            None => rest += seconds,
        }
    }
    if rest > 0 {
        bars.insert(0, (rest, other()));
    }
    for (seconds, tint) in bars {
        said = said.child(
            el().w(wide)
                .h(high(seconds).max(3.0))
                .radius(2.0)
                .fill(tint),
        );
    }
    said
}

fn legend(games: &[(String, String, Color)], more: bool) -> El {
    let entry = |name: &str, tint: Color| {
        row()
            .gap(7.0)
            .center_y()
            .child(el().size(10.0, 10.0).radius(3.0).fill(tint))
            .child(text(name.to_string()).font(LABEL).color(muted()))
    };
    let mut line = row().w_full().flex_wrap().gap(16.0);
    for (_, title, tint) in games {
        line = line.child(entry(title, *tint));
    }
    if more {
        line = line.child(entry("Other games", other()));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_is_drawn_by_the_week_without_losing_time() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let game = uuid::Uuid::from_u128(1);
        let rows: Vec<_> = (0..365)
            .map(|ago| lapis_domain::PlaytimeDay {
                date: today - chrono::Days::new(ago),
                game_id: game,
                seconds: 60,
            })
            .collect();
        let series = crate::areas::library::days::series(&rows, today, 365);
        let columns = columns(&series);
        assert_eq!(columns.len(), 53);
        assert_eq!(columns.iter().map(|c| c.total).sum::<u64>(), 365 * 60);
        assert_eq!(columns[52].total, 7 * 60);
    }
}
