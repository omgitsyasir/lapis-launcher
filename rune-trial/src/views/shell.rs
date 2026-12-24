//! The window: top bar, icon rail, the current page and overlays.

use rune::{Color, Cx, El, Icon, Spring, Transition, col, el, icon, row, spacer, text};

use super::widgets::*;
use super::{discover, extensions, game, home, library, overlay, settings, stats};
use crate::areas;
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;

pub const BAR_H: f32 = 50.0;
const RAIL_W: f32 = 65.0;
/// Room the window's own minimise, maximise and close buttons take.
const CAPTION_W: f32 = 150.0;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (width, height) = cx.window_size();
    if s.prefs.motion && !s.ui.reduce_motion {
        cx.reduced_motion(false);
    }
    let full = cx.is_full_screen();
    let inner = width - RAIL_W - 1.0;
    let tall = height - BAR_H - 1.0;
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
    let frame = fill(col())
        .child(titlebar(s, width, full))
        .child(el().w_full().h(1.0).fill(edge()))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(rail(s))
                .child(el().w(1.0).h_full().fill(edge()))
                .child(
                    el().grow(1.0)
                        .h_full()
                        .min_h(0.0)
                        .clip_soft(0.0)
                        .child(fill(body)),
                ),
        );
    let mut root = el().w_full().h_full().fill(bg());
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
    if let Some(dialog) = super::controls::dialog(s) {
        root = root.child(dialog);
    }
    if s.palette_open {
        root = root.child(overlay::palette(s));
    }
    if let Some(notices) = super::notices::corner(s) {
        root = root.child(notices);
    }
    if let Some(hint) = areas::get::drop_hint(s) {
        root = root.child(hint);
    }
    areas::get::catch_drops(root)
}

fn titlebar(s: &State, width: f32, full: bool) -> El {
    let name = match s.page {
        Page::Home => "Home",
        Page::Library => "Library",
        Page::Discover => "Discover",
        Page::Stats => "Stats & Playtime",
        Page::Extensions => "Extensions",
        Page::Settings => "Settings",
        Page::Add => "Add a Game",
        Page::Transfers => "Downloads",
        Page::Saves => "Saves",
        Page::Game(_) => "Game Details",
    };
    let button = |key: &'static str, glyph: &'static Icon, live: bool| {
        el().key(key)
            .role("button")
            .label(key)
            .help(key)
            .size(30.0, 30.0)
            .radius(8.0)
            .center()
            .hover(Color::WHITE.alpha(0.07))
            .child(icon(glyph, 15.0).color(if live { ink() } else { muted().alpha(0.35) }))
    };
    let search_w = (width * 0.28).clamp(240.0, 440.0);
    let search = row()
        .pin(Some((width - search_w) / 2.0), Some(7.0), None, None)
        .key("search-box")
        .role("button")
        .label("Search games and actions")
        .w(search_w)
        .h(36.0)
        .px(12.0)
        .gap(10.0)
        .radius(10.0)
        .center_y()
        .fill(surface())
        .border(1.0, edge())
        .hover(Color::WHITE.alpha(0.04))
        .on_press(open_palette)
        .child(icon(&icons::SEARCH, 14.0).color(muted()))
        .child(text("Search games & actions…").font(BODY).color(muted()))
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
                el().size(24.0, 24.0)
                    .label("Lapis")
                    .pixels_fit(&s.gem, rune::SurfaceFit::Fit),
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
        .child(spacer())
        .child(
            button("Full screen (F11)", &icons::EXPAND, true)
                .on_press(|_: &mut State, tx: &mut rune::Tx| tx.toggle_full_screen()),
        );
    // Full screen has no window buttons to leave room for.
    bar = bar.child(el().w(if full { 8.0 } else { CAPTION_W }));
    el().w_full().h(BAR_H).child(bar).child(search)
}

fn rail(s: &State) -> El {
    let item = |key: &'static str, glyph: &'static Icon, label: &'static str, on: bool| {
        el().key(key)
            .role("button")
            .label(label)
            .help(label)
            .size(44.0, 44.0)
            .radius(11.0)
            .center()
            .fill(if on { surface() } else { Color::TRANSPARENT })
            .hover(Color::WHITE.alpha(0.06))
            .press_scale(0.9)
            .child(icon(glyph, 19.0).color(if on { blue() } else { muted() }))
    };
    col()
        .w(RAIL_W)
        .h_full()
        .py(12.0)
        .gap(10.0)
        .center_y()
        .child(
            item("nav-home", &icons::HOME, "Home", s.page == Page::Home)
                .on_press(|s: &mut State| s.go(Page::Home)),
        )
        .child(
            item(
                "nav-library",
                &icons::LIBRARY,
                "Library",
                s.page == Page::Library,
            )
            .on_press(|s: &mut State| s.go(Page::Library)),
        )
        .child(
            item(
                "nav-discover",
                &icons::DISCOVER,
                "Discover",
                s.page == Page::Discover,
            )
            .on_press(|s: &mut State| s.go(Page::Discover)),
        )
        .child(
            item("nav-stats", &icons::STATS, "Stats", s.page == Page::Stats)
                .on_press(|s: &mut State| s.go(Page::Stats)),
        )
        .child(
            item(
                "nav-extensions",
                &icons::EXTENSIONS,
                "Extensions",
                s.page == Page::Extensions,
            )
            .on_press(|s: &mut State| s.visit(Page::Extensions)),
        )
        .child(
            item("nav-saves", &icons::SAVE, "Saves", s.page == Page::Saves)
                .on_press(|s: &mut State| s.visit(Page::Saves)),
        )
        .child(
            item(
                "nav-transfers",
                &icons::DOWNLOAD,
                "Downloads",
                s.page == Page::Transfers,
            )
            .on_press(|s: &mut State| s.visit(Page::Transfers)),
        )
        .child(el().grow(1.0))
        .child(
            item("nav-add", &icons::ADD, "Add a game", s.page == Page::Add)
                .on_press(|s: &mut State| s.visit(Page::Add)),
        )
        .child(sync_state(s))
        .child(
            item(
                "nav-settings",
                &icons::SETTINGS,
                "Settings",
                s.page == Page::Settings,
            )
            .on_press(|s: &mut State| s.visit(Page::Settings)),
        )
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
        .size(44.0, 44.0)
        .center()
        .child(icon(glyph, 19.0).color(color))
}

pub fn open_palette(s: &mut State, tx: &mut rune::Tx) {
    s.palette_open = true;
    s.palette_pick = 0;
    s.palette_query.clear();
    tx.focus("palette-input", false);
}
