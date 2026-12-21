//! Embedded Lapis brand mark, custom gaming icons, and fallback to `gpui-kit` icons.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Brand logo asset paths (backgroundless faceted lapis gem).
pub const BRAND_GEM_PATH: &str = "brand/lapis-gem.png";
pub const BRAND_GEM_SVG_PATH: &str = "brand/lapis-gem.svg";

const EMBEDDED_ASSETS: &[(&str, &[u8])] = &[
    (
        BRAND_GEM_PATH,
        include_bytes!("../assets/brand/lapis-gem.png"),
    ),
    (
        BRAND_GEM_SVG_PATH,
        include_bytes!("../assets/brand/lapis-gem.svg"),
    ),
    (
        "icons/arcade-compass.svg",
        include_bytes!("../assets/icons/arcade-compass.svg"),
    ),
    (
        "icons/cartridge.svg",
        include_bytes!("../assets/icons/cartridge.svg"),
    ),
    (
        "icons/cloud-alert.svg",
        include_bytes!("../assets/icons/cloud-alert.svg"),
    ),
    (
        "icons/cloud-save.svg",
        include_bytes!("../assets/icons/cloud-save.svg"),
    ),
    (
        "icons/cloud-sync.svg",
        include_bytes!("../assets/icons/cloud-sync.svg"),
    ),
    (
        "icons/discord.svg",
        include_bytes!("../assets/icons/discord.svg"),
    ),
    (
        "icons/download-bolt.svg",
        include_bytes!("../assets/icons/download-bolt.svg"),
    ),
    (
        "icons/emulator-shield.svg",
        include_bytes!("../assets/icons/emulator-shield.svg"),
    ),
    (
        "icons/gamepad.svg",
        include_bytes!("../assets/icons/gamepad.svg"),
    ),
    ("icons/home.svg", include_bytes!("../assets/icons/home.svg")),
    (
        "icons/lapis-mono.svg",
        include_bytes!("../assets/icons/lapis-mono.svg"),
    ),
    (
        "icons/leaderboard.svg",
        include_bytes!("../assets/icons/leaderboard.svg"),
    ),
    (
        "icons/memory-card.svg",
        include_bytes!("../assets/icons/memory-card.svg"),
    ),
    (
        "icons/mod-chip.svg",
        include_bytes!("../assets/icons/mod-chip.svg"),
    ),
    (
        "icons/server-node.svg",
        include_bytes!("../assets/icons/server-node.svg"),
    ),
    (
        "icons/trophy-locked.svg",
        include_bytes!("../assets/icons/trophy-locked.svg"),
    ),
    (
        "icons/trophy.svg",
        include_bytes!("../assets/icons/trophy.svg"),
    ),
    (
        "icons/brand-steam.svg",
        include_bytes!("../assets/icons/brand-steam.svg"),
    ),
    (
        "icons/brand-steamdb.svg",
        include_bytes!("../assets/icons/brand-steamdb.svg"),
    ),
    (
        "icons/brand-steamdeck.svg",
        include_bytes!("../assets/icons/brand-steamdeck.svg"),
    ),
    (
        "icons/os-windows.svg",
        include_bytes!("../assets/icons/os-windows.svg"),
    ),
    (
        "icons/os-linux.svg",
        include_bytes!("../assets/icons/os-linux.svg"),
    ),
    (
        "icons/os-apple.svg",
        include_bytes!("../assets/icons/os-apple.svg"),
    ),
    (
        "icons/compat-wrench.svg",
        include_bytes!("../assets/icons/compat-wrench.svg"),
    ),
    (
        "icons/badge-verified.svg",
        include_bytes!("../assets/icons/badge-verified.svg"),
    ),
    (
        "icons/badge-warning.svg",
        include_bytes!("../assets/icons/badge-warning.svg"),
    ),
    (
        "icons/badge-ban.svg",
        include_bytes!("../assets/icons/badge-ban.svg"),
    ),
    (
        "icons/globe.svg",
        include_bytes!("../assets/icons/globe.svg"),
    ),
    (
        "icons/git-branch.svg",
        include_bytes!("../assets/icons/git-branch.svg"),
    ),
    (
        "icons/package.svg",
        include_bytes!("../assets/icons/package.svg"),
    ),
    (
        "icons/calendar.svg",
        include_bytes!("../assets/icons/calendar.svg"),
    ),
    (
        "icons/folder.svg",
        include_bytes!("../assets/icons/folder.svg"),
    ),
    (
        "icons/hard-drive.svg",
        include_bytes!("../assets/icons/hard-drive.svg"),
    ),
    ("icons/cpu.svg", include_bytes!("../assets/icons/cpu.svg")),
    (
        "icons/monitor.svg",
        include_bytes!("../assets/icons/monitor.svg"),
    ),
    (
        "icons/file-text.svg",
        include_bytes!("../assets/icons/file-text.svg"),
    ),
    ("icons/lock.svg", include_bytes!("../assets/icons/lock.svg")),
    (
        "icons/external-link.svg",
        include_bytes!("../assets/icons/external-link.svg"),
    ),
    (
        "icons/terminal.svg",
        include_bytes!("../assets/icons/terminal.svg"),
    ),
    (
        "icons/shield-alert.svg",
        include_bytes!("../assets/icons/shield-alert.svg"),
    ),
    (
        "icons/brand-google.svg",
        include_bytes!("../assets/icons/brand-google.svg"),
    ),
    (
        "icons/brand-s3.svg",
        include_bytes!("../assets/icons/brand-s3.svg"),
    ),
    (
        "icons/genre-action.svg",
        include_bytes!("../assets/icons/genre-action.svg"),
    ),
    (
        "icons/genre-adventure.svg",
        include_bytes!("../assets/icons/genre-adventure.svg"),
    ),
    (
        "icons/genre-rpg.svg",
        include_bytes!("../assets/icons/genre-rpg.svg"),
    ),
    (
        "icons/genre-strategy.svg",
        include_bytes!("../assets/icons/genre-strategy.svg"),
    ),
    (
        "icons/genre-simulation.svg",
        include_bytes!("../assets/icons/genre-simulation.svg"),
    ),
    (
        "icons/genre-shooter.svg",
        include_bytes!("../assets/icons/genre-shooter.svg"),
    ),
    (
        "icons/genre-horror.svg",
        include_bytes!("../assets/icons/genre-horror.svg"),
    ),
    (
        "icons/genre-puzzle.svg",
        include_bytes!("../assets/icons/genre-puzzle.svg"),
    ),
    (
        "icons/genre-racing.svg",
        include_bytes!("../assets/icons/genre-racing.svg"),
    ),
    (
        "icons/genre-sports.svg",
        include_bytes!("../assets/icons/genre-sports.svg"),
    ),
    (
        "icons/genre-platformer.svg",
        include_bytes!("../assets/icons/genre-platformer.svg"),
    ),
    (
        "icons/genre-roguelike.svg",
        include_bytes!("../assets/icons/genre-roguelike.svg"),
    ),
    (
        "icons/genre-sandbox.svg",
        include_bytes!("../assets/icons/genre-sandbox.svg"),
    ),
    (
        "icons/genre-survival.svg",
        include_bytes!("../assets/icons/genre-survival.svg"),
    ),
    (
        "icons/genre-stealth.svg",
        include_bytes!("../assets/icons/genre-stealth.svg"),
    ),
    (
        "icons/genre-rhythm.svg",
        include_bytes!("../assets/icons/genre-rhythm.svg"),
    ),
    (
        "icons/genre-card.svg",
        include_bytes!("../assets/icons/genre-card.svg"),
    ),
    (
        "icons/genre-fighting.svg",
        include_bytes!("../assets/icons/genre-fighting.svg"),
    ),
    (
        "icons/genre-vn.svg",
        include_bytes!("../assets/icons/genre-vn.svg"),
    ),
];

/// Maps a Steam genre name to a bundled SVG icon path.
pub fn genre_icon_path(genre: &str) -> &'static str {
    let g = genre.to_ascii_lowercase();
    if g.contains("action") {
        "icons/genre-action.svg"
    } else if g.contains("adventure") {
        "icons/genre-adventure.svg"
    } else if g.contains("rpg") || g.contains("role") {
        "icons/genre-rpg.svg"
    } else if g.contains("strategy") || g.contains("tactic") {
        "icons/genre-strategy.svg"
    } else if g.contains("simulat") {
        "icons/genre-simulation.svg"
    } else if g.contains("shoot") || g.contains("fps") {
        "icons/genre-shooter.svg"
    } else if g.contains("horror") {
        "icons/genre-horror.svg"
    } else if g.contains("puzzle") {
        "icons/genre-puzzle.svg"
    } else if g.contains("rac") {
        "icons/genre-racing.svg"
    } else if g.contains("sport") {
        "icons/genre-sports.svg"
    } else if g.contains("platform") {
        "icons/genre-platformer.svg"
    } else if g.contains("rogue") {
        "icons/genre-roguelike.svg"
    } else if g.contains("sandbox") || g.contains("casual") {
        "icons/genre-sandbox.svg"
    } else if g.contains("surviv") {
        "icons/genre-survival.svg"
    } else if g.contains("stealth") {
        "icons/genre-stealth.svg"
    } else if g.contains("rhythm") || g.contains("music") {
        "icons/genre-rhythm.svg"
    } else if g.contains("card") || g.contains("deck") {
        "icons/genre-card.svg"
    } else if g.contains("fight") {
        "icons/genre-fighting.svg"
    } else if g.contains("visual novel") {
        "icons/genre-vn.svg"
    } else if g.contains("indie") {
        "icons/arcade-compass.svg"
    } else {
        "icons/gamepad.svg"
    }
}

/// Combined asset source serving Lapis SVGs first, then the full Lucide catalog bundled by
/// `gpui-kit` (`AllAssets`). Using the full catalog keeps every `lucide("icons/…")` path
/// resolvable instead of silently dropping icons outside the small default subset.
pub struct LapisAssets;

impl AssetSource for LapisAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        if let Some((_, bytes)) = EMBEDDED_ASSETS.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = EMBEDDED_ASSETS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| (*name).into())
            .collect();
        if let Ok(base) = gpui_kit::assets::AllAssets.list(path) {
            out.extend(base);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_brand_and_all_16_icons() {
        assert_eq!(EMBEDDED_ASSETS.len(), 63);
        let source = LapisAssets;
        for (path, _) in EMBEDDED_ASSETS {
            let loaded = source.load(path);
            assert!(loaded.is_ok(), "failed loading {path}");
            let bytes = loaded.unwrap_or(None);
            assert!(bytes.is_some_and(|b| !b.is_empty()), "empty asset {path}");
        }
    }

    #[test]
    fn full_lucide_catalog_fallback_loads_ui_icons() {
        let source = LapisAssets;
        for path in [
            "icons/download.svg",
            "icons/info.svg",
            "icons/pin.svg",
            "icons/image.svg",
            "icons/trash.svg",
        ] {
            let loaded = source.load(path);
            assert!(loaded.is_ok(), "failed loading {path}");
            assert!(
                loaded.unwrap_or(None).is_some_and(|b| !b.is_empty()),
                "missing fallback icon {path}"
            );
        }
    }

    #[test]
    fn list_includes_brand_and_icons() {
        let source = LapisAssets;
        let listed = source.list("brand/").unwrap_or_default();
        assert!(listed.iter().any(|p| p.as_ref() == BRAND_GEM_PATH));
        let icons = source.list("icons/").unwrap_or_default();
        assert!(icons.iter().any(|p| p.as_ref() == "icons/gamepad.svg"));
    }
}
