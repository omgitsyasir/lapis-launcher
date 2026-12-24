use super::*;

#[test]
fn hex_color_parse_and_format() {
    assert_eq!(parse_hex_color("#3b82f6"), Some(0x3b_82_f6));
    assert_eq!(parse_hex_color("3B82F6"), Some(0x3b_82_f6));
    assert_eq!(parse_hex_color("blue"), None);
    assert_eq!(parse_hex_color("#12345"), None);
    assert_eq!(format_hex_color(0x3b_82_f6), "#3b82f6");
}

#[test]
fn pack_round_trips_and_normalizes() {
    let mut profile = ThemeProfile {
        name: "  Midnight  ".to_owned(),
        base_preset: "unknown".to_owned(),
        accent_hex: Some(0xff3b82f6),
        background_hex: Some(0x0a0b0c),
        radius: "weird".to_owned(),
        ..ThemeProfile::default()
    };
    let exported = export_pack(&profile);
    let imported = import_pack(&exported);
    assert!(imported.is_ok());
    if let Ok(list) = imported {
        assert_eq!(list.len(), 1);
        if let Some(p) = list.first() {
            assert_eq!(p.name, "Midnight");
            assert_eq!(p.base_preset, "lapis-oled");
            assert_eq!(p.radius, "default");
        }
    }
    profile.name = "Alt".to_owned();
    let bare = serde_json::to_string(&profile).unwrap_or_default();
    assert!(import_pack(&bare).is_ok());
}

#[test]
fn rejects_bad_schema_and_garbage() {
    assert!(import_pack("{ not json").is_err());
    assert!(import_pack(r#"{"schema":"other","profiles":[]}"#).is_err());
    assert!(import_pack(r#"{"schema":"lapis-theme-pack-v1","profiles":[]}"#).is_err());
}

#[test]
fn upsert_and_remove_profiles() {
    let mut list = Vec::new();
    let a = ThemeProfile {
        name: "A".to_owned(),
        accent_hex: Some(0x111111),
        ..ThemeProfile::default()
    };
    upsert_profile(&mut list, a.clone());
    let mut b = a.clone();
    b.accent_hex = Some(0x222222);
    upsert_profile(&mut list, b);
    assert_eq!(list.len(), 1);
    assert_eq!(list.first().map(|p| p.accent_hex), Some(Some(0x222222)));
    remove_profile(&mut list, "A");
    assert!(list.is_empty());
}
