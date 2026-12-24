//! Theme choices as the settings file stores them.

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
}
