//! The pages in the window's rail, in the order and choice of the player.

use rune::{Color, El, Icon, el, icon, text};

use crate::icons;
use crate::logic::filter::LibraryFilter;
use crate::logic::sidebar::{RailItem, entries};
use crate::state::{Page, State};
use crate::theme::*;

fn glyph(item: RailItem) -> &'static Icon {
    match item {
        RailItem::Home => &icons::HOME,
        RailItem::Library => &icons::LIBRARY,
        RailItem::Installed => &icons::CONTROLLER,
        RailItem::Discover => &icons::DISCOVER,
        RailItem::Saves => &icons::SAVE,
        RailItem::Stats => &icons::STATS,
        RailItem::Extensions => &icons::EXTENSIONS,
        RailItem::Downloads => &icons::DOWNLOAD,
    }
}

fn open(s: &mut State, item: RailItem) {
    match item {
        RailItem::Library => s.open_library(false),
        RailItem::Installed => s.open_library(true),
        RailItem::Home => s.go(Page::Home),
        RailItem::Discover => s.go(Page::Discover),
        RailItem::Saves => s.visit(Page::Saves),
        RailItem::Stats => s.visit(Page::Stats),
        RailItem::Extensions => s.visit(Page::Extensions),
        RailItem::Downloads => s.visit(Page::Transfers),
    }
}

fn is_on(s: &State, item: RailItem) -> bool {
    let installed = s.areas.library.visit == Some(LibraryFilter::Installed);
    match item {
        RailItem::Library => s.page == Page::Library && !installed,
        RailItem::Installed => s.page == Page::Library && installed,
        RailItem::Home => s.page == Page::Home,
        RailItem::Discover => s.page == Page::Discover,
        RailItem::Saves => s.page == Page::Saves,
        RailItem::Stats => s.page == Page::Stats,
        RailItem::Extensions => s.page == Page::Extensions,
        RailItem::Downloads => s.page == Page::Transfers,
    }
}

/// What waits behind a page: downloads under way, and saves that need a choice.
fn waiting(s: &State, item: RailItem) -> Option<(usize, Color)> {
    let (count, tint) = match item {
        RailItem::Downloads => (s.live.jobs.len(), blue()),
        RailItem::Saves => (s.areas.library.conflicts.len(), amber()),
        _ => return None,
    };
    (count > 0).then_some((count, tint))
}

/// The visible pages as buttons.
pub fn pages(s: &State) -> Vec<El> {
    entries(&s.ui.sidebar_order, &s.ui.sidebar_hidden)
        .into_iter()
        .filter(|(_, visible)| *visible)
        .map(|(item, _)| button(s, item))
        .collect()
}

fn button(s: &State, item: RailItem) -> El {
    let on = is_on(s, item);
    let waiting = waiting(s, item);
    let label = waiting.map_or(item.label().to_string(), |(count, _)| {
        format!("{} ({count})", item.label())
    });
    let mut button = el()
        .key(format!("nav-{}", item.id()))
        .role("button")
        .label(label.clone())
        .help(label)
        .focusable(true)
        .size(44.0, 44.0)
        .radius(round(11.0))
        .center()
        .fill(if on { surface() } else { Color::TRANSPARENT })
        .hover(veil(0.06))
        .press_scale(0.9)
        .on_press(move |s: &mut State| open(s, item))
        .child(icon(glyph(item), 19.0).color(if on { blue() } else { muted() }));
    if let Some((count, tint)) = waiting {
        button = button.child(
            el().pin(None, Some(3.0), Some(3.0), None)
                .h(15.0)
                .px(4.0)
                .radius(7.5)
                .center()
                .fill(tint)
                .child(
                    text(count.min(99).to_string())
                        .font(rune::tok::TextStyle::new(10.0, 700.0))
                        .color(Color::BLACK),
                ),
        );
    }
    button
}
