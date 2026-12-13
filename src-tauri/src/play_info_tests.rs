use lapis_engine::{CanonicalId, GameEntity, MultiplayerMode};

use super::*;

fn game() -> GameEntity {
    GameEntity::new(CanonicalId::steam(1), "Demo")
}

#[test]
fn an_unknown_title_is_neither_blocked_nor_asked_about() {
    let info = play_info(&game());
    assert!(info.overlay_blocked.is_empty());
    assert!(!info.overlay_ask_first);
    assert_eq!(info.suspend_refusal, None);
}

#[test]
fn invasive_drm_blocks_and_other_drm_asks_first() {
    let mut denuvo = game();
    denuvo.metadata.protection.drm = vec!["Denuvo".to_owned()];
    let info = play_info(&denuvo);
    assert_eq!(info.overlay_blocked.len(), 1);
    assert!(!info.overlay_ask_first);

    let mut stub = game();
    stub.metadata.protection.drm = vec!["SteamStub".to_owned()];
    stub.metadata.protection.notice = Some("Needs an account".to_owned());
    let info = play_info(&stub);
    assert!(info.overlay_blocked.is_empty() && info.overlay_ask_first);
    assert_eq!(info.protection_notice.as_deref(), Some("Needs an account"));
}

#[test]
fn kernel_anti_cheat_and_online_only_games_cannot_be_suspended() {
    let mut cheat = game();
    cheat.metadata.protection.anti_cheat = vec!["EasyAntiCheat".to_owned()];
    assert!(play_info(&cheat).suspend_refusal.is_some());

    let mut online = game();
    online.metadata.singleplayer = false;
    online.metadata.multiplayer_modes = vec![MultiplayerMode {
        mode: "Online".to_owned(),
        protocol: None,
        min_players: 2,
        max_players: 4,
        spectators: 0,
        description: None,
    }];
    assert_eq!(
        play_info(&online).suspend_refusal.as_deref(),
        Some("it is multiplayer only")
    );
}
