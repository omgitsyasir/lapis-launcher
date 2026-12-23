//! The card in its corner. Everything around it is left clear, so the game shows through.

mod compact;
mod expanded;
mod meter;

use rune::{Color, Cx, El, Spring, Transition, col, el};

use crate::hud::Hud;
use crate::theme::*;

/// The overlay window: the expanded card and the room its shadow needs.
pub const WINDOW: (f32, f32) = (316.0, 262.0);
/// Between the card and the edges of the screen.
const EDGE: f32 = 16.0;
const RADIUS: f32 = 14.0;
/// How far the card slides as it comes and goes.
const TRAVEL: f32 = 14.0;
const RESIZE: Spring = Spring::new(0.38, 0.12);

pub fn root(hud: &Hud, cx: &mut Cx<Hud>) -> El {
    if hud.full_motion {
        cx.reduced_motion(false);
    }
    let root = el().w_full().h_full();
    if hud.shown {
        root.child(card(hud))
    } else {
        root
    }
}

fn card(hud: &Hud) -> El {
    let [left, top, right, bottom] = hud.corner.pins(EDGE);
    let accent = hud.accent.color();
    let slide = if hud.corner.is_top() { -TRAVEL } else { TRAVEL };
    let content = if hud.expanded {
        expanded::content(hud).key("expanded")
    } else {
        compact::content(hud).key("compact")
    };
    col()
        .key("card")
        .pin(left, top, right, bottom)
        .radius(RADIUS)
        .fill(BG.alpha(0.91))
        .linear_gradient(
            std::f32::consts::FRAC_PI_2,
            [(0.0, accent.alpha(0.20)), (0.7, accent.alpha(0.0))],
        )
        .border(1.0, Color::WHITE.alpha(0.10))
        .shadow(4.0, 16.0, Color::BLACK.alpha(0.45))
        .motion(RESIZE)
        .transition(Transition::offset(0.0, slide).combined(Transition::opacity()))
        // Clipped inside the card, so that its shadow isn't.
        .child(
            el().key("clip")
                .clip_rounded(RADIUS)
                .child(content.transition(Transition::opacity())),
        )
}
