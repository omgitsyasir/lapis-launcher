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

#[test]
fn a_prepare_binding_without_files_is_kept() {
    assert_eq!(refresh_step(&bound(Vec::new()), true), RefreshStep::Keep);
}

#[test]
fn a_prepare_binding_with_stale_files_is_stripped_once() {
    let stale = bound(vec![file("steam_settings/steam_appid.txt", "480")]);
    let RefreshStep::Strip(stripped) = refresh_step(&stale, true) else {
        panic!("expected Strip");
    };
    assert_eq!(stripped.extension_id, "emu");
    assert!(stripped.confirmed && stripped.extra_files.is_empty());
    assert_eq!(refresh_step(&stripped, true), RefreshStep::Keep);
}

#[test]
fn a_legacy_binding_is_rebuilt_from_its_app_id_or_kept() {
    let with_id = bound(vec![file("steam_settings/steam_appid.txt", "480\n")]);
    assert_eq!(
        refresh_step(&with_id, false),
        RefreshStep::Rebuild("480".to_owned())
    );
    assert_eq!(refresh_step(&bound(Vec::new()), false), RefreshStep::Keep);
}

#[test]
fn a_prepare_bind_has_no_files_and_checks_the_app_id() {
    let built = prepared("emu", Some("steam"), "steam:480", "480", false);
    let built = built.map_err(|e| e.code);
    assert!(matches!(&built, Ok(b) if b.binding.extra_files.is_empty() && b.relink_to.is_none()));
    let invalid = prepared("emu", Some("steam"), "steam:480", "12ab", false);
    assert_eq!(invalid.err().map(|e| e.code), Some("emulator.invalidAppId"));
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
