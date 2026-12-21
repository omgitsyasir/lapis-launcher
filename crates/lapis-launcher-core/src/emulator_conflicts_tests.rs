use super::*;

fn touch(root: &Path, relative: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, b"x");
}

#[test]
fn finds_crack_and_emulator_markers_in_the_root_and_beside_a_library()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("lapis-conflicts-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir)?;
    touch(&dir, "steam_emu.ini");
    touch(&dir, "Game/steam_api64.dll");
    touch(&dir, "Game/SKIDROW.ini");
    touch(&dir, "Game/steam_api64.rne");
    touch(&dir, "Game/OnlineFix64.dll");
    touch(&dir, "Game/cream_api.ini");
    touch(&dir, "Game/ColdClientLoader.ini");
    touch(&dir, "Game/SmartSteamEmu.ini");
    let libraries = vec!["Game/steam_api64.dll".to_owned()];
    let found = scan(&dir, &libraries);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        found,
        vec![
            "Game/ColdClientLoader.ini",
            "Game/OnlineFix64.dll",
            "Game/SKIDROW.ini",
            "Game/SmartSteamEmu.ini",
            "Game/cream_api.ini",
            "Game/steam_api64.rne",
            "steam_emu.ini",
        ]
    );
    Ok(())
}

#[test]
fn ignores_lapis_files_and_plain_game_files() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("lapis-conflicts-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(dir.join("Plugins/x86_64/steam_settings"))?;
    touch(&dir, "steam_appid.txt");
    touch(&dir, "Plugins/x86_64/steam_api64.dll");
    touch(&dir, "Plugins/x86_64/lapis-emu-steam.NOTICE.txt");
    touch(&dir, "Plugins/x86_64/steam_settings/steam_appid.txt");
    touch(&dir, "steam_api64.rne.bak");
    let found = scan(&dir, &["Plugins/x86_64/steam_api64.dll".to_owned()]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(found.is_empty(), "{found:?}");
    Ok(())
}

#[test]
fn a_missing_install_folder_is_empty() {
    let dir =
        std::env::temp_dir().join(format!("lapis-conflicts-missing-{}", uuid::Uuid::new_v4()));
    assert!(scan(&dir, &["steam_api64.dll".to_owned()]).is_empty());
}
