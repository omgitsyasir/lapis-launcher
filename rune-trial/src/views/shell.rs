//! The window: top bar, icon rail, the current page and overlays.

use rune::{Cx, El, Icon, Spring, Transition, col, el, icon, row, spacer, text};

use super::widgets::*;
use super::{discover, extensions, game, home, library, overlay, settings, stats};
use crate::areas;
use crate::icons;
use crate::logic::i18n;
use crate::state::{Page, State};
use crate::theme::*;

pub const BAR_H: f32 = 50.0;
const RAIL_W: f32 = 65.0;
/// With the names of the pages, where the window has room for them.
const NAMED_W: f32 = 208.0;
const NAMED_FROM: f32 = 1150.0;
/// Room the window's own minimise, maximise and close buttons take.
const CAPTION_W: f32 = 150.0;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let zoom = crate::theme::zoom(&s.ui, s.areas.system.window);
    cx.zoom(zoom);
    // The window's own buttons keep their size.
    cx.titlebar_height(BAR_H * zoom);
    let (width, height) = cx.window_size();
    if s.ui.reduce_motion {
        cx.reduced_motion(true);
    } else if s.prefs.motion {
        cx.reduced_motion(false);
    }
    cx.caption_color(ink());
    // Kiosk mode shows the page alone.
    let kiosk = s.areas.system.kiosk;
    let named = !s.ui.sidebar_collapsed && width >= NAMED_FROM;
    let rail = if named { NAMED_W } else { RAIL_W };
    let (rail_w, bar_h) = if kiosk {
        (0.0, 0.0)
    } else {
        (rail + 1.0, BAR_H + 1.0)
    };
    let full = cx.is_full_screen();
    let inner = width - rail_w;
    let tall = height - bar_h;
    let (key, page) = match s.page {
        Page::Home => ("page-home", home::view(s, inner, tall)),
        Page::Library => ("page-library", library::view(s, inner)),
        Page::Discover => ("page-discover", discover::view(s, inner)),
        Page::Stats => ("page-stats", stats::view(s, inner)),
        Page::Extensions => ("page-extensions", extensions::view(s, inner)),
        Page::Settings => ("page-settings", settings::view(s, inner)),
        Page::Add => ("page-add", areas::get::add(s, inner)),
        Page::Transfers => ("page-transfers", areas::get::transfers(s, inner)),
        Page::Saves => ("page-saves", areas::launch::saves(s, inner)),
        Page::Game(index) => ("page-game", game::view(s, index, inner, tall)),
    };
    let body = match &s.error {
        Some(error) => col()
            .padding(32.0)
            .child(text(error.clone()).font(BODY).color(ink())),
        None => col()
            .key(key)
            .child(page)
            .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
            .transition_motion(Spring::new(0.4, 0.05), Spring::new(0.15, 0.0)),
    };
    let mut middle = row().w_full().grow(1.0).min_h(0.0);
    let mut frame = fill(col());
    if !kiosk {
        frame = frame
            .child(titlebar(
                s,
                width,
                if full { 8.0 } else { CAPTION_W / zoom },
            ))
            .child(el().w_full().h(1.0).fill(edge()));
        middle = middle
            .child(areas::system::rail(s, rail, named, tall))
            .child(el().w(1.0).h_full().fill(edge()));
    }
    let frame = frame.child(
        middle.child(
            col()
                .grow(1.0)
                .h_full()
                .min_h(0.0)
                .children(super::offline::banner(s))
                .child(
                    el().w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .clip_soft(0.0)
                        .child(fill(body)),
                ),
        ),
    );
    let mut root = el().w_full().h_full().fill(bg());
    if s.ui.ambient_background {
        root = root.child(super::glow::ambient(width, height));
    }
    // The colours of the game being shown light the window behind it.
    let shown = match s.page {
        Page::Home => s.games.get(s.focus),
        Page::Game(index) => s.games.get(index),
        _ => None,
    };
    if let Some(game) = shown.filter(|_| s.prefs.glow) {
        root = root.child(
            super::glow::view(game.art.palette, width, height)
                .key(format!("glow-{}", game.id))
                .transition(Transition::opacity())
                .transition_motion(Spring::new(0.7, 0.0), Spring::new(0.5, 0.0)),
        );
    }
    root = root.child(frame);
    if let Some(welcome) = areas::sync::welcome(s) {
        root = root.child(welcome);
    }
    // Under a dialog, whose buttons they would cover in a small window.
    if let Some(notices) = super::notices::corner(s) {
        root = root.child(notices);
    }
    if let Some(drawer) = super::drawer::view(s) {
        root = root.child(drawer);
    }
    if let Some(dialog) = super::controls::dialog(s) {
        root = root.child(dialog);
    }
    if s.palette_open {
        root = root.child(overlay::palette(s));
    }
    if let Some(hint) = areas::get::drop_hint(s) {
        root = root.child(hint);
    }
    areas::get::catch_drops(root)
}

fn titlebar(s: &State, width: f32, end: f32) -> El {
    let name = match s.page {
        Page::Home => i18n::or("Home", "nav.home"),
        Page::Library => i18n::or("Library", "nav.library"),
        Page::Discover => i18n::or("Discover", "nav.discover"),
        Page::Stats => "Stats & Playtime",
        Page::Extensions => i18n::or("Extensions", "nav.extensions"),
        Page::Settings => i18n::or("Settings", "nav.settings"),
        Page::Add => "Add a Game",
        Page::Transfers => "Downloads",
        Page::Saves => i18n::or("Saves", "nav.saves"),
        Page::Game(_) => "Game Details",
    };
    let button = |key: &'static str, glyph: &'static Icon, live: bool| {
        el().key(key)
            .role("button")
            .label(key)
            .help(key)
            .size(30.0, 30.0)
            .radius(round(8.0))
            .center()
            .hover(veil(0.07))
            .child(icon(glyph, 15.0).color(if live { ink() } else { muted().alpha(0.35) }))
    };
    let search_w = (width * 0.28).clamp(240.0, 440.0);
    // An update to tell of needs the room at the right of a small window.
    let news = s.areas.system.updates.found.is_some() && width < 1180.0;
    let aside = if news { (1180.0 - width) * 0.45 } else { 0.0 };
    let search = row()
        .pin(
            Some((width - search_w) / 2.0 - aside),
            Some(7.0),
            None,
            None,
        )
        .key("search-box")
        .role("button")
        .label("Search games and actions")
        .w(search_w)
        .h(36.0)
        .px(12.0)
        .gap(10.0)
        .radius(round(10.0))
        .center_y()
        .fill(surface())
        .border(1.0, edge())
        .hover(veil(0.04))
        .on_press(open_palette)
        .child(icon(&icons::SEARCH, 14.0).color(muted()))
        .child(
            text(i18n::or("Search games & actions…", "topbar.search"))
                .font(BODY)
                .color(muted())
                .truncate()
                .shrink(),
        )
        .child(spacer())
        .child(text("Ctrl+K").font(LABEL).color(muted()));
    let mut bar = row()
        .w_full()
        .h_full()
        .gap(6.0)
        .center_y()
        .window_drag()
        .child(
            el().w(RAIL_W - 6.0).h_full().center().child(
                el().key("rail-names")
                    .role("button")
                    .label("Names in the side bar")
                    .help("Show or hide the names in the side bar")
                    .focusable(true)
                    .size(36.0, 36.0)
                    .radius(round(9.0))
                    .center()
                    .hover(veil(0.07))
                    .on_press(areas::library::rail::flip)
                    .child(
                        el().size(24.0, 24.0)
                            .pixels_fit(&s.gem, rune::SurfaceFit::Fit),
                    ),
            ),
        )
        .child(el().w(1.0).h(18.0).fill(edge()))
        .child(
            button("Back", &icons::BACK, !s.history.is_empty()).on_press(|s: &mut State| s.back()),
        )
        .child(
            button("Forward", &icons::FORWARD, !s.future.is_empty())
                .on_press(|s: &mut State| s.forward()),
        )
        .child(text(name).font(BODY).color(ink()))
        .child(spacer());
    if let Some(update) = update_pill(s) {
        bar = bar.child(update);
    }
    bar = bar
        .child(bell(s, button("Notifications", &icons::BELL, true)))
        .child(
            button("Activity", &icons::ACTIVITY, true)
                .on_press(|s: &mut State| areas::library::log::toggle(s)),
        )
        .child(
            button("Full screen (F11)", &icons::EXPAND, true)
                .on_press(|_: &mut State, tx: &mut rune::Tx| tx.toggle_full_screen()),
        );
    // Full screen has no window buttons to leave room for.
    bar = bar.child(el().w(end));
    el().w_full().h(BAR_H).child(bar).child(search)
}

/// Says that a newer Lapis is out, and opens what it brings.
fn update_pill(s: &State) -> Option<El> {
    let info = s.areas.system.updates.found.as_ref()?;
    let label = format!("Update {}", info.version);
    let pill = row()
        .key("update-pill")
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(28.0)
        .px(11.0)
        .gap(7.0)
        .radius(14.0)
        .center()
        .fill(blue().alpha(0.16))
        .border(1.0, blue().alpha(0.5))
        .hover(blue().alpha(0.12))
        .on_press(|s: &mut State| s.show(areas::system::update_dialog))
        .child(icon(&icons::DOWNLOAD, 13.0).color(blue()))
        .child(text(label).font(LABEL).color(blue()));
    Some(pill)
}

/// The notifications' button, with a dot while some are unread.
fn bell(s: &State, button: El) -> El {
    let unread = s.areas.system.journal.unread;
    let button = button.on_press(areas::system::journal::open);
    if unread == 0 {
        return button;
    }
    button
        .label(format!("Notifications, {unread} unread"))
        .child(
            el().pin(None, Some(4.0), Some(4.0), None)
                .size(8.0, 8.0)
                .radius(4.0)
                .fill(blue()),
        )
}

pub fn open_palette(s: &mut State, tx: &mut rune::Tx) {
    s.palette_open = true;
    s.palette_pick = 0;
    s.palette_query.clear();
    tx.focus("palette-input", false);
}
