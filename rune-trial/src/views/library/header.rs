//! The library's first line: how many games, their order, choosing several, and the views.

use rune::{Color, El, Icon, PopupItem, PopupMenu, Tx, el, icon, row, spacer, text};

use super::PAD;
use crate::areas::library::{bulk, choose};
use crate::icons;
use crate::logic::filter::{LibrarySort, LibraryViewMode};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::button;

pub const HEIGHT: f32 = 68.0;

pub fn view(s: &State, count: usize) -> El {
    row()
        .w_full()
        .h(HEIGHT)
        .px(PAD)
        .gap(8.0)
        .center_y()
        .child(text("Library").font(HEADING).color(ink()))
        .child(
            row()
                .h(22.0)
                .px(9.0)
                .radius(7.0)
                .center()
                .fill(blue().alpha(0.14))
                .child(text(count.to_string()).font(LABEL).color(blue())),
        )
        .child(
            text(format!("of {} games", s.games.len()))
                .font(BODY)
                .color(muted()),
        )
        .child(spacer())
        .child(order(s))
        .child(
            button("select-all", &icons::CHECK, "Select all")
                .help(
                    "Select every game shown. Ctrl+click picks single games, Shift+click a range.",
                )
                .on_press(bulk::everything),
        )
        .child(modes(s))
        .child(
            square(
                "display-options",
                &icons::SLIDERS,
                "Display options",
                s.areas.library.display,
            )
            .on_press(|s: &mut State| {
                s.areas.library.display = !s.areas.library.display;
            }),
        )
}

/// The order in words; pressing it opens every choice.
fn order(s: &State) -> El {
    let sort = LibrarySort::from_pref(&s.ui.library_sort);
    let [natural, turned] = sort.directions();
    let way = if s.ui.library_sort_asc {
        natural
    } else {
        turned
    };
    button("sort", &icons::SORT, &format!("{}: {way}", sort.label()))
        .help("Order of the games")
        .on_press(|s: &mut State, tx: &mut Tx| {
            tx.popup_menu(orders(s), "sort", |s: &mut State, picked, _| match picked {
                Some("natural") => choose::natural(s, true),
                Some("turned") => choose::natural(s, false),
                Some(sort) => choose::sort(s, LibrarySort::from_pref(sort)),
                None => {}
            });
        })
}

fn orders(s: &State) -> PopupMenu {
    let now = LibrarySort::from_pref(&s.ui.library_sort);
    let mut menu = PopupMenu::new();
    for sort in LibrarySort::ALL {
        menu = menu.item(PopupItem::new(sort.as_str(), sort.label()).checked(*sort == now));
    }
    let [natural, turned] = now.directions();
    let on = s.ui.library_sort_asc;
    menu.separator()
        .item(PopupItem::new("natural", natural).checked(on))
        .item(PopupItem::new("turned", turned).checked(!on))
}

fn modes(s: &State) -> El {
    let now = s.view_mode();
    let mut line = row().gap(2.0).padding(2.0).radius(10.0).fill(surface());
    for (mode, key, glyph, name) in [
        (
            LibraryViewMode::Grid,
            "mode-posters",
            &icons::LIBRARY,
            "Posters",
        ),
        (LibraryViewMode::Wide, "mode-cards", &icons::GRID, "Cards"),
        (
            LibraryViewMode::Steam,
            "mode-banners",
            &icons::BANNERS,
            "Banners",
        ),
        (LibraryViewMode::List, "mode-list", &icons::LIST, "List"),
    ] {
        line = line.child(
            square(key, glyph, name, mode == now)
                .size(32.0, 32.0)
                .on_press(move |s: &mut State| choose::mode(s, mode)),
        );
    }
    line
}

/// An icon-only button, lit when on.
pub fn square(key: &'static str, glyph: &'static Icon, name: &'static str, on: bool) -> El {
    el().key(key)
        .role("button")
        .label(name)
        .help(name)
        .focusable(true)
        .size(36.0, 36.0)
        .radius(9.0)
        .center()
        .fill(if on {
            blue().alpha(0.16)
        } else {
            Color::TRANSPARENT
        })
        .hover(veil(0.06))
        .press_scale(0.94)
        .child(icon(glyph, 15.0).color(if on { blue() } else { muted() }))
}
