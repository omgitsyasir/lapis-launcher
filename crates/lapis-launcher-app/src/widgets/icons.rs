//! Custom gaming icon enum and backgroundless brand gem helper.

use gpui::{Img, ObjectFit, Pixels, SharedString, Styled, StyledImage, img};
use gpui_kit::component::{Icon, IconNamed};

use crate::assets::BRAND_GEM_PATH;

/// The 16 custom Lapis gaming icons embedded from `assets/icons/`.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LapisIcon {
    ArcadeCompass,
    Cartridge,
    CloudAlert,
    CloudSave,
    CloudSync,
    Discord,
    DownloadBolt,
    EmulatorShield,
    Gamepad,
    Home,
    LapisMono,
    Leaderboard,
    MemoryCard,
    ModChip,
    ServerNode,
    TrophyLocked,
    Trophy,
}

impl IconNamed for LapisIcon {
    fn path(self) -> SharedString {
        match self {
            Self::ArcadeCompass => "icons/arcade-compass.svg",
            Self::Cartridge => "icons/cartridge.svg",
            Self::CloudAlert => "icons/cloud-alert.svg",
            Self::CloudSave => "icons/cloud-save.svg",
            Self::CloudSync => "icons/cloud-sync.svg",
            Self::Discord => "icons/discord.svg",
            Self::DownloadBolt => "icons/download-bolt.svg",
            Self::EmulatorShield => "icons/emulator-shield.svg",
            Self::Gamepad => "icons/gamepad.svg",
            Self::Home => "icons/home.svg",
            Self::LapisMono => "icons/lapis-mono.svg",
            Self::Leaderboard => "icons/leaderboard.svg",
            Self::MemoryCard => "icons/memory-card.svg",
            Self::ModChip => "icons/mod-chip.svg",
            Self::ServerNode => "icons/server-node.svg",
            Self::TrophyLocked => "icons/trophy-locked.svg",
            Self::Trophy => "icons/trophy.svg",
        }
        .into()
    }
}

/// Renders the backgroundless Lapis faceted gem PNG at `size` (preserves full crystal gradient).
pub fn brand_gem(size: impl Into<Pixels>) -> Img {
    let s = size.into();
    img(BRAND_GEM_PATH).w(s).h(s).object_fit(ObjectFit::Contain)
}

/// References any bundled Lucide icon path (for example `icons/pin.svg`) that is not part of
/// the curated [`gpui_kit::component::IconName`] set.
pub fn lucide(path: &'static str) -> Icon {
    Icon::empty().path(path)
}
