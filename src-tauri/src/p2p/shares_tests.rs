use std::error::Error;

use super::*;
use crate::p2p::Scratch;

fn names(shares: &[Value]) -> Vec<&str> {
    shares.iter().filter_map(|s| s["name"].as_str()).collect()
}

#[test]
fn upsert_makes_a_share_and_adds_each_friend_once() {
    let mut shares = Vec::new();
    upsert(&mut shares, "t-1", "C:/games/a", "AAA");
    upsert(&mut shares, "t-1", "C:/games/a", "BBB");
    upsert(&mut shares, "t-1", "C:/games/a", "AAA");
    assert_eq!(shares.len(), 1);
    assert_eq!(shares[0]["allow"], json!(["AAA", "BBB"]));
    assert!(shares[0].get("allowAllTrusted").is_none());
}

#[test]
fn upsert_keeps_unknown_entries_and_fields() {
    let mut shares = vec![
        json!({"name": "mine", "path": "D:/x", "allow": ["Z"], "readOnly": true}),
        json!({"name": "t-1", "path": "old", "allow": ["A"], "note": "keep me"}),
    ];
    upsert(&mut shares, "t-1", "new", "B");
    assert_eq!(names(&shares), ["mine", "t-1"]);
    assert_eq!(shares[0]["readOnly"], true);
    assert_eq!(shares[1]["note"], "keep me");
    assert_eq!(
        (shares[1]["path"].as_str(), shares[1]["allow"].clone()),
        (Some("new"), json!(["A", "B"]))
    );
}

#[test]
fn an_emptied_allow_list_removes_the_share() {
    let mut shares = Vec::new();
    upsert(&mut shares, "t-1", "p", "A");
    upsert(&mut shares, "t-1", "p", "B");
    remove_friend(&mut shares, "t-1", "A");
    assert_eq!(shares[0]["allow"], json!(["B"]));
    remove_friend(&mut shares, "t-1", "B");
    assert!(shares.is_empty());
}

#[test]
fn removing_a_friend_everywhere_leaves_other_friends_and_foreign_shares() {
    let mut shares = vec![json!({"name": "all", "path": "p", "allowAllTrusted": true})];
    upsert(&mut shares, "t-1", "p", "A");
    upsert(&mut shares, "t-2", "q", "A");
    upsert(&mut shares, "t-2", "q", "B");
    remove_friend_everywhere(&mut shares, "A");
    assert_eq!(names(&shares), ["all", "t-2"]);
    assert_eq!(shares[1]["allow"], json!(["B"]));
    remove(&mut shares, "t-2");
    assert_eq!(names(&shares), ["all"]);
}

#[test]
fn offers_expire_after_seven_days() {
    let offers = vec![
        ("t-1".to_owned(), "A".to_owned(), 1_000),
        ("t-1".to_owned(), "B".to_owned(), 1_000 + 3_600),
    ];
    assert!(expired(&offers, 1_000 + EXPIRY_SECS - 1).is_empty());
    assert_eq!(
        expired(&offers, 1_000 + EXPIRY_SECS),
        [("t-1".to_owned(), "A".to_owned())]
    );
    assert_eq!(expired(&offers, 1_000 + 3_600 + EXPIRY_SECS).len(), 2);
}

#[test]
fn a_running_or_overlaid_game_is_withdrawn() {
    assert!(must_withdraw(GameState::Running, 0));
    assert!(must_withdraw(GameState::Suspended, 0));
    assert!(must_withdraw(GameState::Installed, 1));
    assert!(!must_withdraw(GameState::Installed, 0));
}

#[test]
fn restoring_needs_no_overlay_no_vanilla_folder_and_the_same_tree() {
    let installed = GameState::Installed;
    assert_eq!(restore_decision(installed, 0, false, || true), Restore::Yes);
    assert_eq!(
        restore_decision(GameState::Running, 0, false, || true),
        Restore::Later
    );
    assert_eq!(
        restore_decision(installed, 2, false, || true),
        Restore::Later
    );
    assert_eq!(
        restore_decision(installed, 0, true, || true),
        Restore::No(CHANGED_MESSAGE)
    );
    assert_eq!(
        restore_decision(installed, 0, false, || false),
        Restore::No(CHANGED_MESSAGE)
    );
}

#[test]
fn the_hash_is_not_computed_when_a_cheaper_check_already_decides() {
    let mut called = false;
    let _ = restore_decision(GameState::Installed, 0, true, || {
        called = true;
        true
    });
    assert!(!called);
}

#[test]
fn the_vanilla_folder_is_found_in_any_case() -> Result<(), Box<dyn Error>> {
    let scratch = Scratch::new()?;
    assert!(!has_vanilla(&scratch.0));
    std::fs::create_dir(scratch.0.join(".LAPIS-VANILLA"))?;
    // The engine's own hash record is not an overlay.
    std::fs::write(scratch.0.join(".LAPIS-VANILLA").join("tree.json"), "{}")?;
    assert!(!has_vanilla(&scratch.0));
    std::fs::write(
        scratch.0.join(".LAPIS-VANILLA").join("overlay-emu.json"),
        "{}",
    )?;
    assert!(has_vanilla(&scratch.0));
    assert!(!has_vanilla(&scratch.0.join("missing")));
    Ok(())
}
