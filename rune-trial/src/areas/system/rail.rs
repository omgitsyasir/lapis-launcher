//! The rail of pages at the window's left, with what is always there.

use rune::{Color, El, Icon, col, el, icon};

use crate::icons;
use crate::logic::i18n;
use crate::state::{Page, State};
use crate::theme::*;

const BUTTON: f32 = 44.0;
/// Add, sync and settings are always there.
const FIXED: usize = 3;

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
    let shown = crate::areas::library::rail::pages(s);
    // The buttons move together before the last would leave a low window.
    let count = (shown.len() + FIXED) as f32;
    let gap = ((height - 24.0 - count * BUTTON) / count).clamp(1.0, 10.0);
    let mut rail = col().w(width).h_full().py(12.0).gap(gap).center_y();
    for page in shown {
        rail = rail.child(page);
    }
    let to = |key: &str, glyph: &'static Icon, label: &str, page: Page| {
        place(key, glyph, label, s.page == page).on_press(move |s: &mut State| s.visit(page))
    };
    let settings = i18n::or("Settings", "nav.settings");
    rail.child(el().grow(1.0))
        .child(to("nav-add", &icons::ADD, "Add a game", Page::Add))
        .child(crate::areas::sync::rail(s))
        .child(to(
            "nav-settings",
            &icons::SETTINGS,
            settings,
            Page::Settings,
        ))
}
