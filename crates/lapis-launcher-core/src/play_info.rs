//! What the window needs to know before offering an emulator or a suspend: from the game's
//! recorded protection only. The install-folder scan the engine does at launch can still
//! refuse (`overlay.protectedTitle`, `game.suspendUnsupported`); those arrive as errors.

use lapis_engine::{GameEntity, InstallOrigin, ProtectionInfo};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayInfo {
    pub overlay_blocked: Vec<String>,
    /// Something is known about the protection but nothing blocks: the player is asked first.
    pub overlay_ask_first: bool,
    pub protection_notice: Option<String>,
    pub suspend_refusal: Option<String>,
    pub can_uninstall: bool,
    pub can_configure_overlay: bool,
    pub install_origin: InstallOrigin,
}

pub fn play_info(game: &GameEntity) -> PlayInfo {
    let protection = &game.metadata.protection;
    let overlay_blocked = protection.blocking_reasons();
    PlayInfo {
        overlay_ask_first: protection.is_known() && overlay_blocked.is_empty(),
        overlay_blocked,
        protection_notice: protection.notice.clone().filter(|n| !n.trim().is_empty()),
        suspend_refusal: game.suspend_refusal(&ProtectionInfo::default()),
        can_uninstall: game.capabilities.can_uninstall,
        can_configure_overlay: game.capabilities.can_configure_overlay,
        install_origin: game.install_origin,
    }
}

#[cfg(test)]
#[path = "play_info_tests.rs"]
mod tests;
