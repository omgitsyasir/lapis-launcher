//! The library by keyboard: arrows move, Enter opens, Space plays, F marks a favourite.

use rune::{Key, KeyEvent, Tx};

use super::{bulk, memo};
use crate::live::Run;
use crate::state::{Page, State};

pub const SEARCH: &str = "library-search";
const SCROLL: &str = "library-scroll";

/// Keys nothing else took. Also reached from a focused tile, before it presses itself.
pub fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if s.dialog.is_some() || s.palette_open {
        return false;
    }
    if event.key == Key::Command('f') {
        if s.page != Page::Library {
            s.open_library(false);
        }
        tx.focus_when_shown(SEARCH, false);
        return true;
    }
    match &event.key {
        Key::Command(',') => {
            s.visit(Page::Settings);
            return true;
        }
        Key::Text(text) if event.mods.alt && text == "1" => {
            s.go(Page::Home);
            return true;
        }
        Key::Text(text) if event.mods.alt && text == "2" => {
            s.open_library(false);
            return true;
        }
        _ => {}
    }
    if s.page != Page::Library || tx.text_focused() {
        return false;
    }
    if event.key == Key::Escape && !s.areas.library.selected.is_empty() {
        bulk::clear(s);
        return true;
    }
    if event.key == Key::Command('a') {
        bulk::everything(s);
        return true;
    }
    if let Some(step) = step(&event.key, s.areas.library.columns.get()) {
        if let Some(place) = move_cursor(s, step) {
            tx.scroll_into_view_in(SCROLL, row_key(s, place));
            // Leaves a tile the Tab key was on, so that the cursor is the only mark.
            tx.blur();
        }
        return true;
    }
    let Some(index) = cursor(s) else {
        return false;
    };
    match &event.key {
        Key::Enter => s.open(index, "grid"),
        Key::Text(text) if text == " " => play_or_stop(s, index),
        Key::Text(text) if text.eq_ignore_ascii_case("f") => s.toggle_favourite(index),
        Key::Text(text) if text.eq_ignore_ascii_case("x") => bulk::toggle(s, index),
        _ => return false,
    }
    true
}

/// How far a key moves through the list; the ends are as far as it goes.
fn step(key: &Key, columns: usize) -> Option<isize> {
    let row = columns.max(1) as isize;
    Some(match key {
        Key::Left => -1,
        Key::Right => 1,
        Key::Up => -row,
        Key::Down => row,
        Key::PageUp => -row * 3,
        Key::PageDown => row * 3,
        Key::Home => isize::MIN,
        Key::End => isize::MAX,
        _ => return None,
    })
}

/// The virtual row a place in the list is drawn in.
fn row_key(s: &State, place: usize) -> String {
    format!("row-{}", place / s.areas.library.columns.get().max(1))
}

/// The game under the cursor, when it is among those shown.
pub fn cursor(s: &State) -> Option<usize> {
    let id = s.areas.library.cursor.as_ref()?;
    let shown = memo::shown(s);
    shown.iter().copied().find(|&i| &s.games[i].id == id)
}

/// Moves the cursor and says where in the list it is now. The first key only shows it.
pub fn move_cursor(s: &mut State, step: isize) -> Option<usize> {
    let shown = memo::shown(s);
    let last = shown.len().checked_sub(1)?;
    let id = s.areas.library.cursor.as_ref();
    let now = id.and_then(|id| shown.iter().position(|&i| &s.games[i].id == id));
    let place = match now {
        None if step == isize::MAX => last,
        None => 0,
        Some(now) => {
            let to = (now as isize).saturating_add(step);
            let whole_row = step.unsigned_abs() > 1;
            if to < 0 && whole_row && step != isize::MIN {
                now
            } else {
                to.clamp(0, last as isize) as usize
            }
        }
    };
    s.areas.library.cursor = Some(s.games[shown[place]].id.clone());
    Some(place)
}

fn play_or_stop(s: &mut State, index: usize) {
    let game = &s.games[index];
    match s.run(game) {
        Some(Run::Running | Run::Paused) => s.stop(index),
        Some(_) => {}
        None if game.installed => s.play(index),
        None if crate::views::primary::unready(s, game) => {
            crate::views::primary::set_up(s, index);
        }
        None => {
            let title = format!("{} is not installed", game.title);
            s.toast_bad(title, "Open it with Enter to install it");
        }
    }
}
