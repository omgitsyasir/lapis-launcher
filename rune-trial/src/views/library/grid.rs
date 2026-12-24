//! Posters or wide cards, as many abreast as fit.

use rune::{El, GrowthSpec, col, row};

use super::PAD;
use crate::areas::library::memo;
use crate::art::{CARD, POSTER};
use crate::state::State;
use crate::views::card::{LIBRARY, game_card};

const GAP: f32 = 18.0;
/// The title and the line under it.
const WORDS: f32 = 66.0;

/// How many cards fit in a row and how wide each is.
fn fit(room: f32, target: f32) -> (usize, f32) {
    let columns = (((room + GAP) / (target + GAP)).round() as usize).max(1);
    let card = (room - GAP * (columns - 1) as f32) / columns as f32;
    (columns, card)
}

pub fn view(s: &State, count: usize, width: f32, tall: bool) -> El {
    // Cards grow a little on large screens, and the column count does the rest.
    let grow = (width / 1400.0).clamp(1.0, 1.25) * s.ui.poster_scale;
    let target = grow * if tall { 182.0 } else { 290.0 };
    let (columns, card) = fit(width - PAD * 2.0, target);
    s.areas.library.columns.set(columns);
    let size = if tall { POSTER } else { CARD };
    col()
        .key(if tall { "rows-tall" } else { "rows-wide" })
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            count.div_ceil(columns),
            card * size.1 as f32 / size.0 as f32 + WORDS,
            |_: &State, i| format!("row-{i}").into(),
            move |s: &State, i| {
                let shown = memo::shown(s);
                let mut line = row().w_full().px(PAD).py(9.0).gap(GAP);
                for &game in shown.iter().skip(i * columns).take(columns) {
                    line = line.child(game_card(s, game, LIBRARY, card, tall));
                }
                line
            },
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_fill_the_row_exactly() {
        for room in [900.0, 1200.0, 1834.0, 3000.0] {
            for target in [118.0, 182.0, 464.0] {
                let (columns, card) = fit(room, target);
                let used = card * columns as f32 + GAP * (columns - 1) as f32;
                assert!((used - room).abs() < 0.1);
                assert!(card > 80.0);
            }
        }
    }
}
