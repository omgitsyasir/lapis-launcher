use lapis_engine::{FriendSettingsInput, InviteDto, OpenInviteDto};
use serde_json::json;

#[test]
fn invites_cross_the_wire_in_camel_case_with_epoch_ms() {
    let open = OpenInviteDto {
        invite_id: "i".to_owned(),
        created_at_ms: 1,
        expires_at_ms: 2,
    };
    assert_eq!(
        serde_json::to_value(open).ok(),
        Some(json!({"inviteId": "i", "createdAtMs": 1, "expiresAtMs": 2}))
    );
}

#[test]
fn a_made_invite_keeps_its_secret_out_of_debug_output() {
    let invite = InviteDto {
        invite_id: "i".to_owned(),
        payload: "SECRET-P".to_owned(),
        text: "SECRET-T".to_owned(),
        expires_at_ms: 2,
    };
    assert!(!format!("{invite:?}").contains("SECRET"));
}

#[test]
fn a_left_out_friend_setting_keeps_its_value() {
    let input: Option<FriendSettingsInput> = serde_json::from_value(json!({})).ok();
    assert_eq!(input.and_then(|i| i.toasts_in_game), None);
}
