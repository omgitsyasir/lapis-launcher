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
        ("Arrows, Enter", "Choose and open a game in the library"),
        ("Space", "Play or stop the chosen game"),
        ("F  /  X", "Favourite or tick the chosen game"),
        ("Ctrl + A", "Tick every game shown"),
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

/// The size of everything, on any page. `areas::library::keys` has the other shortcuts.
pub fn on_key(s: &mut State, event: &rune::KeyEvent, _: &mut Tx) -> bool {
    use rune::Key;
    match &event.key {
        Key::Command('+' | '=') => scale(s, 1),
        Key::Command('-') => scale(s, -1),
        Key::Command('0') => scale(s, 0),
        _ => return false,
    }
    true
}
