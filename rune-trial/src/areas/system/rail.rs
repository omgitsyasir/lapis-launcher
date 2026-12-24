//! The rail of pages at the window's left, with what is always there.

use rune::{El, Icon, col, el};

use crate::areas::library::rail::place;
use crate::icons;
use crate::logic::i18n;
use crate::state::{Page, State};

const BUTTON: f32 = 44.0;
/// Add, sync and settings are always there.
const FIXED: usize = 3;

pub fn rail(s: &State, width: f32, named: bool, height: f32) -> El {
    let shown = crate::areas::library::rail::pages(s, named);
    // The buttons move together before the last would leave a low window.
    let count = (shown.len() + FIXED) as f32;
    let gap = ((height - 24.0 - count * BUTTON) / count).clamp(1.0, 10.0);
    let mut rail = col().w(width).h_full().py(12.0).gap(gap).center_y();
    if named {
        rail = rail.px(10.0);
    }
    for page in shown {
        rail = rail.child(page);
    }
    let to = |key: &str, glyph: &'static Icon, label: &str, page: Page| {
        place(key.into(), glyph, label, s.page == page, named)
            .on_press(move |s: &mut State| s.visit(page))
    };
    let settings = i18n::or("Settings", "nav.settings");
    rail.child(el().grow(1.0))
        .child(to("nav-add", &icons::ADD, "Add a game", Page::Add))
        .child(crate::areas::sync::rail(s, named))
        .child(to(
            "nav-settings",
            &icons::SETTINGS,
            settings,
            Page::Settings,
        ))
}
