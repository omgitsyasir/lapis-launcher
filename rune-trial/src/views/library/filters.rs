//! The library's filters, its search and the way to more of both.

use rune::{El, Key, KeyEvent, PopupMenu, Tx, el, icon, row, spacer, text, text_input};

use super::PAD;
use crate::areas::library::{choose, keys};
use crate::icons;
use crate::logic::filter::LibraryFilter;
use crate::logic::search::SearchScope;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, chip, field_enter};

pub fn view(s: &State, width: f32) -> El {
    let now = s.library_filter();
    let mut bar = row().w_full().px(PAD).gap(7.0).center_y();
    for filter in LibraryFilter::ALL {
        let key = format!("filter-{}", filter.as_str());
        bar = bar.child(
            chip(&key, filter.label(), *filter == now)
                .on_press(move |s: &mut State| choose::filter(s, *filter)),
        );
    }
    bar = bar.child(spacer());
    if s.library_narrowed() {
        bar = bar.child(
            icon_button("filters-reset", &icons::CLOSE, "Show every game").on_press(choose::reset),
        );
    }
    let active = s.ui.library_query.active_count();
    let open = s.areas.library.panel;
    // What the reset button and the count need comes out of the search field.
    let taken = if s.library_narrowed() { 44.0 } else { 0.0 } + if active > 0 { 26.0 } else { 0.0 };
    let name = if active > 0 {
        format!("Filters ({active})")
    } else {
        "Filters".to_string()
    };
    let more = button("filters-more", &icons::FILTER, &name);
    let more = if open || active > 0 {
        more.border(1.0, blue().alpha(0.55))
    } else {
        more
    };
    bar.child(more.on_press(|s: &mut State| {
        s.areas.library.panel = !s.areas.library.panel;
    }))
    .child(saving(s))
    // The name takes the place of the search, which a small window has no room for besides.
    .children(
        (!s.areas.library.naming).then(|| search(s, (width * 0.24 - taken).clamp(150.0, 330.0))),
    )
}

pub fn icon_button(key: &'static str, glyph: &'static rune::Icon, name: &'static str) -> El {
    super::header::square(key, glyph, name, false)
}

/// Keeps the filters in force under a name.
fn saving(s: &State) -> El {
    if !s.areas.library.naming {
        return icon_button("filter-save", &icons::SAVE, "Save these filters").on_press(
            |s: &mut State, tx: &mut Tx| {
                s.areas.library.naming = true;
                tx.focus_when_shown(choose::NAME_FIELD, false);
            },
        );
    }
    row()
        .gap(6.0)
        .center_y()
        .child(
            field_enter(s, choose::NAME_FIELD, "Name this filter", |s, _| {
                choose::save_filter(s);
            })
            .w(160.0),
        )
        .child(
            icon_button("filter-save-yes", &icons::CHECK, "Save the filter")
                .on_press(choose::save_filter),
        )
        .child(
            icon_button("filter-save-no", &icons::CLOSE, "Do not save").on_press(
                |s: &mut State| {
                    s.areas.library.naming = false;
                },
            ),
        )
}

fn search(s: &State, width: f32) -> El {
    let scope = SearchScope::from_pref(&s.ui.library_search_scope);
    let hint = match scope {
        SearchScope::All => "Search the library".to_string(),
        scope => format!("Search by {}", scope.label().to_lowercase()),
    };
    let input = text_input(&s.query, BODY.lh(20.0))
        .key(keys::SEARCH)
        .label("Search the library")
        .single_line()
        .grow(1.0)
        .shrink()
        .color(ink())
        .placeholder(hint, muted())
        .on_edit(|s: &mut State| &mut s.query)
        .on_input_key(|s: &mut State, event: &KeyEvent, tx: &mut Tx| {
            match event.key {
                Key::Enter => choose::remember_search(s),
                Key::Escape if s.query.text.is_empty() => tx.blur(),
                Key::Escape => s.query.clear(),
                // On to the games found.
                Key::Down => {
                    tx.blur();
                    s.areas.library.cursor = None;
                    keys::move_cursor(s, 1);
                }
                _ => return false,
            }
            true
        });
    let scopes = el()
        .key("search-scope")
        .role("button")
        .label("Which fields to search")
        .help("Which fields to search")
        .focusable(true)
        .size(26.0, 26.0)
        .radius(7.0)
        .center()
        .hover(veil(0.07))
        .on_press(|s: &mut State, tx: &mut Tx| {
            let options = SearchScope::ALL.iter().map(|s| (s.as_str(), s.label()));
            let menu = PopupMenu::picker(options, &s.ui.library_search_scope);
            tx.popup_menu(menu, "search-scope", |s: &mut State, picked, _| {
                if let Some(picked) = picked {
                    choose::scope(s, SearchScope::from_pref(picked));
                }
            });
        })
        .child(
            icon(&icons::DOWN, 12.0).color(if scope == SearchScope::All {
                muted()
            } else {
                blue()
            }),
        );
    let mut line = row()
        .w(width)
        .h(36.0)
        .px(10.0)
        .gap(8.0)
        .radius(9.0)
        .center_y()
        .fill(surface())
        .border(1.0, edge())
        .child(icon(&icons::SEARCH, 13.0).color(muted()))
        .child(input);
    if !s.query.text.is_empty() {
        line = line.child(
            el().key("search-clear")
                .role("button")
                .label("Clear the search")
                .size(20.0, 20.0)
                .center()
                .on_press(|s: &mut State| s.query.clear())
                .child(icon(&icons::CLOSE, 11.0).color(muted())),
        );
    }
    if scope != SearchScope::All {
        line = line.child(text(scope.label()).font(LABEL).color(blue()));
    }
    line.child(scopes)
}
