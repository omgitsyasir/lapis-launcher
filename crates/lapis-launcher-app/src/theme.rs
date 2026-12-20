//! Lapis theme presets and pure-Rust dominant-hue artwork accent extraction.

use gpui::{App, Hsla, hsla, px, rgb};
use gpui_kit::component::theme::{Theme, ThemeMode};

/// Available visual theme presets for Lapis Launcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LapisThemePreset {
    /// True deep OLED dark canvas with lapis cobalt/cyan accents.
    #[default]
    LapisOled,
    /// Midnight navy slate inspired by desktop game vaults.
    LapisNavy,
    /// Cool indigo-violet night palette.
    TokyoNight,
    /// Soft mocha pastel dark palette.
    Catppuccin,
    /// Crisp high-contrast daylight palette.
    LapisLight,
    /// Pure black / stark white accessibility-focused dark palette.
    LapisHighContrast,
}

impl LapisThemePreset {
    /// All selectable presets in display order.
    pub const ALL: &'static [LapisThemePreset] = &[
        Self::LapisOled,
        Self::LapisNavy,
        Self::TokyoNight,
        Self::Catppuccin,
        Self::LapisLight,
        Self::LapisHighContrast,
    ];

    /// Human-readable label for settings and command palette.
    pub fn label(self) -> &'static str {
        match self {
            Self::LapisOled => "Lapis OLED",
            Self::LapisNavy => "Lapis Navy",
            Self::TokyoNight => "Tokyo Night",
            Self::Catppuccin => "Catppuccin Mocha",
            Self::LapisLight => "Lapis Light",
            Self::LapisHighContrast => "High Contrast",
        }
    }

    /// Underlying GPUI component mode.
    pub fn mode(self) -> ThemeMode {
        match self {
            Self::LapisLight => ThemeMode::Light,
            _ => ThemeMode::Dark,
        }
    }
}

/// Shared corner rounding density applied through `Theme::radius` tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CornerRadiusPreset {
    /// Tight 4px corners for compact, technical layouts.
    Sharp,
    /// Balanced default corners.
    #[default]
    Default,
    /// Softer 12/18px corners.
    Rounded,
}

impl CornerRadiusPreset {
    /// All presets in display order.
    pub const ALL: &'static [CornerRadiusPreset] = &[Self::Sharp, Self::Default, Self::Rounded];

    /// Preference identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sharp => "sharp",
            Self::Default => "default",
            Self::Rounded => "rounded",
        }
    }

    /// Parse a stored preference value.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "sharp" => Self::Sharp,
            "rounded" => Self::Rounded,
            _ => Self::Default,
        }
    }

    /// Display label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sharp => "Sharp",
            Self::Default => "Default",
            Self::Rounded => "Rounded",
        }
    }

    /// `(theme.radius, theme.radius_lg)` in pixels.
    pub fn tokens(self) -> (f32, f32) {
        match self {
            Self::Sharp => (4.0, 7.0),
            Self::Default => (8.0, 12.0),
            Self::Rounded => (12.0, 18.0),
        }
    }
}

/// Curated accent swatch shown in the Appearance color grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentSwatch {
    pub name: &'static str,
    pub hex: u32,
}

/// Twelve differentiating accent colors inspired by clean obsidian desktop palettes.
pub const ACCENT_SWATCHES: &[AccentSwatch] = &[
    AccentSwatch {
        name: "Lapis Blue",
        hex: 0x3b82f6,
    },
    AccentSwatch {
        name: "Glacier Cyan",
        hex: 0x06b6d4,
    },
    AccentSwatch {
        name: "Royal Violet",
        hex: 0x8b5cf6,
    },
    AccentSwatch {
        name: "Orchid",
        hex: 0xc084fc,
    },
    AccentSwatch {
        name: "Neon Rose",
        hex: 0xec4899,
    },
    AccentSwatch {
        name: "Crimson",
        hex: 0xef4444,
    },
    AccentSwatch {
        name: "Coral",
        hex: 0xf97316,
    },
    AccentSwatch {
        name: "Amber",
        hex: 0xf59e0b,
    },
    AccentSwatch {
        name: "Emerald",
        hex: 0x10b981,
    },
    AccentSwatch {
        name: "Teal",
        hex: 0x14b8a6,
    },
    AccentSwatch {
        name: "Slate",
        hex: 0x64748b,
    },
    AccentSwatch {
        name: "Graphite",
        hex: 0x9ca3af,
    },
];

/// Converts an RGB hex swatch into an HSLA accent color.
pub fn swatch_hsla(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// Computes a vibrant, well-separated HSLA accent for a game without cover art.
pub fn game_accent_color(title: &str, seed: u64) -> Hsla {
    let mut hash = seed ^ 0x9e37_79b9_7f4a_7c15;
    for byte in title.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    let idx = (hash as usize) % 10;
    rgb(ACCENT_SWATCHES[idx].hex).into()
}

/// Applies preset, accent, high-contrast boost, and corner radius density together.
pub fn set_theme_full(
    preset: LapisThemePreset,
    accent_override: Option<Hsla>,
    high_contrast: bool,
    radius: CornerRadiusPreset,
    cx: &mut App,
) {
    Theme::change(preset.mode(), None, cx);
    Theme::update(cx, |theme| {
        apply_preset(theme, preset);
        if let Some(accent) = accent_override {
            apply_accent(theme, accent);
        }
        apply_radius(theme, radius);
        if high_contrast {
            apply_high_contrast(theme);
        }
    });
}

/// Layers optional custom theme profile token colors over the active preset.
pub fn set_custom_tokens(
    cx: &mut App,
    background_hex: Option<u32>,
    surface_hex: Option<u32>,
    foreground_hex: Option<u32>,
) {
    if background_hex.is_none() && surface_hex.is_none() && foreground_hex.is_none() {
        return;
    }
    Theme::update(cx, |theme| {
        if let Some(hex) = background_hex {
            theme.colors.background = rgb(hex).into();
        }
        if let Some(hex) = surface_hex {
            theme.colors.secondary = rgb(hex).into();
        }
        if let Some(hex) = foreground_hex {
            theme.colors.foreground = rgb(hex).into();
        }
    });
}

/// Applies corner radius density tokens.
pub fn apply_radius(theme: &mut Theme, radius: CornerRadiusPreset) {
    let (small, large) = radius.tokens();
    theme.radius = px(small);
    theme.radius_lg = px(large);
}

/// Strengthens borders, muted text, and ring tokens for readability.
pub fn apply_high_contrast(theme: &mut Theme) {
    let fg = theme.colors.foreground;
    let strong_border = fg.opacity(0.55);
    theme.colors.border = strong_border;
    theme.colors.input = strong_border;
    theme.colors.sidebar_border = strong_border;
    theme.colors.title_bar_border = strong_border;
    theme.colors.status_bar_border = strong_border;
    theme.colors.muted_foreground = fg.opacity(0.86);
    theme.colors.tab_foreground = fg.opacity(0.86);
    theme.colors.sidebar_accent = fg.opacity(0.14);
    theme.colors.ring = fg;
    theme.colors.list_active_border = fg;
}

/// Applies crisp surface, hairline border, text, and accent tokens for `preset`.
pub fn apply_preset(theme: &mut Theme, preset: LapisThemePreset) {
    struct Palette {
        bg: u32,
        sidebar: u32,
        surface: u32,
        elevated: u32,
        border: u32,
        fg: u32,
        muted_fg: u32,
        accent: Hsla,
        accent_fg: u32,
        success: u32,
        warning: u32,
        danger: u32,
        info: u32,
    }

    let p = match preset {
        LapisThemePreset::LapisOled => Palette {
            bg: 0x000000,
            sidebar: 0x09090b,
            surface: 0x111114,
            elevated: 0x19191e,
            border: 0x222228,
            fg: 0xf4f4f6,
            muted_fg: 0x8e9099,
            accent: hsla(217.0 / 360.0, 0.91, 0.60, 1.0),
            accent_fg: 0x050811,
            success: 0x22c55e,
            warning: 0xf59e0b,
            danger: 0xef4444,
            info: 0x38bdf8,
        },
        LapisThemePreset::LapisNavy => Palette {
            bg: 0x0d1422,
            sidebar: 0x0a101c,
            surface: 0x141e31,
            elevated: 0x1b2740,
            border: 0x283856,
            fg: 0xeef3fb,
            muted_fg: 0x94a3b8,
            accent: hsla(208.0 / 360.0, 0.90, 0.62, 1.0),
            accent_fg: 0x07111e,
            success: 0x34d399,
            warning: 0xfbbf24,
            danger: 0xf87171,
            info: 0x38bdf8,
        },
        LapisThemePreset::TokyoNight => Palette {
            bg: 0x1a1b26,
            sidebar: 0x16161e,
            surface: 0x202230,
            elevated: 0x282b3d,
            border: 0x343850,
            fg: 0xc0caf5,
            muted_fg: 0x7f89b0,
            accent: hsla(218.0 / 360.0, 0.85, 0.72, 1.0),
            accent_fg: 0x11131d,
            success: 0x9ece6a,
            warning: 0xe0af68,
            danger: 0xf7768e,
            info: 0x7dcfff,
        },
        LapisThemePreset::Catppuccin => Palette {
            bg: 0x1e1e2e,
            sidebar: 0x181825,
            surface: 0x242538,
            elevated: 0x2e3047,
            border: 0x3d405c,
            fg: 0xcdd6f4,
            muted_fg: 0x9399b2,
            accent: hsla(217.0 / 360.0, 0.92, 0.76, 1.0),
            accent_fg: 0x11111b,
            success: 0xa6e3a1,
            warning: 0xf9e2af,
            danger: 0xf38ba8,
            info: 0x89dceb,
        },
        LapisThemePreset::LapisLight => Palette {
            bg: 0xf5f7fb,
            sidebar: 0xedf1f7,
            surface: 0xffffff,
            elevated: 0xe7edf5,
            border: 0xd0d8e4,
            fg: 0x0f172a,
            muted_fg: 0x475569,
            accent: hsla(218.0 / 360.0, 0.82, 0.48, 1.0),
            accent_fg: 0xffffff,
            success: 0x059669,
            warning: 0xd97706,
            danger: 0xdc2626,
            info: 0x0284c7,
        },
        LapisThemePreset::LapisHighContrast => Palette {
            bg: 0x000000,
            sidebar: 0x0b0b0d,
            surface: 0x121214,
            elevated: 0x242428,
            border: 0x8a8a94,
            fg: 0xffffff,
            muted_fg: 0xd4d4dc,
            accent: hsla(50.0 / 360.0, 0.95, 0.55, 1.0),
            accent_fg: 0x000000,
            success: 0x4ade80,
            warning: 0xfde047,
            danger: 0xff6b6b,
            info: 0x67e8f9,
        },
    };

    theme.radius = px(8.0);
    theme.radius_lg = px(12.0);
    theme.colors.background = rgb(p.bg).into();
    theme.colors.foreground = rgb(p.fg).into();
    theme.colors.muted = rgb(p.surface).into();
    theme.colors.muted_foreground = rgb(p.muted_fg).into();
    theme.colors.border = rgb(p.border).into();
    theme.colors.input = rgb(p.border).into();
    theme.colors.sidebar = rgb(p.sidebar).into();
    theme.colors.sidebar_foreground = rgb(p.fg).into();
    theme.colors.sidebar_border = rgb(p.border).into();
    theme.colors.sidebar_accent = rgb(p.elevated).into();
    theme.colors.sidebar_accent_foreground = rgb(p.fg).into();
    theme.colors.title_bar = rgb(p.sidebar).into();
    theme.colors.title_bar_border = rgb(p.border).into();
    theme.colors.status_bar = rgb(p.sidebar).into();
    theme.colors.status_bar_border = rgb(p.border).into();
    theme.colors.popover = rgb(p.surface).into();
    theme.colors.popover_foreground = rgb(p.fg).into();
    theme.colors.overlay = rgb(0x000000).into();
    theme.colors.secondary = rgb(p.surface).into();
    theme.colors.secondary_hover = rgb(p.elevated).into();
    theme.colors.secondary_active = rgb(p.elevated).into();
    theme.colors.secondary_foreground = rgb(p.fg).into();
    theme.colors.list = rgb(p.surface).into();
    theme.colors.list_hover = rgb(p.elevated).into();
    theme.colors.list_active = rgb(p.elevated).into();
    theme.colors.list_active_border = p.accent;
    theme.colors.tab_bar = rgb(p.sidebar).into();
    theme.colors.tab = rgb(p.sidebar).into();
    theme.colors.tab_active = rgb(p.surface).into();
    theme.colors.tab_foreground = rgb(p.muted_fg).into();
    theme.colors.tab_active_foreground = rgb(p.fg).into();
    theme.colors.button = rgb(p.surface).into();
    theme.colors.button_hover = rgb(p.elevated).into();
    theme.colors.button_active = rgb(p.elevated).into();
    theme.colors.button_foreground = rgb(p.fg).into();
    theme.colors.accent = rgb(p.elevated).into();
    theme.colors.accent_foreground = rgb(p.fg).into();
    theme.colors.success = rgb(p.success).into();
    theme.colors.warning = rgb(p.warning).into();
    theme.colors.danger = rgb(p.danger).into();
    theme.colors.info = rgb(p.info).into();
    theme.colors.cyan = rgb(0x22d3ee).into();

    theme.colors.primary_foreground = rgb(p.accent_fg).into();
    apply_accent(theme, p.accent);
}

fn apply_accent(theme: &mut Theme, accent: Hsla) {
    let hover = hsla(accent.h, accent.s, (accent.l + 0.06).min(0.86), 1.0);
    let active = hsla(accent.h, accent.s, (accent.l - 0.06).max(0.24), 1.0);
    theme.colors.primary = accent;
    theme.colors.primary_hover = hover;
    theme.colors.primary_active = active;
    theme.colors.button_primary = accent;
    theme.colors.button_primary_hover = hover;
    theme.colors.button_primary_active = active;
    theme.colors.sidebar_primary = accent;
    theme.colors.progress_bar = accent;
    theme.colors.ring = accent;
    theme.colors.link = hover;
    theme.colors.list_highlight_foreground = hover;
}

/// Extracts a balanced dominant HSLA accent color from raw image bytes.
///
/// Downsamples to `48x48`, skips near-transparent, very dark, very bright, and
/// desaturated pixels, then selects the highest-energy hue bucket (36 bins).
#[allow(dead_code)]
pub fn extract_accent_from_bytes(bytes: &[u8]) -> Option<Hsla> {
    let img = image::load_from_memory(bytes).ok()?;
    let small = img
        .resize_exact(48, 48, image::imageops::FilterType::Triangle)
        .to_rgba8();

    let mut weights = [0.0f64; 36];
    let mut hue_sin = [0.0f64; 36];
    let mut hue_cos = [0.0f64; 36];
    let mut sat_sum = [0.0f64; 36];

    for pixel in small.pixels() {
        let [r, g, b, a] = pixel.0;
        if a < 128 {
            continue;
        }
        let rf = f64::from(r) / 255.0;
        let gf = f64::from(g) / 255.0;
        let bf = f64::from(b) / 255.0;
        let max = rf.max(gf).max(bf);
        let min = rf.min(gf).min(bf);
        let l = (max + min) * 0.5;
        let d = max - min;
        if d < 0.08 || !(0.12..=0.88).contains(&l) {
            continue;
        }
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        if s < 0.22 {
            continue;
        }
        let hue_deg = if (max - rf).abs() < f64::EPSILON {
            60.0 * (((gf - bf) / d).rem_euclid(6.0))
        } else if (max - gf).abs() < f64::EPSILON {
            60.0 * (((bf - rf) / d) + 2.0)
        } else {
            60.0 * (((rf - gf) / d) + 4.0)
        };
        let bin = ((hue_deg / 10.0).floor() as usize).min(35);
        let weight = s * (1.0 - (l - 0.5).abs() * 1.4).max(0.2);
        let rad = hue_deg.to_radians();
        weights[bin] += weight;
        hue_sin[bin] += rad.sin() * weight;
        hue_cos[bin] += rad.cos() * weight;
        sat_sum[bin] += s * weight;
    }

    let (best_bin, best_weight) = weights
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))?;
    if *best_weight <= 0.0 {
        return None;
    }
    let avg_hue = hue_sin[best_bin]
        .atan2(hue_cos[best_bin])
        .to_degrees()
        .rem_euclid(360.0);
    let avg_sat = (sat_sum[best_bin] / best_weight).clamp(0.55, 0.88);
    Some(hsla((avg_hue / 360.0) as f32, avg_sat as f32, 0.62, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgba, RgbaImage};
    use std::io::Cursor;

    fn encode_solid(rgba: [u8; 4]) -> Vec<u8> {
        let img = RgbaImage::from_pixel(64, 64, Rgba(rgba));
        let mut buf = Cursor::new(Vec::new());
        assert!(img.write_to(&mut buf, ImageFormat::Png).is_ok());
        buf.into_inner()
    }

    #[test]
    fn extracts_dominant_blue_hue() {
        let bytes = encode_solid([35, 110, 235, 255]);
        let color = extract_accent_from_bytes(&bytes);
        assert!(color.is_some());
        if let Some(c) = color {
            let deg = c.h * 360.0;
            assert!((200.0..=235.0).contains(&deg), "unexpected hue {deg}");
        }
    }

    #[test]
    fn ignores_pure_grayscale_images() {
        let bytes = encode_solid([90, 90, 90, 255]);
        assert!(extract_accent_from_bytes(&bytes).is_none());
    }

    #[test]
    fn invalid_bytes_return_none() {
        assert!(extract_accent_from_bytes(b"not an image").is_none());
    }
}
