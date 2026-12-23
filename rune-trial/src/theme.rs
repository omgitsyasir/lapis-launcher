//! The trial's few colours and type sizes, in one place.

use rune::Color;
use rune::tok::type_;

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

pub const BG: Color = rgb(7, 8, 12);
pub const RAIL: Color = rgb(11, 13, 19);
pub const SURFACE: Color = rgb(20, 23, 32);
pub const TEXT: Color = rgb(238, 240, 247);
pub const MUTED: Color = rgb(146, 153, 172);
pub const ACCENT: Color = rgb(79, 124, 255);
pub const INSTALLED: Color = rgb(52, 211, 153);

pub const DISPLAY: rune::tok::TextStyle = rune::tok::TextStyle::new(40.0, 700.0);
pub const HEADING: rune::tok::TextStyle = rune::tok::TextStyle::new(18.0, 650.0);
pub const BODY: rune::tok::TextStyle = type_::BODY;
pub const LABEL: rune::tok::TextStyle = type_::LABEL;
