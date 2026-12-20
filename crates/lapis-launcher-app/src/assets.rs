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
];

/// Combined asset source serving Lapis SVGs first, then `gpui-kit` component icons.
pub struct LapisAssets;

impl AssetSource for LapisAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        if let Some((_, bytes)) = EMBEDDED_ASSETS.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = EMBEDDED_ASSETS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| (*name).into())
            .collect();
        if let Ok(base) = gpui_kit::assets::Assets.list(path) {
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
        assert_eq!(EMBEDDED_ASSETS.len(), 41);
        let source = LapisAssets;
        for (path, _) in EMBEDDED_ASSETS {
            let loaded = source.load(path);
            assert!(loaded.is_ok(), "failed loading {path}");
            let bytes = loaded.unwrap_or(None);
            assert!(bytes.is_some_and(|b| !b.is_empty()), "empty asset {path}");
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
