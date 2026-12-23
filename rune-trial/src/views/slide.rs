//! One slide of the featured card.

use rune::{El, el};

use super::widgets::*;
use crate::data::Game;

/// The capsule when Steam has a sharp one, else the hero with the game's logo over it.
pub fn view(game: &Game, width: f32, height: f32) -> El {
    if let Some(feature) = &game.art.feature {
        return fill(picture(feature));
    }
    let mut slide = fill(el()).child(fill(picture(&game.art.hero)));
    if let Some((logo, ratio)) = &game.art.logo {
        let w = (width * 0.6).min(height * 0.5 * ratio);
        let h = w / ratio;
        slide = slide.child(
            el().pin(
                Some((width - w) / 2.0),
                Some((height - h) / 2.0),
                None,
                None,
            )
            .size(w, h)
            .pixels_fit(logo, rune::SurfaceFit::Fit),
        );
    }
    slide
}
