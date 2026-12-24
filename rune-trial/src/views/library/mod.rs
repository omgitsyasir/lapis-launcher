//! Every game: posters, wide cards, banner rows or a list, in a virtualised page.

mod banners;
mod bulk_bar;
mod display;
mod filters;
mod grid;
mod header;
mod list;
mod panel;
mod shelves;

pub use display::size;
use rune::{El, ScrollSpec, col, row, text};

use super::controls::{button, primary};
use super::widgets::*;
use crate::areas::library::{choose, keys, memo};
use crate::icons;
use crate::logic::filter::{LibraryFilter, LibraryViewMode};
use crate::state::{Page, State};
use crate::theme::*;

const PAD: f32 = 28.0;

pub fn view(s: &State, width: f32) -> El {
    let shown = memo::shown(s);
    let store = &s.areas.library;
    let mut page = col()
        .key("library")
        .w_full()
        .h_full()
        // The bar for the chosen games takes the header's place, so that no tile moves.
        .child(if store.selected.is_empty() {
            header::view(s, shown.len())
        } else {
            bulk_bar::view(s)
        });
    if store.display {
        page = page.child(display::view(s));
    }
    page = page
        .child(filters::view(s, width))
        .child(shelves::view(s))
        .child(shelves::kept(s));
    if store.panel {
        page = page.child(panel::view(s));
    }
    let mut body = col()
        .key("library-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default());
    body = if shown.is_empty() {
        body.child(nothing(s))
    } else {
        body.child(match s.view_mode() {
            LibraryViewMode::Grid => grid::view(s, shown.len(), width, true),
            LibraryViewMode::Wide => grid::view(s, shown.len(), width, false),
            LibraryViewMode::Steam => banners::view(s, shown.len(), width),
            LibraryViewMode::List => list::view(s, shown.len(), width),
        })
    };
    page = page.child(body);
    if keys::cursor(s).is_some() {
        page = page.child(hint());
    }
    page
}

/// What the keys do, while they are in use.
fn hint() -> El {
    row()
        .w_full()
        .h(30.0)
        .px(PAD)
        .center_y()
        .fill(surface())
        .child(
            text("Enter opens  ·  Space plays or stops  ·  F favourite  ·  X selects  ·  Ctrl+F searches")
                .font(LABEL)
                .color(muted()),
        )
}

/// Why the page is empty, and the way out.
fn nothing(s: &State) -> El {
    let (title, detail) = if s.games.is_empty() {
        (
            "Your library is empty",
            "Add a game by searching for it, or point Lapis at a folder that holds one.",
        )
    } else {
        match s.library_filter() {
            LibraryFilter::Hidden => ("No hidden games", "Hide a game from its right-click menu."),
            LibraryFilter::Favorites => (
                "No favourites here",
                "Mark one with the star on its page, or from its right-click menu.",
            ),
            LibraryFilter::Conflicts => (
                "No save conflicts",
                "Every game's saves agree across your devices.",
            ),
            LibraryFilter::Running => ("Nothing is running", "Games you play show up here."),
            _ => (
                "No game fits",
                "Loosen the filters or the search to see more.",
            ),
        }
    };
    let way_out = if s.games.is_empty() {
        Some(primary("empty-add", "Add a game").on_press(|s: &mut State| s.visit(Page::Add)))
    } else {
        s.library_narrowed().then(|| {
            button("empty-reset", &icons::CLOSE, "Show every game").on_press(choose::reset)
        })
    };
    let mut words = col()
        .key("library-empty")
        .w_full()
        .py(70.0)
        .center_y()
        .gap(10.0)
        .child(text(title).font(HEADING).color(ink()))
        .child(text(detail).font(BODY).color(muted()));
    if let Some(way_out) = way_out {
        words = words.child(way_out);
    }
    words
}

/// The title with the letters that were searched for picked out.
fn title(s: &State, game: usize) -> El {
    let Some(game) = s.games.get(game) else {
        return text("");
    };
    marked(&game.title, &searched(s, &game.title))
}
