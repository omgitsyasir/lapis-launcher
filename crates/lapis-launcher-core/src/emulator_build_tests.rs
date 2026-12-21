use lapis_engine::OverlayBinding;
use lapis_engine::OverlayTextFile;

use super::*;

fn file(path: &str, text: &str) -> OverlayTextFile {
    OverlayTextFile {
        path: path.to_owned(),
        text: text.to_owned(),
    }
}

fn bound(files: Vec<OverlayTextFile>) -> OverlayBinding {
    OverlayBinding {
        extension_id: "emu".to_owned(),
        confirmed: true,
        extra_files: files,
    }
}

fn step(binding: &OverlayBinding, prepare: bool, canonical: &str) -> RefreshStep {
    refresh_step(binding, prepare, canonical, Some("steam"))
}

fn stripped(relink_to: Option<&str>) -> RefreshStep {
    RefreshStep::Strip {
        binding: bound(Vec::new()),
        relink_to: relink_to.map(str::to_owned),
    }
}

#[test]
fn a_prepare_binding_without_files_is_kept() {
    assert_eq!(step(&bound(Vec::new()), true, "local:x"), RefreshStep::Keep);
}

#[test]
fn stale_files_of_a_local_game_relink_it_to_their_app_id_before_they_go() {
    let stale = bound(vec![file("steam_settings/steam_appid.txt", "480\n")]);
    assert_eq!(
        step(&stale, true, "local:my-repack"),
        stripped(Some("steam:480"))
    );
    // A nested settings folder (a game whose library is not at the root) is read too.
    let nested = bound(vec![file("bin/x64/steam_settings/steam_appid.txt", "480")]);
    assert_eq!(
        step(&nested, true, "local:my-repack"),
        stripped(Some("steam:480"))
    );
}

#[test]
fn stale_files_with_the_games_own_app_id_are_just_stripped_once() {
    let stale = bound(vec![file("steam_settings/steam_appid.txt", "480")]);
    assert_eq!(step(&stale, true, "steam:480"), stripped(None));
    assert_eq!(
        step(&bound(Vec::new()), true, "steam:480"),
        RefreshStep::Keep
    );
}

#[test]
fn stale_files_with_another_app_id_are_kept_and_named_as_a_conflict() {
    let stale = bound(vec![file("steam_settings/steam_appid.txt", "480")]);
    assert_eq!(
        step(&stale, true, "steam:220"),
        RefreshStep::Conflict {
            existing: "220".to_owned(),
            files: "480".to_owned()
        }
    );
}

#[test]
fn stale_files_without_a_valid_app_id_or_namespace_are_stripped_as_they_are() {
    let none = bound(vec![file("steam_settings/configs.user.ini", "[user]")]);
    assert_eq!(step(&none, true, "local:x"), stripped(None));
    let junk = bound(vec![file("steam_settings/steam_appid.txt", "abc")]);
    assert_eq!(step(&junk, true, "local:x"), stripped(None));
    let id = bound(vec![file("steam_settings/steam_appid.txt", "480")]);
    assert_eq!(refresh_step(&id, true, "local:x", None), stripped(None));
}

#[test]
fn a_binding_of_a_pack_that_does_not_prepare_is_too_old_whatever_it_holds() {
    let with_id = bound(vec![file("steam_settings/steam_appid.txt", "480\n")]);
    assert_eq!(step(&with_id, false, "local:x"), RefreshStep::TooOld);
    assert_eq!(
        step(&bound(Vec::new()), false, "steam:480"),
        RefreshStep::TooOld
    );
}

#[test]
fn a_prepare_bind_has_no_files_and_names_no_files() {
    let built = prepared("emu", Some("steam"), "steam:480", "480", false);
    let built = built.map_err(|e| e.code);
    assert!(matches!(&built, Ok(b) if b.binding.extra_files.is_empty() && b.relink_to.is_none()));
}

#[test]
fn the_relink_decision_covers_the_four_cases() {
    let steam = "steam";
    assert_eq!(
        relink_decision("local:abc", steam, "480", false),
        RelinkDecision::Relink("steam:480".to_owned())
    );
    assert_eq!(
        relink_decision("steam:480", steam, "480", false),
        RelinkDecision::Keep
    );
    assert_eq!(
        relink_decision("steam:220", steam, "480", false),
        RelinkDecision::Conflict("220".to_owned())
    );
    assert_eq!(
        relink_decision("steam:220", steam, "480", true),
        RelinkDecision::Relink("steam:480".to_owned())
    );
}

#[test]
fn a_foreign_crack_refusal_names_the_files_and_how_to_proceed() {
    let conflicts = vec![
        "Game/SKIDROW.ini".to_owned(),
        "Game/steam_api64.rne".to_owned(),
    ];
    let bind = existing_crack_error(&conflicts, false);
    assert_eq!(bind.code, "emulator.existingCrack");
    assert!(bind.message.contains("SKIDROW.ini"));
    assert!(bind.message.contains("steam_api64.rne"));
    assert!(bind.message.contains("refused"));
    let launch = existing_crack_error(&conflicts, true);
    assert_eq!(launch.code, "emulator.existingCrack");
    assert!(launch.message.contains("unbind"));
    assert!(launch.message.contains("Edit > Emulator"));
}

#[test]
fn a_prepare_bind_names_the_conflict_or_the_relink() {
    let refused = prepared("emu", Some("steam"), "steam:220", "480", false);
    let refused = refused.err();
    assert_eq!(
        refused.as_ref().map(|e| e.code),
        Some("emulator.appIdConflict")
    );
    assert!(
        refused.is_some_and(|e| e.message.contains("steam:220") && e.message.contains("steam:480"))
    );
    let moved = prepared("emu", Some("steam"), "local:abc", "480", false);
    assert_eq!(
        moved.ok().and_then(|b| b.relink_to).as_deref(),
        Some("steam:480")
    );
}
