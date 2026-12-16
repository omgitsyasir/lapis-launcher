use super::*;

fn manifest(overlay: &str) -> Vec<u8> {
    format!(
        r#"{{"schemaVersion":1,"id":"emu.test","version":"1.0.0","kind":"Overlay",
        "displayName":"Test","overlay":{overlay}}}"#
    )
    .into_bytes()
}

#[test]
fn rules_are_read_and_beside_becomes_a_folder() {
    let json = manifest(
        r#"{"replace":[{"target":"steam_api64.dll","source":"x"}],
        "add":[{"path":"n.txt","source":"y","beside":"bin/steam_api64.dll"},{"path":"m.txt","source":"y"}]}"#,
    );
    let rules = parse(&json);
    assert!(rules.readable);
    assert_eq!(rules.replace_targets, vec!["steam_api64.dll"]);
    assert_eq!(rules.adds, vec!["bin/n.txt", "m.txt"]);
}

#[test]
fn adds_that_land_on_the_same_path_are_shown_once() {
    let json = manifest(
        r#"{"add":[
        {"path":"n.txt","source":"y","beside":"steam_api.dll"},
        {"path":"n.txt","source":"y","beside":"steam_api64.dll"}]}"#,
    );
    assert_eq!(parse(&json).adds, vec!["n.txt"]);
}

#[test]
fn garbage_and_missing_files_give_empty_rules() {
    assert_eq!(parse(b"nope"), PackRules::default());
    assert_eq!(read_overlay_rules("no/such/folder"), PackRules::default());
}

#[test]
fn role_and_emulates_are_read_and_default_to_a_plain_patch() {
    let emulator = parse(&manifest(r#"{"role":"emulator","emulates":"steam"}"#));
    assert_eq!(emulator.role, OverlayRole::Emulator);
    assert_eq!(emulator.emulates.as_deref(), Some("steam"));

    let plain = parse(&manifest(r#"{"replace":[]}"#));
    assert_eq!(plain.role, OverlayRole::Patch);
    assert_eq!(plain.emulates, None);
    assert_eq!(parse(&manifest(r#"{"role":"mod"}"#)).role, OverlayRole::Mod);
}

#[test]
fn prepare_is_read_from_a_schema_2_manifest_and_defaults_to_false() {
    let with = br#"{"schemaVersion":2,"id":"emu.test","version":"1.0.0","kind":"Overlay",
        "displayName":"Test","entryPoints":["bin/prep"],
        "overlay":{"role":"emulator","emulates":"steam","prepare":true}}"#;
    assert!(parse(with).prepare);
    assert!(!parse(&manifest(r#"{"role":"emulator"}"#)).prepare);
    assert!(!parse(b"nope").prepare);
}
