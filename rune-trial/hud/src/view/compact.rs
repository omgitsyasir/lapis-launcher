//! One line: the clock and how long the session has lasted.

use rune::{El, el, icon, row, text};

use crate::hud::Hud;
use crate::icons;
use crate::theme::*;

pub fn content(hud: &Hud) -> El {
    let accent = hud.accent.color();
    let line = row()
        .h(34.0)
        .px(13.0)
        .gap(10.0)
        .center_y()
        .child(el().size(7.0, 7.0).radius(3.5).fill(accent))
        .child(text(hud.clock.clone()).font(CLOCK).color(TEXT))
        .child(el().size(1.0, 14.0).fill(MUTED.alpha(0.35)))
        .child(text(hud.played.clone()).font(VALUE).color(MUTED));
    if hud.session.is_paused() {
        line.child(icon(&icons::PAUSE, 12.0).color(MUTED))
    } else {
        line
    }
}
