//! The keys that work on every page, and their list in Settings.

use rune::{El, Tx, col, el, row, spacer, text};

use super::looks::scale;
use crate::state::State;
use crate::theme::*;

pub fn shortcuts() -> El {
    let keys = [
        ("Ctrl + K", "Search games"),
        ("Ctrl + F", "Search the library"),
        ("Alt + 1", "Home"),
        ("Alt + 2", "Library"),
        ("Ctrl + ,", "Settings"),
        ("Ctrl +  /  −  /  0", "Larger, smaller, usual size"),
        ("F11", "Full screen, or leave kiosk mode"),
        ("Esc", "Close or go back"),
    ];
    let mut list = col().w_full();
    for (keys, does) in keys {
        list = list.child(
            row()
                .w_full()
                .py(7.0)
                .child(text(does).font(BODY).color(ink()))
                .child(spacer())
                .child(
                    el().px(9.0)
                        .py(4.0)
                        .radius(round(7.0))
                        .fill(surface())
                        .border(1.0, edge())
                        .child(text(keys).font(LABEL).color(muted())),
                ),
        );
    }
    list
}

/// The shortcuts that work on every page. Whether the key was one.
pub fn on_key(s: &mut State, event: &rune::KeyEvent, tx: &mut Tx) -> bool {
    use crate::state::Page;
    use rune::Key;
    let alt = event.mods.alt && !event.mods.cmd;
    match &event.key {
        Key::Command('+' | '=') => scale(s, 1),
        Key::Command('-') => scale(s, -1),
        Key::Command('0') => scale(s, 0),
        Key::Command(',') => s.visit(Page::Settings),
        Key::Command('f') => {
            s.go(Page::Library);
            tx.focus("search", true);
        }
        Key::Text(key) if alt && key == "1" => s.go(Page::Home),
        Key::Text(key) if alt && key == "2" => s.go(Page::Library),
        _ => return false,
    }
    true
}
