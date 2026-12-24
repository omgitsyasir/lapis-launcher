//! Settings, Library: how the library looks and which pages the rail shows.

use rune::{El, col, row, spacer, text};

use super::choose;
use crate::icons;
use crate::logic::filter::{LibrarySort, LibraryViewMode};
use crate::logic::sidebar::{entries, moved, switched};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, chip, choice, note, section, setting, toggle};
use crate::views::library::size;

pub fn settings(s: &State, _: f32) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(looks(s))
        .child(banners(s))
        .child(rail(s))
        .child(kept(s))
}

fn looks(s: &State) -> El {
    let modes: Vec<(&str, &str)> = vec![
        (LibraryViewMode::Grid.as_str(), "Posters"),
        (LibraryViewMode::Wide.as_str(), "Cards"),
        (LibraryViewMode::Steam.as_str(), "Banners"),
        (LibraryViewMode::List.as_str(), "List"),
    ];
    let sorts: Vec<(&str, &str)> = LibrarySort::ALL
        .iter()
        .map(|sort| (sort.as_str(), sort.label()))
        .collect();
    let sort = LibrarySort::from_pref(&s.ui.library_sort);
    let [natural, turned] = sort.directions();
    section("Library")
        .child(setting(
            "View",
            "How the library page shows the games",
            choice("set-mode", &modes, s.view_mode().as_str(), |s, mode| {
                choose::mode(s, LibraryViewMode::from_pref(mode));
            }),
        ))
        .child(setting(
            "Card size",
            "For posters, cards and banners",
            size(s),
        ))
        .child(setting(
            "Order",
            "What the games are sorted by",
            choice("set-sort", &sorts, sort.as_str(), |s, sort| {
                choose::sort(s, LibrarySort::from_pref(sort));
            })
            .w(420.0),
        ))
        .child(setting(
            "Direction",
            "Games without a value always come last",
            choice(
                "set-way",
                &[("natural", natural), ("turned", turned)],
                if s.ui.library_sort_asc {
                    "natural"
                } else {
                    "turned"
                },
                |s, way| choose::natural(s, way == "natural"),
            ),
        ))
}

fn banners(s: &State) -> El {
    section("Banner rows")
        .child(setting(
            "Row height",
            "",
            choice(
                "set-rows",
                &[
                    ("compact", "Compact"),
                    ("normal", "Normal"),
                    ("tall", "Tall"),
                ],
                &s.ui.library_banner_density,
                |s, value| {
                    s.ui.library_banner_density = value.into();
                    s.save_ui();
                },
            ),
        ))
        .child(setting(
            "Picture",
            "",
            choice(
                "set-art",
                &[
                    ("header", "Capsule"),
                    ("hero", "Backdrop"),
                    ("poster", "Poster"),
                ],
                &s.ui.library_banner_art,
                |s, value| {
                    s.ui.library_banner_art = value.into();
                    s.save_ui();
                },
            ),
        ))
        .child(setting(
            "Pointer over a row",
            "",
            choice(
                "set-hover",
                &[
                    ("lift", "Highlight"),
                    ("expand", "Enlarge picture"),
                    ("none", "Nothing"),
                ],
                &s.ui.library_banner_hover,
                |s, value| {
                    s.ui.library_banner_hover = value.into();
                    s.save_ui();
                },
            ),
        ))
        .child(toggle(
            "set-badges",
            "Badges",
            "Tags and platforms on normal and tall rows",
            s.ui.library_banner_badges,
            |s| {
                s.ui.library_banner_badges = !s.ui.library_banner_badges;
                s.save_ui();
            },
        ))
}

fn rail(s: &State) -> El {
    let entries = entries(&s.ui.sidebar_order, &s.ui.sidebar_hidden);
    let last = entries.len() - 1;
    let mut card = section("Pages in the side bar").child(note(
        "Hidden pages stay within reach of Ctrl+K. Settings is always there.",
    ));
    card = card.child(toggle(
        "rail-named",
        "Show the names",
        "In windows wide enough for them. The gem in the top corner switches it too.",
        !s.ui.sidebar_collapsed,
        super::rail::flip,
    ));
    for (at, (item, visible)) in entries.into_iter().enumerate() {
        let step = |way: isize, glyph, name: &str| {
            let end = if way < 0 { at == 0 } else { at == last };
            let button = button(&format!("rail-{}-{way}", item.id()), glyph, "")
                .label(format!("Move {} {name}", item.label()))
                .h(32.0);
            if end {
                button.opacity(0.3)
            } else {
                button.on_press(move |s: &mut State| {
                    s.ui.sidebar_order = moved(&s.ui.sidebar_order, item, way);
                    s.save_ui();
                })
            }
        };
        card = card.child(
            row()
                .key(format!("rail-row-{}", item.id()))
                .w_full()
                .h(42.0)
                .gap(8.0)
                .center_y()
                .child(
                    text(item.label())
                        .font(STRONG)
                        .color(if visible { ink() } else { muted() }),
                )
                .child(spacer())
                .child(step(-1, &icons::UP, "up"))
                .child(step(1, &icons::DOWN, "down"))
                .child(
                    chip(
                        &format!("rail-show-{}", item.id()),
                        if visible { "Shown" } else { "Hidden" },
                        visible,
                    )
                    .w(84.0)
                    .on_press(move |s: &mut State| {
                        s.ui.sidebar_hidden = switched(&s.ui.sidebar_hidden, item);
                        s.save_ui();
                    }),
                ),
        );
    }
    if s.ui.sidebar_order.is_empty() && s.ui.sidebar_hidden.is_empty() {
        return card;
    }
    card.child(
        button("rail-reset", &icons::REFRESH, "Back to the usual order").on_press(
            |s: &mut State| {
                s.ui.sidebar_order.clear();
                s.ui.sidebar_hidden.clear();
                s.save_ui();
            },
        ),
    )
}

fn kept(s: &State) -> El {
    let filters = &s.ui.library_saved_filters;
    let mut card = section("Saved filters and searches");
    if filters.is_empty() {
        card = card.child(note(
            "No filter is saved. Set some up on the library page, then press the disk beside them.",
        ));
    }
    for filter in filters {
        let id = filter.id.clone();
        card = card.child(
            row()
                .key(format!("kept-{}", filter.id))
                .w_full()
                .h(42.0)
                .center_y()
                .child(text(filter.name.clone()).font(STRONG).color(ink()))
                .child(spacer())
                .child(
                    button(&format!("kept-drop-{}", filter.id), &icons::TRASH, "Remove")
                        .on_press(move |s: &mut State| choose::drop_filter(s, &id)),
                ),
        );
    }
    let searches = s.ui.library_search_recents.len();
    if searches > 0 {
        card = card.child(setting(
            "Recent searches",
            &format!("{searches} kept, to repeat them from the library page"),
            button("kept-forget", &icons::CLOSE, "Forget them").on_press(choose::forget_searches),
        ));
    }
    card
}
