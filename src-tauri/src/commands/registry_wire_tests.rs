//! The registry's capability shape the window reads for overlay packs.

use std::error::Error;

use lapis_engine::{CapabilityDto, OverlayRole};

type Test = Result<(), Box<dyn Error>>;

fn overlay() -> CapabilityDto {
    CapabilityDto {
        extension_id: "e".to_owned(),
        version: "1.0.0".to_owned(),
        folder: "f".into(),
        key: "overlay:x".to_owned(),
        permissions: Vec::new(),
        entry_points: Vec::new(),
        role: Some(OverlayRole::Emulator),
        emulates: Some("steam".to_owned()),
        prepare: Some(true),
        prepare_optional: Some(false),
    }
}

#[test]
fn a_capability_names_its_overlay_role_only_for_overlays() -> Test {
    let value = serde_json::to_value(overlay())?;
    assert_eq!(value["role"], "emulator");
    assert_eq!(value["emulates"], "steam");
    assert_eq!(value["prepare"], true);
    assert_eq!(value["prepareOptional"], false);
    let other = CapabilityDto {
        role: None,
        emulates: None,
        prepare: None,
        prepare_optional: None,
        ..overlay()
    };
    let value = serde_json::to_value(other)?;
    for key in ["role", "emulates", "prepare", "prepareOptional"] {
        assert!(value.get(key).is_none(), "{key} should be absent");
    }
    Ok(())
}
