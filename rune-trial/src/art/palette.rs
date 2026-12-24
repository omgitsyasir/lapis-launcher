//! The vivid colour read out of a cover, used to theme everything about that game.

use rune::Color;

use crate::theme::{one_accent, rgb};

#[derive(Clone, Copy)]
pub struct Palette {
    a: [u8; 3],
    /// The next strongest hue, for the glow.
    b: [u8; 3],
}

impl Palette {
    /// The strongest hue, weighted by how saturated and bright their pixels are.
    pub fn from_rgba(rgba: &[u8]) -> Palette {
        let mut bins = [(0.0_f32, [0.0_f32; 3]); 24];
        for px in rgba.as_chunks::<4>().0.iter().step_by(17) {
            let c = [f32::from(px[0]), f32::from(px[1]), f32::from(px[2])];
            let max = c[0].max(c[1]).max(c[2]);
            let delta = max - c[0].min(c[1]).min(c[2]);
            if delta < 24.0 {
                continue;
            }
            let hue = if max == c[0] {
                ((c[1] - c[2]) / delta).rem_euclid(6.0)
            } else if max == c[1] {
                (c[2] - c[0]) / delta + 2.0
            } else {
                (c[0] - c[1]) / delta + 4.0
            };
            let weight = (delta / max).powi(2) * (max / 255.0).powi(2);
            let bin = &mut bins[(hue * 4.0) as usize % 24];
            bin.0 += weight;
            for (sum, channel) in bin.1.iter_mut().zip(c) {
                *sum += channel * weight;
            }
        }
        let best = (0..24)
            .max_by(|&x, &y| bins[x].0.total_cmp(&bins[y].0))
            .filter(|&i| bins[i].0 > 0.0);
        let colour = |i: usize| {
            let mean = bins[i].1.map(|v| v / bins[i].0);
            let max = mean[0].max(mean[1]).max(mean[2]).max(1.0);
            // Lift to a readable accent without washing the hue out.
            mean.map(|v| (v * 235.0 / max) as u8)
        };
        let a = best.map_or([79, 124, 255], colour);
        // A second hue well away from the first, or a turn of the first.
        let b = best
            .and_then(|first| {
                (0..24)
                    .filter(|&i| (i + 24 - first) % 24 > 3 && (first + 24 - i) % 24 > 3)
                    .max_by(|&x, &y| bins[x].0.total_cmp(&bins[y].0))
            })
            .filter(|&i| bins[i].0 > 0.0)
            .map_or([a[2], a[0], a[1]], colour);
        Palette { a, b }
    }

    /// The two hues at the launcher's glow lightness.
    pub fn glow(&self) -> (Color, Color) {
        let dim = |c: [u8; 3]| {
            let [r, g, b] = c.map(|v| (f32::from(v) * 0.62) as u8);
            rgb(r, g, b)
        };
        (
            dim(self.accent_bytes()),
            dim(one_accent().unwrap_or(self.b)),
        )
    }

    /// The game's colour, or the player's own accent for every game.
    pub fn accent_bytes(&self) -> [u8; 3] {
        one_accent().unwrap_or(self.a)
    }

    pub fn accent(&self) -> Color {
        let [r, g, b] = self.accent_bytes();
        rgb(r, g, b)
    }

    /// Text that stays readable on top of the accent.
    pub fn on_accent(&self) -> Color {
        let [r, g, b] = self.accent_bytes().map(f32::from);
        if 0.299 * r + 0.587 * g + 0.114 * b > 140.0 {
            rgb(10, 10, 16)
        } else {
            rgb(255, 255, 255)
        }
    }
}
