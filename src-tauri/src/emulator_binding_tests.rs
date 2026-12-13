use chrono::{DateTime, Utc};

use super::*;

fn extension(
    id: &str,
    kind: ExtensionKind,
    provides: &[&str],
    enabled: bool,
) -> InstalledExtension {
    InstalledExtension {
        id: id.to_owned(),
        version: "1.0.0".to_owned(),
        kind,
        display_name: id.to_owned(),
        enabled,
        is_executable: true,
        folder: "no/such/folder".to_owned(),
        source_key: "folder".to_owned(),
        publisher_key: None,
        installed_at: DateTime::<Utc>::UNIX_EPOCH,
        provides: provides.iter().map(|p| (*p).to_owned()).collect(),
        permissions: Vec::new(),
        approval: ApprovalState::Approved,
        problem: None,
    }
}

fn binding(id: &str) -> OverlayBinding {
    OverlayBinding {
        extension_id: id.to_owned(),
        ..Default::default()
    }
}

#[test]
fn only_steam_emulator_overlays_are_candidates() {
    let overview = ExtensionsOverview {
        extensions: vec![
            extension("emu", ExtensionKind::Overlay, &[EMULATOR_CAPABILITY], true),
            extension("off", ExtensionKind::Overlay, &[EMULATOR_CAPABILITY], false),
            extension("other", ExtensionKind::Overlay, &["overlay:x"], true),
            extension("hud", ExtensionKind::Companion, &["companion:hud"], true),
        ],
        errors: Vec::new(),
        publishers: Vec::new(),
    };
    let found = candidates(&overview);
    let ids: Vec<&str> = found.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, vec!["emu", "off"]);
    assert!(found[0].usable && !found[1].usable);
    assert!(!found[0].rules_readable);
}

#[test]
fn merging_replaces_emulators_and_keeps_the_rest_in_order() {
    let existing = vec![binding("a"), binding("EMU"), binding("b")];
    let ids = vec!["emu".to_owned()];
    let merged = merge(existing.clone(), &ids, Some(binding("emu")));
    let names: Vec<&str> = merged.iter().map(|b| b.extension_id.as_str()).collect();
    assert_eq!(names, vec!["a", "b", "emu"]);

    let cleared = merge(existing, &ids, None);
    let names: Vec<&str> = cleared.iter().map(|b| b.extension_id.as_str()).collect();
    assert_eq!(names, vec!["a", "b"]);
}
