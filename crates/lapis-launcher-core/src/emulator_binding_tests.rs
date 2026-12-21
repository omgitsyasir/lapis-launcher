use std::error::Error;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use lapis_engine::CapabilityDto;
use uuid::Uuid;

use super::*;

fn extension(id: &str, kind: ExtensionKind, folder: &str, enabled: bool) -> InstalledExtension {
    InstalledExtension {
        id: id.to_owned(),
        version: "1.0.0".to_owned(),
        kind,
        display_name: id.to_owned(),
        enabled,
        is_executable: true,
        folder: folder.to_owned(),
        source_key: "folder".to_owned(),
        source: lapis_engine::ExtensionSource::Folder,
        installed_at: DateTime::<Utc>::UNIX_EPOCH,
        provides: Vec::new(),
        permissions: Vec::new(),
        problem: None,
    }
}

fn binding(id: &str) -> OverlayBinding {
    OverlayBinding {
        extension_id: id.to_owned(),
        ..Default::default()
    }
}

/// A registry that lists `id` as an overlay with this role.
fn listing(id: &str, key: &str, role: OverlayRole, emulates: Option<&str>) -> CapabilityDto {
    CapabilityDto {
        extension_id: id.to_owned(),
        version: "1.0.0".to_owned(),
        folder: PathBuf::new(),
        key: key.to_owned(),
        permissions: Vec::new(),
        entry_points: Vec::new(),
        role: Some(role),
        emulates: emulates.map(str::to_owned),
        prepare: Some(false),
        prepare_optional: Some(false),
    }
}

/// The same listing, saying whether the pack needs the prepare step.
fn preparing(mut entry: CapabilityDto, prepare: bool) -> CapabilityDto {
    entry.prepare = Some(prepare);
    entry
}

fn registry(entries: Vec<CapabilityDto>) -> RegistryDto {
    RegistryDto {
        overlay: entries,
        ..Default::default()
    }
}

fn overview(extensions: Vec<InstalledExtension>) -> ExtensionsOverview {
    ExtensionsOverview {
        extensions,
        errors: Vec::new(),
    }
}

struct Pack(PathBuf);

impl Pack {
    fn new(overlay: &str) -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-pack-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        let manifest = format!(
            r#"{{"schemaVersion":1,"id":"p","version":"1.0.0","kind":"Overlay",
            "displayName":"P","overlay":{overlay}}}"#
        );
        std::fs::write(dir.join(lapis_extensions::MANIFEST_NAME), manifest)?;
        Ok(Self(dir))
    }

    fn folder(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for Pack {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_registry_role_decides_not_the_key_name() {
    let reg = registry(vec![
        listing("emu", "overlay:steam", OverlayRole::Emulator, Some("steam")),
        listing("fake", "overlay:x-emulator", OverlayRole::Patch, None),
    ]);
    let emu = extension("emu", ExtensionKind::Overlay, "no/such/folder", true);
    let fake = extension("fake", ExtensionKind::Overlay, "no/such/folder", true);
    assert!(is_emulator(&emu, &reg));
    assert!(!is_emulator(&fake, &reg));
}

#[test]
fn only_overlay_extensions_can_be_emulators() {
    let reg = registry(vec![listing("w", "x", OverlayRole::Emulator, None)]);
    let wrong_kind = extension("w", ExtensionKind::Companion, "no/such/folder", true);
    assert!(!is_emulator(&wrong_kind, &reg));
}

#[test]
fn a_pack_the_registry_omits_is_judged_by_its_manifest() -> Result<(), Box<dyn Error>> {
    let emulator = Pack::new(r#"{"role":"emulator","emulates":"epic"}"#)?;
    let patch = Pack::new(r#"{"replace":[]}"#)?;
    let off = extension("off", ExtensionKind::Overlay, &emulator.folder(), false);
    let plain = extension("plain", ExtensionKind::Overlay, &patch.folder(), false);
    let reg = RegistryDto::default();
    assert!(is_emulator(&off, &reg));
    assert!(!is_emulator(&plain, &reg));
    let found = candidates(&overview(vec![off, plain]), &reg);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].emulates.as_deref(), Some("epic"));
    assert!(!found[0].usable);
    Ok(())
}

#[test]
fn candidates_take_emulates_from_the_registry_and_usable_from_the_extension() {
    let reg = registry(vec![listing(
        "emu",
        "overlay:steam",
        OverlayRole::Emulator,
        Some("steam"),
    )]);
    let reg = RegistryDto {
        overlay: reg
            .overlay
            .into_iter()
            .map(|e| preparing(e, true))
            .collect(),
        ..reg
    };
    let list = candidates(
        &overview(vec![
            extension("emu", ExtensionKind::Overlay, "no/such/folder", true),
            extension("hud", ExtensionKind::Companion, "no/such/folder", true),
        ]),
        &reg,
    );
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].emulates.as_deref(), Some("steam"));
    assert!(list[0].usable && !list[0].rules_readable);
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

#[test]
fn an_emulator_binding_is_cleared_even_when_its_pack_is_gone() {
    let existing = vec![binding("a"), binding("lapis-emu-steam")];
    let cleared = merge(existing, &[], None);
    let names: Vec<&str> = cleared.iter().map(|b| b.extension_id.as_str()).collect();
    assert_eq!(names, vec!["a"]);
    assert!(is_emulator_binding("LAPIS-EMU-OLD", &[]));
    assert!(is_emulator_binding("whatever", &["Whatever".to_owned()]));
    assert!(!is_emulator_binding(
        "texture-pack",
        &["lapis-emu-steam".to_owned()]
    ));
}

#[test]
fn a_candidate_takes_prepare_from_the_registry_and_the_manifest_only_without_an_entry()
-> Result<(), Box<dyn Error>> {
    let silent = Pack::new(r#"{"role":"emulator","emulates":"steam"}"#)?;
    let declared = Pack::new(r#"{"role":"emulator","emulates":"steam","prepare":true}"#)?;
    let yes = extension("yes", ExtensionKind::Overlay, &silent.folder(), true);
    let no = extension("no", ExtensionKind::Overlay, &declared.folder(), true);
    let off = extension("off", ExtensionKind::Overlay, &declared.folder(), false);
    let entry = |id: &str, prepare: bool| {
        preparing(
            listing(id, "overlay:steam", OverlayRole::Emulator, Some("steam")),
            prepare,
        )
    };
    let reg = registry(vec![entry("yes", true), entry("no", false)]);
    let found = candidates(&overview(vec![yes, no, off]), &reg);
    assert_eq!(found.len(), 3);
    assert!(
        found[0].prepare,
        "registry true wins over a silent manifest"
    );
    assert!(!found[1].prepare, "registry false wins over the manifest");
    assert!(found[2].prepare, "no entry: the manifest's value");
    Ok(())
}

#[test]
fn app_ids_are_read_from_the_canonical_id_and_checked() {
    assert_eq!(
        app_id_from_canonical("steam:123", "steam").as_deref(),
        Some("123")
    );
    assert_eq!(
        app_id_from_canonical("epic:123", "epic").as_deref(),
        Some("123")
    );
    assert_eq!(app_id_from_canonical("epic:123", "steam"), None);
    assert_eq!(app_id_from_canonical("local:abc", "steam"), None);
    for bad in ["", "0", "000", "12345678901", "12a", "-1", "abc"] {
        assert!(!valid_app_id(bad), "{bad}");
        assert_eq!(
            check_app_id(bad).err().map(|e| e.code),
            Some("game.invalidId")
        );
    }
    assert!(valid_app_id("480") && valid_app_id("1234567890"));
    assert!(check_app_id("480").is_ok());
}

#[test]
fn a_pack_that_does_not_prepare_is_not_usable_and_says_why() {
    let reg = registry(vec![listing(
        "old",
        "overlay:steam",
        OverlayRole::Emulator,
        Some("steam"),
    )]);
    let old = extension("old", ExtensionKind::Overlay, "no/such/folder", true);
    let list = candidates(&overview(vec![old.clone()]), &reg);
    assert!(!list[0].usable && !list[0].prepare);
    assert_eq!(
        list[0].problem.as_deref(),
        Some(package_too_old().message.as_str())
    );
    let refused = not_usable(&old, &list[0]);
    assert_eq!(refused.code, "emulator.packageTooOld");
}

#[test]
fn a_broken_or_disabled_pack_keeps_its_own_reason() {
    let reg = registry(vec![preparing(
        listing("emu", "overlay:steam", OverlayRole::Emulator, Some("steam")),
        true,
    )]);
    let mut broken = extension("emu", ExtensionKind::Overlay, "no/such/folder", true);
    broken.problem = Some("Bad manifest.".to_owned());
    let list = candidates(&overview(vec![broken.clone()]), &reg);
    assert_eq!(list[0].problem.as_deref(), Some("Bad manifest."));
    assert_eq!(not_usable(&broken, &list[0]).code, "extension.notUsable");
    let off = extension("emu", ExtensionKind::Overlay, "no/such/folder", false);
    let list = candidates(&overview(vec![off.clone()]), &reg);
    assert!(!list[0].usable && list[0].problem.is_none());
    assert_eq!(not_usable(&off, &list[0]).code, "extension.notUsable");
}
