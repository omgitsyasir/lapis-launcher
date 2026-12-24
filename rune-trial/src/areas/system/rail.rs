//! The rail of pages at the window's left, and the settings that order it.

use rune::{Color, El, Icon, col, el, icon, row, spacer, text};

use crate::icons;
use crate::logic::i18n;
use crate::logic::sidebar::{self, Item};
use crate::state::{Filter, Page, State};
use crate::theme::*;
use crate::views::controls::*;

const BUTTON: f32 = 44.0;
/// Downloads, add, sync and settings are always there.
const FIXED: usize = 4;

fn looks(item: Item) -> (&'static Icon, &'static str) {
    match item {
        Item::Home => (&icons::HOME, "Home"),
        Item::Library => (&icons::LIBRARY, "Library"),
        Item::Installed => (&icons::CONTROLLER, "Installed"),
        Item::Discover => (&icons::DISCOVER, "Discover"),
        Item::Saves => (&icons::SAVE, "Saves"),
        Item::Stats => (&icons::STATS, "Stats"),
        Item::Extensions => (&icons::EXTENSIONS, "Extensions"),
    }
}

fn name(item: Item) -> &'static str {
    i18n::or(looks(item).1, item.name_key())
}

fn shows(s: &State, item: Item) -> bool {
    let installed = s.filter == Filter::Installed;
    match item {
        Item::Home => s.page == Page::Home,
        Item::Library => s.page == Page::Library && !installed,
        Item::Installed => s.page == Page::Library && installed,
        Item::Discover => s.page == Page::Discover,
        Item::Saves => s.page == Page::Saves,
        Item::Stats => s.page == Page::Stats,
        Item::Extensions => s.page == Page::Extensions,
    }
}

fn open(s: &mut State, item: Item) {
    match item {
        Item::Home => s.go(Page::Home),
        Item::Library => {
            if s.filter == Filter::Installed {
                s.filter = Filter::All;
            }
            s.go(Page::Library);
        }
        Item::Installed => {
            s.filter = Filter::Installed;
            s.go(Page::Library);
        }
        Item::Discover => s.go(Page::Discover),
        Item::Saves => s.visit(Page::Saves),
        Item::Stats => s.go(Page::Stats),
        Item::Extensions => s.go(Page::Extensions),
    }
}

fn place(key: &str, glyph: &'static Icon, label: &str, on: bool) -> El {
    el().key(key.to_string())
        .role("button")
        .label(label.to_string())
        .help(label.to_string())
        .size(BUTTON, BUTTON)
        .radius(round(11.0))
        .center()
        .fill(if on { surface() } else { Color::TRANSPARENT })
        .hover(veil(0.06))
        .press_scale(0.9)
        .child(icon(glyph, 19.0).color(if on { blue() } else { muted() }))
}

pub fn rail(s: &State, width: f32, height: f32) -> El {
    let shown = sidebar::ordered(&s.ui.sidebar_order).into_iter();
    let shown: Vec<Item> = shown
        .filter(|item| !sidebar::hidden(&s.ui.sidebar_hidden, *item))
        .collect();
    // The buttons move together before the last would leave a low window.
    let count = (shown.len() + FIXED) as f32;
    let gap = ((height - 24.0 - count * BUTTON) / count).clamp(1.0, 10.0);
    let mut rail = col().w(width).h_full().py(12.0).gap(gap).center_y();
    for item in shown {
        let (glyph, _) = looks(item);
        rail = rail.child(
            place(
                &format!("nav-{}", item.id()),
                glyph,
                name(item),
                shows(s, item),
            )
            .on_press(move |s: &mut State| open(s, item)),
        );
    }
    let to = |key: &str, glyph: &'static Icon, label: &str, page: Page| {
        place(key, glyph, label, s.page == page).on_press(move |s: &mut State| s.visit(page))
    };
    let settings = i18n::or("Settings", "nav.settings");
    rail.child(to(
        "nav-transfers",
        &icons::DOWNLOAD,
        "Downloads",
        Page::Transfers,
    ))
    .child(el().grow(1.0))
    .child(to("nav-add", &icons::ADD, "Add a game", Page::Add))
    .child(sync_state(s))
    .child(to(
        "nav-settings",
        &icons::SETTINGS,
        settings,
        Page::Settings,
    ))
}

/// Where saves sync to, at the foot of the rail.
fn sync_state(s: &State) -> El {
    let (glyph, label, color) = if s.drive {
        (&icons::GOOGLE_DRIVE, "Syncing to Google Drive", blue())
    } else {
        (&icons::CLOUD, "No sync remote", muted())
    };
    el().key("sync-state")
        .label(label)
        .help(label)
        .size(BUTTON, BUTTON)
        .center()
        .child(icon(glyph, 19.0).color(color))
}

/// The list in Settings: order, and what is hidden.
pub fn editor(s: &State) -> El {
    let mut list = col().w_full().gap(2.0).child(note(
        "Downloads, adding a game and Settings are always there.",
    ));
    for item in sidebar::ordered(&s.ui.sidebar_order) {
        let hidden = sidebar::hidden(&s.ui.sidebar_hidden, item);
        let id = item.id();
        let step = |up: bool| {
            let (glyph, does) = if up {
                (&icons::UP, "up")
            } else {
                (&icons::DOWN, "down")
            };
            button(&format!("rail-{does}-{id}"), glyph, "")
                .label(format!("Move {} {does}", name(item)))
                .on_press(move |s: &mut State| {
                    s.ui.sidebar_order = sidebar::moved(&s.ui.sidebar_order, item, up);
                    s.save_ui();
                })
        };
        let tint = if hidden { muted() } else { ink() };
        list = list.child(
            row()
                .key(format!("rail-row-{id}"))
                .w_full()
                .py(4.0)
                .gap(8.0)
                .center_y()
                .child(icon(looks(item).0, 17.0).color(muted()))
                .child(text(name(item)).font(STRONG).color(tint))
                .child(spacer())
                .child(step(true))
                .child(step(false))
                .child(
                    chip(
                        &format!("rail-shown-{id}"),
                        if hidden { "Hidden" } else { "Shown" },
                        !hidden,
                    )
                    .label(format!("{} in the rail", name(item)))
                    .on_press(move |s: &mut State| {
                        sidebar::flip(&mut s.ui.sidebar_hidden, item);
                        s.save_ui();
                    }),
                ),
        );
    }
    list.child(
        row().py(8.0).child(
            button(
                "rail-reset",
                &icons::REFRESH,
                i18n::or("Reset", "common.reset"),
            )
            .on_press(|s: &mut State| {
                s.ui.sidebar_order.clear();
                s.ui.sidebar_hidden.clear();
                s.save_ui();
            }),
        ),
    )
}
