//! The game, the session and the machine.

use rune::{El, SurfaceFit, col, el, icon, row, text};

use super::meter;
use crate::hud::Hud;
use crate::icons;
use crate::theme::*;

const WIDTH: f32 = 272.0;
const ICON: f32 = 30.0;

pub fn content(hud: &Hud) -> El {
    let state = if hud.session.is_paused() {
        "Suspended"
    } else {
        "This session"
    };
    col()
        .w(WIDTH)
        .padding(14.0)
        .gap(12.0)
        .child(header(hud))
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(state).font(LABEL).color(MUTED))
                .child(el().grow(1.0))
                .child(text(hud.played.clone()).font(PLAYTIME).color(TEXT)),
        )
        .child(meter::meters(&hud.readings, hud.accent.color()))
        .child(
            text(hud.hint.clone())
                .font(LABEL)
                .color(MUTED.alpha(0.8))
                .truncate(),
        )
}

fn header(hud: &Hud) -> El {
    let title = hud.game.clone().unwrap_or_else(|| "Lapis".into());
    row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(game_icon(hud))
        .child(text(title).font(TITLE).color(TEXT).grow(1.0).truncate())
        .child(text(hud.clock.clone()).font(CLOCK).color(TEXT))
}

fn game_icon(hud: &Hud) -> El {
    let frame = el().size(ICON, ICON).radius(8.0);
    match &hud.icon {
        Some(pixels) => frame.pixels_fit(pixels, SurfaceFit::Fill),
        None => {
            let accent = hud.accent.color();
            frame
                .center()
                .fill(accent.alpha(0.22))
                .child(icon(&icons::CONTROLLER, 17.0).color(accent))
        }
    }
}
