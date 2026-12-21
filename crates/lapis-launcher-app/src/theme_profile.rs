//! Serializable custom theme profiles (community theme packs) with import/export helpers.

use serde::{Deserialize, Serialize};

use crate::theme::{CornerRadiusPreset, LapisThemePreset};

/// Current schema identifier for exported theme profile packs.
pub const THEME_PACK_SCHEMA: &str = "lapis-theme-pack-v1";

/// User-editable theme profile layered on top of a built-in preset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeProfile {
    pub name: String,
    /// Base preset preference id (`lapis-oled`, `lapis-navy`, `tokyo-night`, `catppuccin`,
    /// `lapis-light`, `lapis-high-contrast`).
    pub base_preset: String,
    pub accent_hex: Option<u32>,
    /// Optional custom token overrides (`RRGGBB`).
    pub background_hex: Option<u32>,
    pub surface_hex: Option<u32>,
    pub foreground_hex: Option<u32>,
    /// Corner radius preset id (`sharp` / `default` / `rounded`).
    pub radius: String,
    pub high_contrast: bool,
    pub compact_mode: bool,
    pub ambient_background: bool,
}

impl Default for ThemeProfile {
    fn default() -> Self {
        Self {
            name: "Custom Theme".to_owned(),
            base_preset: "lapis-oled".to_owned(),
            accent_hex: None,
            background_hex: None,
            surface_hex: None,
            foreground_hex: None,
            radius: "default".to_owned(),
            high_contrast: false,
            compact_mode: false,
            ambient_background: false,
        }
    }
}

impl ThemeProfile {
    /// Resolves the base preset preference id.
    pub fn preset(&self) -> LapisThemePreset {
        match self.base_preset.as_str() {
            "lapis-oled" => LapisThemePreset::LapisOled,
            "lapis-navy" => LapisThemePreset::LapisNavy,
            "tokyo-night" => LapisThemePreset::TokyoNight,
            "catppuccin" => LapisThemePreset::Catppuccin,
            "lapis-light" => LapisThemePreset::LapisLight,
            "lapis-high-contrast" => LapisThemePreset::LapisHighContrast,
            _ => LapisThemePreset::LapisOled,
        }
    }

    /// Preference id for a built-in preset.
    pub fn preset_id(preset: LapisThemePreset) -> &'static str {
        match preset {
            LapisThemePreset::LapisOled => "lapis-oled",
            LapisThemePreset::LapisNavy => "lapis-navy",
            LapisThemePreset::TokyoNight => "tokyo-night",
            LapisThemePreset::Catppuccin => "catppuccin",
            LapisThemePreset::LapisLight => "lapis-light",
            LapisThemePreset::LapisHighContrast => "lapis-high-contrast",
        }
    }

    /// Resolves the corner radius preset id.
    pub fn radius_preset(&self) -> CornerRadiusPreset {
        CornerRadiusPreset::from_pref(&self.radius)
    }

    /// Clamps and sanitizes user-controlled strings before storing.
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().chars().take(48).collect();
        if self.name.is_empty() {
            self.name = "Custom Theme".to_owned();
        }
        self.base_preset = Self::preset_id(self.preset()).to_owned();
        self.radius = self.radius_preset().as_str().to_owned();
        self.accent_hex = self.accent_hex.map(|h| h & 0x00ff_ffff);
        self.background_hex = self.background_hex.map(|h| h & 0x00ff_ffff);
        self.surface_hex = self.surface_hex.map(|h| h & 0x00ff_ffff);
        self.foreground_hex = self.foreground_hex.map(|h| h & 0x00ff_ffff);
        self
    }
}

/// Exported theme pack file (one or more profiles).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemePack {
    pub schema: String,
    pub profiles: Vec<ThemeProfile>,
}

/// Builds a versioned theme pack for a single profile.
pub fn export_pack(profile: &ThemeProfile) -> String {
    let pack = ThemePack {
        schema: THEME_PACK_SCHEMA.to_owned(),
        profiles: vec![profile.clone().normalized()],
    };
    serde_json::to_string_pretty(&pack).unwrap_or_else(|_| "{}".to_owned())
}

/// Parses a theme pack file, or a bare profile object / array of profiles.
pub fn import_pack(raw: &str) -> Result<Vec<ThemeProfile>, String> {
    if let Ok(pack) = serde_json::from_str::<ThemePack>(raw) {
        if pack.schema != THEME_PACK_SCHEMA {
            return Err(format!(
                "Unsupported theme pack schema `{}` (expected `{THEME_PACK_SCHEMA}`).",
                pack.schema
            ));
        }
        if pack.profiles.is_empty() {
            return Err("Theme pack contains no profiles.".to_owned());
        }
        return Ok(pack
            .profiles
            .into_iter()
            .take(32)
            .map(ThemeProfile::normalized)
            .collect());
    }
    if let Ok(list) = serde_json::from_str::<Vec<ThemeProfile>>(raw) {
        if list.is_empty() {
            return Err("Theme file contains no profiles.".to_owned());
        }
        return Ok(list
            .into_iter()
            .take(32)
            .map(ThemeProfile::normalized)
            .collect());
    }
    if let Ok(single) = serde_json::from_str::<ThemeProfile>(raw) {
        return Ok(vec![single.normalized()]);
    }
    Err(
        "Could not parse theme JSON. Expected a lapis-theme-pack-v1 file or theme profile object."
            .to_owned(),
    )
}

/// Parses a `RRGGBB` / `#RRGGBB` hex color string into an RGB integer.
pub fn parse_hex_color(raw: &str) -> Option<u32> {
    let trimmed = raw.trim().trim_start_matches('#');
    if trimmed.len() != 6 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(trimmed, 16).ok()
}

/// Formats an RGB integer as `#rrggbb` for text inputs.
pub fn format_hex_color(hex: u32) -> String {
    format!("#{:06x}", hex & 0x00ff_ffff)
}

/// Formats an [Hsla] color as #rrggbb for text inputs.
pub fn hex_from_hsla(color: gpui::Hsla) -> String {
    let rgba = gpui::Rgba::from(color);
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    format!(
        "#{:02x}{:02x}{:02x}",
        channel(rgba.r),
        channel(rgba.g),
        channel(rgba.b)
    )
}

/// Inserts or replaces a profile by name, returning the stored normalized profile.
pub fn upsert_profile(list: &mut Vec<ThemeProfile>, profile: ThemeProfile) -> ThemeProfile {
    let profile = profile.normalized();
    if let Some(existing) = list.iter_mut().find(|p| p.name == profile.name) {
        *existing = profile.clone();
    } else {
        list.push(profile.clone());
    }
    profile
}

/// Removes a saved profile by name.
pub fn remove_profile(list: &mut Vec<ThemeProfile>, name: &str) {
    list.retain(|p| p.name != name);
}

#[cfg(test)]
#[path = "theme_profile_tests.rs"]
mod tests;
