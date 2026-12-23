//! Rune trial of the Lapis Launcher library and game page, on the mock backend.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod detail;
mod library;
mod state;
mod theme;
mod ui;

use rune::{App, AppSpec, Cx, El, Key, KeyEvent, Titlebar, Tx, col, el, row, spacer, text};
use state::State;
use theme::*;

const BAR_H: f32 = 40.0;
const RAIL_W: f32 = 64.0;

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (width, _) = cx.window_size();
    let titlebar = row()
        .w_full()
        .h(BAR_H)
        .px(20.0)
        .center_y()
        .fill(RAIL)
        .window_drag()
        .child(text("LAPIS").font(LABEL).color(TEXT))
        .child(spacer());
    let rail = col()
        .w(RAIL_W)
        .h_full()
        .py(12.0)
        .gap(8.0)
        .center_y()
        .fill(RAIL)
        .child(
            el().size(36.0, 36.0)
                .radius(12.0)
                .center()
                .fill(ACCENT)
                .child(text("L").font(HEADING).color(TEXT)),
        );
    let page = match s.open {
        Some(index) => col().key("detail").child(detail::view(s, index)),
        None => col().key("library").child(library::view(s, width - RAIL_W)),
    };
    let body = match &s.error {
        Some(error) => col()
            .padding(32.0)
            .child(text(error.clone()).font(BODY).color(TEXT)),
        None => page,
    };
    col().w_full().h_full().fill(BG).child(titlebar).child(
        row()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(rail)
            .child(body.grow(1.0).h_full().min_h(0.0)),
    )
}

fn on_key(s: &mut State, event: &KeyEvent, _tx: &mut Tx) -> bool {
    if event.key == Key::Escape && s.open.is_some() {
        s.open = None;
        return true;
    }
    false
}

/// Headless snapshots load synchronously so the first frame has data.
fn loaded(s: &mut State) {
    state::apply(s, state::load());
}

fn main() {
    let spec = AppSpec::<State> {
        setup: Some(state::start),
        poll: Some(state::poll),
        on_key: Some(on_key),
        min_size: Some((900.0, 600.0)),
        scenes: &[
            ("library", loaded),
            ("detail", |s| {
                loaded(s);
                s.open = Some(0);
            }),
        ],
        ..AppSpec::new("Lapis (Rune trial)", (1280.0, 800.0), State::default, view)
    };
    App::new(spec).titlebar(Titlebar::new(BAR_H)).run();
}
