//! The Ctrl+K palette: a search over games, pages, settings and actions.

use rune::{
    Color, El, Key, KeyEvent, ScrollSpec, Spring, Transition, Tx, col, el, icon, row, spacer, text,
    text_input,
};

use super::widgets::*;
use crate::areas::library::palette::{self, Command, Entry};
use crate::state::State;
use crate::theme::*;

const WIDE: f32 = 620.0;

pub fn palette(s: &State) -> El {
    let entries = palette::entries(s);
    let field = text_input(&s.palette_query, HEADING.lh(26.0))
        .key("palette-input")
        .label("Find a game, a page or an action")
        .single_line()
        .w_full()
        .color(ink())
        .placeholder("Find a game, a page or an action…", muted())
        .on_edit(|s: &mut State| {
            s.palette_pick = 0;
            &mut s.palette_query
        })
        .on_input_key(key);
    let mut list = col().w_full().gap(2.0);
    let mut group = "";
    for (place, entry) in entries.iter().enumerate() {
        if entry.group != group {
            group = entry.group;
            list = list.child(
                row()
                    .px(12.0)
                    .py(7.0)
                    .child(text(group).font(LABEL).color(muted())),
            );
        }
        list = list.child(line(s, entry, place));
    }
    if entries.is_empty() {
        list = list.child(
            row().px(12.0).py(18.0).child(
                text("Nothing by that name. Try fewer letters, or another word.")
                    .font(BODY)
                    .color(muted()),
            ),
        );
    }
    let panel = col()
        .key("palette-panel")
        .role("dialog")
        .label("Find a game, a page or an action")
        .modal(true, |s: &mut State| s.palette_open = false)
        .w(WIDE)
        .padding(14.0)
        .gap(6.0)
        .radius(24.0)
        .fill(elevated().alpha(0.94))
        .border(1.0, edge())
        .backdrop_blur(40.0)
        .shadow(30.0, 80.0, Color::BLACK.alpha(0.6))
        .transition(
            Transition::scale(0.94)
                .combined(Transition::offset(0.0, -14.0))
                .combined(Transition::opacity()),
        )
        .transition_motion(Spring::new(0.35, 0.2), Spring::new(0.18, 0.0))
        .child(row().w_full().px(10.0).py(10.0).child(field))
        .child(
            col()
                .key("palette-list")
                .w_full()
                .max_h(430.0)
                .scroll(ScrollSpec::default())
                .child(list),
        )
        .child(
            row().w_full().px(12.0).py(4.0).child(
                text("↑ ↓ to move  ·  Enter to choose  ·  Esc to close")
                    .font(LABEL)
                    .color(muted()),
            ),
        );
    fill(el())
        .key("palette-scrim")
        .fill(Color::BLACK.alpha(0.5))
        .transition(Transition::opacity())
        .child(col().w_full().py(70.0).center_y().child(panel))
}

fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    let entries = palette::entries(s);
    let count = entries.len().max(1);
    s.palette_pick = match event.key {
        Key::Down => (s.palette_pick + 1) % count,
        Key::Up => (s.palette_pick + count - 1) % count,
        Key::PageDown => (s.palette_pick + 6).min(count - 1),
        Key::PageUp => s.palette_pick.saturating_sub(6),
        Key::Enter => {
            if let Some(entry) = entries.get(s.palette_pick) {
                palette::run(s, entry.command);
            }
            return true;
        }
        Key::Escape => {
            s.palette_open = false;
            return true;
        }
        _ => return false,
    };
    tx.scroll_into_view_in("palette-list", format!("entry-{}", s.palette_pick));
    true
}

fn line(s: &State, entry: &Entry, place: usize) -> El {
    let on = place == s.palette_pick;
    let command = entry.command;
    let game = match command {
        Command::Open(i) => s.games.get(i),
        _ => None,
    };
    let lit = game.map_or(blue(), |g| g.art.palette.accent());
    let mut line = row()
        .key(format!("entry-{place}"))
        .role("option")
        .label(entry.label.clone())
        .checked(on)
        .w_full()
        .h(if game.is_some() { 50.0 } else { 38.0 })
        .px(10.0)
        .gap(13.0)
        .radius(12.0)
        .center_y()
        .fill(if on {
            lit.alpha(0.2)
        } else {
            Color::TRANSPARENT
        })
        .on_hover(move |s: &mut State| s.palette_pick = place)
        .on_press(move |s: &mut State| palette::run(s, command));
    line = match game {
        Some(game) => line.child(picture(&game.art.thumb).size(58.0, 33.0).radius(5.0)),
        None => line.child(
            row()
                .w(28.0)
                .center()
                .child(icon(entry.glyph, 15.0).color(muted())),
        ),
    };
    line = line.child(row().shrink().child(marked(&entry.label, &entry.marks)));
    line = line.child(spacer());
    if let Some(game) = game {
        let (state, tint) = state_line(s, game);
        line = line.child(text(state).font(LABEL).color(tint));
    }
    line.child(text(entry.tag).font(LABEL).color(muted()))
}
