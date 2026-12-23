//! The launcher's own dark palette. Per-game accents come from the artwork.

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
pub const PANEL: Color = rgb(9, 9, 11);
pub const SURFACE: Color = rgb(17, 17, 20);
pub const ELEVATED: Color = rgb(25, 25, 30);
pub const LINE: Color = rgb(34, 34, 40);
pub const TEXT: Color = rgb(244, 244, 246);
pub const MUTED: Color = rgb(142, 144, 153);
pub const BLUE: Color = rgb(59, 130, 246);
pub const GREEN: Color = rgb(34, 197, 94);

pub const HUGE: TextStyle = TextStyle::new(38.0, 800.0);
pub const TITLE: TextStyle = TextStyle::new(30.0, 700.0);
pub const HEADING: TextStyle = TextStyle::new(20.0, 650.0);
pub const STRONG: TextStyle = TextStyle::new(14.0, 600.0);
pub const BODY: TextStyle = TextStyle::new(14.0, 450.0);
pub const LABEL: TextStyle = TextStyle::new(12.0, 500.0);
