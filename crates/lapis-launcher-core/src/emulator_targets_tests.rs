use lapis_engine::SteamworksInfo;

use super::*;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn targets() -> Vec<String> {
    strings(&["steam_api64.dll", "steam_api.dll"])
}

fn probe(libraries: &[&str]) -> GameProbe {
    GameProbe {
        steamworks: Some(SteamworksInfo {
            libraries: strings(libraries),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn an_unreal_layout_gives_the_root_and_the_binaries_folder() {
    let libraries = strings(&[
        "Engine/Binaries/Steam_API64.DLL",
        "steam_api.dll",
        "steam_api64.dll",
    ]);
    assert_eq!(
        target_dirs(&libraries, &targets()).ok(),
        Some(vec![String::new(), "Engine/Binaries".to_owned()])
    );
}

#[test]
fn only_the_wanted_file_names_count() {
    let libraries = strings(&["a/steam_api.dll", "b/libsteam_api.so"]);
    assert_eq!(
        target_dirs(&libraries, &targets()).ok(),
        Some(vec!["a".to_owned()])
    );
}

#[test]
fn lapis_folders_are_skipped_at_any_depth() {
    let libraries = strings(&[
        ".lapis-vanilla/steam_api.dll",
        "bin/.Lapis-Vanilla/steam_api.dll",
        "bin/steam_api.dll",
    ]);
    assert_eq!(
        target_dirs(&libraries, &targets()).ok(),
        Some(vec!["bin".to_owned()])
    );
}

#[test]
fn nothing_to_replace_is_no_target() {
    for libraries in [strings(&[]), strings(&["x/other.dll"])] {
        let code = target_dirs(&libraries, &targets()).err().map(|e| e.code);
        assert_eq!(code, Some("emulator.noTarget"));
    }
}

#[test]
fn too_many_folders_are_refused() {
    let libraries: Vec<String> = (0..=MAX_DIRS)
        .map(|n| format!("d{n}/steam_api.dll"))
        .collect();
    let code = target_dirs(&libraries, &targets()).err().map(|e| e.code);
    assert_eq!(code, Some("emulator.tooManyTargets"));
}

#[test]
fn a_probe_is_needed_when_missing_or_from_an_older_core() {
    assert!(needs_probe(None));
    assert!(needs_probe(Some(&probe(&[]))));
    assert!(!needs_probe(Some(&probe(&["steam_api.dll"]))));
    assert!(!needs_probe(Some(&GameProbe::default())));
}
