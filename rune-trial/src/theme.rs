//! The launcher's own colours, as the settings choose them. Per-game accents come from the artwork.

use std::cell::Cell;

use rune::Color;
use rune::tok::TextStyle;

use crate::logic::prefs::UiPrefs;
use crate::logic::theme::LapisThemePreset;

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

/// A theme's colours.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub bg: Color,
    pub surface: Color,
    pub elevated: Color,
    pub edge: Color,
    pub ink: Color,
    pub muted: Color,
    pub blue: Color,
    pub green: Color,
    pub amber: Color,
    pub red: Color,
    pub light: bool,
}

pub const fn hex(value: u32) -> Color {
    rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

impl Look {
    const fn of(c: [u32; 10], light: bool) -> Look {
        Look {
            bg: hex(c[0]),
            surface: hex(c[1]),
            elevated: hex(c[2]),
            edge: hex(c[3]),
            ink: hex(c[4]),
            muted: hex(c[5]),
            blue: hex(c[6]),
            green: hex(c[7]),
            amber: hex(c[8]),
            red: hex(c[9]),
            light,
        }
    }

    pub const fn preset(preset: LapisThemePreset) -> Look {
        use LapisThemePreset::*;
        #[rustfmt::skip]
        let (colours, light) = match preset {
            LapisOled => ([0x000000, 0x111114, 0x19191e, 0x222228, 0xf4f4f6, 0x8e9099, 0x3b82f6, 0x22c55e, 0xf59e0b, 0xef4444], false),
            LapisNavy => ([0x0d1422, 0x141e31, 0x1b2740, 0x283856, 0xeef3fb, 0x94a3b8, 0x47a6f5, 0x34d399, 0xfbbf24, 0xf87171], false),
            TokyoNight => ([0x1a1b26, 0x202230, 0x282b3d, 0x343850, 0xc0caf5, 0x7f89b0, 0x7aa2f7, 0x9ece6a, 0xe0af68, 0xf7768e], false),
            Catppuccin => ([0x1e1e2e, 0x242538, 0x2e3047, 0x3d405c, 0xcdd6f4, 0x9399b2, 0xcba6f7, 0xa6e3a1, 0xf9e2af, 0xf38ba8], false),
            LapisLight => ([0xf5f7fb, 0xffffff, 0xe7edf5, 0xd0d8e4, 0x0f172a, 0x475569, 0x2563eb, 0x059669, 0xd97706, 0xdc2626], true),
            LapisHighContrast => ([0x000000, 0x121214, 0x242428, 0x8a8a94, 0xffffff, 0xd4d4dc, 0x5eb1ff, 0x4ade80, 0xfde047, 0xff6b6b], false),
        };
        Look::of(colours, light)
    }

    /// The chosen preset with the player's own colours over it.
    pub fn chosen(prefs: &UiPrefs) -> Look {
        let mut look = Look::preset(prefs.preset());
        let own = |at: &mut Color, value: Option<u32>| {
            if let Some(value) = value {
                *at = hex(value);
            }
        };
        own(&mut look.blue, prefs.accent_hex);
        own(&mut look.bg, prefs.custom_background_hex);
        own(&mut look.surface, prefs.custom_surface_hex);
        own(&mut look.ink, prefs.custom_foreground_hex);
        look
    }
}

thread_local! {
    /// Views are built on the window's thread, so each frame reads the theme set before it.
    static LOOK: Cell<Look> = const { Cell::new(Look::preset(LapisThemePreset::LapisOled)) };
}

pub fn wear(look: Look) {
    LOOK.set(look);
}

macro_rules! colours {
    ($($name:ident),*) => {
        $(pub fn $name() -> Color {
            LOOK.get().$name
        })*
    };
}

colours!(
    bg, surface, elevated, edge, ink, muted, blue, green, amber, red
);

/// White on dark themes and black on the light one: for faint fills over any background.
pub fn veil(alpha: f32) -> Color {
    let over = if LOOK.get().light {
        Color::BLACK
    } else {
        Color::WHITE
    };
    over.alpha(alpha)
}

pub const HUGE: TextStyle = TextStyle::new(38.0, 800.0);
pub const TITLE: TextStyle = TextStyle::new(30.0, 700.0);
pub const HEADING: TextStyle = TextStyle::new(20.0, 650.0);
pub const STRONG: TextStyle = TextStyle::new(14.0, 600.0);
pub const BODY: TextStyle = TextStyle::new(14.0, 450.0);
pub const LABEL: TextStyle = TextStyle::new(12.0, 500.0);
