//! The artwork's colours bleeding into the window behind a game, as three soft ellipses.

use rune::{Color, El, el};

use super::widgets::fill;
use crate::art::Palette;
use crate::theme::blue;

/// The preset's artwork strength.
const LEVEL: f32 = 0.62;

pub fn view(p: Palette, width: f32, height: f32) -> El {
    let (first, second) = p.glow();
    let spot = |centre: [f32; 2], radius: [f32; 2], color: Color, strength: f32, end: f32| {
        fill(el()).radial_gradient(
            centre,
            radius,
            [
                (0.0, color.alpha(LEVEL * strength)),
                (end, color.alpha(0.0)),
            ],
        )
    };
    fill(el())
        .child(spot(
            [0.2, 0.0],
            [width * 0.8, height * 0.6],
            first,
            1.0,
            0.7,
        ))
        .child(spot(
            [1.0, 1.0],
            [width * 0.7, height * 0.7],
            second,
            0.9,
            0.7,
        ))
        .child(spot(
            [0.5, 0.0],
            [width * 0.5, height * 0.35],
            first,
            0.5,
            0.8,
        ))
}

/// A faint light in the accent colour from the top left corner, behind every page.
pub fn ambient(width: f32, height: f32) -> El {
    fill(el()).radial_gradient(
        [0.0, 0.0],
        [width * 0.9, height * 0.9],
        [(0.0, blue().alpha(0.11)), (1.0, blue().alpha(0.0))],
    )
}
