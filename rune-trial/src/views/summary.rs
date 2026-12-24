//! Three small cards that head a game's first tab: its saves, achievements and emulator.

use rune::{Color, El, Icon, col, el, icon, row, text};

use super::widgets::panel;
use crate::areas::{launch, sync};
use crate::data::Game;
use crate::icons;
use crate::state::{State, Tab};
use crate::theme::*;

const GAP: f32 = 14.0;

struct Card {
    key: &'static str,
    title: &'static str,
    glyph: (&'static Icon, Color),
    says: String,
    /// How much of something is done, from 0 to 1.
    share: Option<f32>,
    tab: Tab,
}

fn saves(s: &State, index: usize) -> Card {
    let (glyph, says, tint) = sync::game_mark(s, index);
    Card {
        key: "sum-saves",
        title: "Saves",
        glyph: (glyph, tint),
        says: says.into(),
        share: None,
        tab: Tab::Saves,
    }
}

fn achievements(s: &State, tint: Color) -> Option<Card> {
    let list = &s.records.achievements;
    let done = list.iter().filter(|a| a.unlocked).count();
    (!list.is_empty()).then(|| Card {
        key: "sum-achievements",
        title: "Achievements",
        glyph: (&icons::STAR, tint),
        says: format!("{done} of {}", list.len()),
        share: Some(done as f32 / list.len() as f32),
        tab: Tab::Achievements,
    })
}

fn emulator(s: &State) -> Option<Card> {
    Some(Card {
        key: "sum-emulator",
        title: "Steam emulator",
        glyph: (&icons::EMULATOR, muted()),
        says: launch::emulator_in_short(s)?,
        share: None,
        tab: Tab::Launch,
    })
}

pub fn view(s: &State, index: usize, game: &Game, room: f32) -> El {
    let tint = game.art.palette.accent();
    let cards: Vec<Card> = [Some(saves(s, index)), achievements(s, tint), emulator(s)]
        .into_iter()
        .flatten()
        .collect();
    let width = (room - GAP * (cards.len() - 1) as f32) / cards.len() as f32;
    let mut line = row().w_full().gap(GAP);
    for card in cards {
        line = line.child(draw(card, index, width, tint));
    }
    line
}

fn draw(card: Card, index: usize, width: f32, tint: Color) -> El {
    let tab = card.tab;
    let inner = width - 32.0;
    let mut words = col()
        .grow(1.0)
        .shrink()
        .gap(3.0)
        .child(text(card.title).font(LABEL).color(muted()))
        .child(text(card.says.clone()).font(STRONG).color(ink()).truncate());
    if let Some(share) = card.share {
        let bar = inner - 32.0;
        words = words.child(
            el().size(bar, 4.0).radius(2.0).fill(veil(0.08)).child(
                el().size((bar * share).max(2.0), 4.0)
                    .radius(2.0)
                    .fill(tint),
            ),
        );
    }
    panel()
        .key(card.key)
        .role("button")
        .label(format!("{}: {}", card.title, card.says))
        .focusable(true)
        .w(width)
        .padding(16.0)
        .hover(veil(0.03))
        .on_press(move |s: &mut State| s.show_tab(index, tab))
        .child(
            row()
                .w_full()
                .gap(14.0)
                .center_y()
                .child(icon(card.glyph.0, 18.0).color(card.glyph.1))
                .child(words),
        )
}
