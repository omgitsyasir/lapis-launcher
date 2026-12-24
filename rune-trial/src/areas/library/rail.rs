//! The pages in the window's rail, in the order and choice of the player.

use rune::{Color, El, Icon, el, icon, row, text};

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

/// How many games a page lists, beside its name.
fn listed(s: &State, item: RailItem) -> Option<usize> {
    match item {
        RailItem::Library => Some(s.games.len()),
        RailItem::Installed => Some(s.games.iter().filter(|g| g.installed).count()),
        _ => None,
    }
}

pub fn flip(s: &mut State) {
    s.ui.sidebar_collapsed = !s.ui.sidebar_collapsed;
    s.save_ui();
}

/// The visible pages as buttons, with their names when `named`.
pub fn pages(s: &State, named: bool) -> Vec<El> {
    entries(&s.ui.sidebar_order, &s.ui.sidebar_hidden)
        .into_iter()
        .filter(|(_, visible)| *visible)
        .map(|(item, _)| button(s, item, named))
        .collect()
}

/// One place of the rail: an icon, and its name when there is room.
pub fn place(key: String, glyph: &'static Icon, label: &str, on: bool, named: bool) -> El {
    lit(
        key,
        (glyph, if on { blue() } else { muted() }),
        label,
        on,
        named,
    )
}

/// The same with the icon in a colour of its own.
pub fn lit(
    key: String,
    (glyph, tint): (&'static Icon, Color),
    label: &str,
    on: bool,
    named: bool,
) -> El {
    let place = row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(44.0)
        .radius(round(11.0))
        .fill(if on { surface() } else { Color::TRANSPARENT })
        .hover(veil(0.06))
        .press_scale(if named { 0.98 } else { 0.9 })
        .center_y();
    if !named {
        return place
            .w(44.0)
            .center()
            .help(label.to_string())
            .child(icon(glyph, 19.0).color(tint));
    }
    place
        .w_full()
        .px(13.0)
        .gap(13.0)
        .child(icon(glyph, 19.0).color(tint))
        .child(
            text(label.to_string())
                .font(STRONG)
                .color(if on { ink() } else { muted() })
                .truncate()
                .grow(1.0)
                .shrink(),
        )
}

fn button(s: &State, item: RailItem, named: bool) -> El {
    let waiting = waiting(s, item);
    let label = match waiting {
        Some((count, _)) if !named => format!("{} ({count})", item.label()),
        _ => item.label().to_string(),
    };
    let key = format!("nav-{}", item.id());
    let button = place(key, glyph(item), &label, is_on(s, item), named)
        .on_press(move |s: &mut State| open(s, item));
    let Some((count, tint)) = waiting else {
        let listed = listed(s, item).filter(|_| named);
        return button
            .children(listed.map(|count| text(count.to_string()).font(LABEL).color(muted())));
    };
    let mark = el().h(15.0).px(4.0).radius(7.5).center().fill(tint).child(
        text(count.min(99).to_string())
            .font(rune::tok::TextStyle::new(10.0, 700.0))
            .color(Color::BLACK),
    );
    button.child(if named {
        mark
    } else {
        mark.pin(None, Some(3.0), Some(3.0), None)
    })
}
