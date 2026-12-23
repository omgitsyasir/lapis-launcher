//! The launcher's black palette and type, copied from the Rune trial beside this crate.

use rune::Color;
use rune::tok::TextStyle;

/// Rune colours are linear; this is a `const` approximation of the sRGB decode.
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    const fn linear(c: u8) -> f32 {
        let x = c as f32 / 255.0;
        x * x * (0.8 + 0.2 * x)
    }
    Color {
        r: linear(r),
        g: linear(g),
        b: linear(b),
        a: 1.0,
    }
}

pub const BG: Color = rgb(0, 0, 0);
pub const TEXT: Color = rgb(244, 244, 246);
pub const MUTED: Color = rgb(160, 162, 171);

/// Digits of one width, so a ticking number doesn't shift what is beside it.
const TABULAR: &str = "'tnum' 1";

pub const CLOCK: TextStyle = TextStyle::new(14.0, 650.0).features(TABULAR);
pub const PLAYTIME: TextStyle = TextStyle::new(24.0, 700.0).features(TABULAR);
pub const TITLE: TextStyle = TextStyle::new(14.0, 650.0);
pub const VALUE: TextStyle = TextStyle::new(12.0, 600.0).features(TABULAR);
pub const LABEL: TextStyle = TextStyle::new(11.0, 550.0);
