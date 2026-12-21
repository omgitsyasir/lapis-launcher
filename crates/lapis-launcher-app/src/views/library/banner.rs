//! Steam banner row customization: density, badge visibility, capsule art, hover behaviour.

use std::path::{Path, PathBuf};

use lapis_domain::{ArtworkKind, EffectiveDetails, GameEntity};

use super::filter::resolve_artwork_path;

/// Vertical density for Steam-style banner rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BannerDensity {
    Compact,
    #[default]
    Normal,
    Tall,
}

impl BannerDensity {
    /// All densities in selector order.
    pub const ALL: &'static [BannerDensity] = &[Self::Compact, Self::Normal, Self::Tall];

    /// Short label for the density control.
    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Normal => "Normal",
            Self::Tall => "Tall",
        }
    }

    /// Stable preference key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Normal => "normal",
            Self::Tall => "tall",
        }
    }

    /// Parses a stored key, falling back to normal density.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "compact" => Self::Compact,
            "tall" => Self::Tall,
            _ => Self::Normal,
        }
    }

    /// Base `(width, height)` of the landscape capsule before library scaling.
    pub fn base_size(self) -> (f32, f32) {
        match self {
            Self::Compact => (236.0, 102.0),
            Self::Normal => (320.0, 150.0),
            Self::Tall => (392.0, 210.0),
        }
    }
}

/// Which local artwork kind is preferred for the banner capsule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BannerArt {
    #[default]
    Header,
    Hero,
    Poster,
}

impl BannerArt {
    /// All art choices in selector order.
    pub const ALL: &'static [BannerArt] = &[Self::Header, Self::Hero, Self::Poster];

    /// Short label for the art control.
    pub fn label(self) -> &'static str {
        match self {
            Self::Header => "Capsule",
            Self::Hero => "Hero",
            Self::Poster => "Poster",
        }
    }

    /// Stable preference key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Header => "header",
            Self::Hero => "hero",
            Self::Poster => "poster",
        }
    }

    /// Parses a stored key, falling back to header capsules.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "hero" => Self::Hero,
            "poster" => Self::Poster,
            _ => Self::Header,
        }
    }

    /// Artwork lookup order starting with the chosen kind, falling back to the others.
    pub fn kinds(self) -> &'static [ArtworkKind] {
        match self {
            Self::Header => &[ArtworkKind::Header, ArtworkKind::Hero, ArtworkKind::Poster],
            Self::Hero => &[ArtworkKind::Hero, ArtworkKind::Header, ArtworkKind::Poster],
            Self::Poster => &[ArtworkKind::Poster, ArtworkKind::Header, ArtworkKind::Hero],
        }
    }
}

/// Hover effect applied to Steam-style banner rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BannerHover {
    #[default]
    Lift,
    Expand,
    None,
}

impl BannerHover {
    /// All hover modes in selector order.
    pub const ALL: &'static [BannerHover] = &[Self::Lift, Self::Expand, Self::None];

    /// Short label for the hover control.
    pub fn label(self) -> &'static str {
        match self {
            Self::Lift => "Highlight",
            Self::Expand => "Expand art",
            Self::None => "Off",
        }
    }

    /// Stable preference key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lift => "lift",
            Self::Expand => "expand",
            Self::None => "none",
        }
    }

    /// Parses a stored key, falling back to highlight.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "expand" => Self::Expand,
            "none" => Self::None,
            _ => Self::Lift,
        }
    }
}

/// Snapshot of all Steam banner customization preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BannerConfig {
    pub density: BannerDensity,
    pub show_badges: bool,
    pub art: BannerArt,
    pub hover: BannerHover,
}

impl Default for BannerConfig {
    fn default() -> Self {
        Self {
            density: BannerDensity::Normal,
            show_badges: true,
            art: BannerArt::Header,
            hover: BannerHover::Lift,
        }
    }
}

impl BannerConfig {
    /// Scaled capsule width for `scale` (`0.65..=1.60`).
    pub fn width(self, scale: f32) -> f32 {
        let (width, _) = self.density.base_size();
        (width * scale).max(180.0)
    }

    /// Scaled row minimum height for `scale`.
    pub fn height(self, scale: f32) -> f32 {
        let (_, height) = self.density.base_size();
        (height * scale).max(88.0)
    }
}

/// Resolves the best local banner image for `game` using the configured art preference.
pub fn resolve_banner_art(
    game: &GameEntity,
    media_root: Option<&Path>,
    art: BannerArt,
) -> Option<PathBuf> {
    resolve_artwork_path(game, media_root, art.kinds())
}

/// Resolves a game's title logo asset (transparent logo artwork) when present locally.
pub fn resolve_logo_path(game: &GameEntity, media_root: Option<&Path>) -> Option<PathBuf> {
    let logo = EffectiveDetails::of(game).logo?;
    let rel = logo.local_path?;
    if rel.trim().is_empty() {
        return None;
    }
    let candidate = Path::new(&rel);
    let full = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else if let Some(root) = media_root {
        root.join(candidate)
    } else {
        candidate.to_path_buf()
    };
    full.is_file().then_some(full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_preferences_round_trip() {
        for density in BannerDensity::ALL {
            assert_eq!(BannerDensity::from_pref(density.as_str()), *density);
        }
        for art in BannerArt::ALL {
            assert_eq!(BannerArt::from_pref(art.as_str()), *art);
        }
        for hover in BannerHover::ALL {
            assert_eq!(BannerHover::from_pref(hover.as_str()), *hover);
        }
        assert_eq!(BannerDensity::from_pref("?"), BannerDensity::Normal);
        assert_eq!(BannerArt::from_pref("?"), BannerArt::Header);
        assert_eq!(BannerHover::from_pref("?"), BannerHover::Lift);
    }

    #[test]
    fn density_sizes_scale_and_art_fallback_chain() {
        let config = BannerConfig::default();
        assert!(config.width(1.0) > config.height(1.0));
        assert!(BannerDensity::Tall.base_size().1 > BannerDensity::Compact.base_size().1);
        assert_eq!(
            BannerArt::Poster.kinds().first().copied(),
            Some(ArtworkKind::Poster)
        );
        assert_eq!(BannerArt::Hero.kinds().len(), 3);
    }
}
