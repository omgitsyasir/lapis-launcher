use super::*;

fn inputs(dirs: &[&str]) -> EmulatorInputs {
    EmulatorInputs {
        app_id: "480".to_owned(),
        identity: Identity {
            account_name: "Ada".to_owned(),
            steam_id64: "76561197960265733".to_owned(),
            language: "german".to_owned(),
            generated: false,
        },
        owned_dlc: vec![
            ("481".to_owned(), "Pack = One\n".to_owned()),
            ("x".to_owned(), "bad".to_owned()),
        ],
        achievements: vec![("ACH_1".to_owned(), "First".to_owned(), None, true)],
        dirs: dirs.iter().map(|d| (*d).to_owned()).collect(),
    }
}

fn text<'a>(generated: &'a Generated, path: &str) -> Option<&'a str> {
    generated
        .files
        .iter()
        .find(|f| f.path == path)
        .map(|f| f.text.as_str())
}

#[test]
fn every_folder_gets_its_own_settings() -> Result<(), EngineError> {
    let generated = generate(&inputs(&["", "bin"]))?;
    assert_eq!(generated.files.len(), 8);
    assert_eq!(
        text(&generated, "steam_settings/steam_appid.txt"),
        Some("480\n")
    );
    assert!(text(&generated, "bin/steam_settings/achievements.json").is_some());
    let user = text(&generated, "bin/steam_settings/configs.user.ini").unwrap_or_default();
    assert_eq!(
        user,
        "[user::general]\naccount_name=Ada\naccount_steamid=76561197960265733\nlanguage=german\n"
    );
    assert!(generated
        .files
        .iter()
        .all(|f| !f.text.contains("[user::saves]")));
    Ok(())
}

#[test]
fn only_owned_steam_dlc_is_listed_and_names_are_cleaned() -> Result<(), EngineError> {
    let generated = generate(&inputs(&[""]))?;
    let app = text(&generated, "steam_settings/configs.app.ini").unwrap_or_default();
    assert_eq!(app, "[app::dlcs]\nunlock_all=0\n481=Pack  One\n");
    Ok(())
}

#[test]
fn achievements_are_left_out_when_there_are_none_or_too_many() -> Result<(), EngineError> {
    let mut none = inputs(&[""]);
    none.achievements.clear();
    assert!(text(&generate(&none)?, "steam_settings/achievements.json").is_none());

    let mut many = inputs(&[""]);
    many.achievements = (0..4000)
        .map(|n| (format!("A{n}"), "n".repeat(60), Some("d".repeat(60)), false))
        .collect();
    let generated = generate(&many)?;
    assert!(text(&generated, "steam_settings/achievements.json").is_none());
    assert_eq!(generated.notes.len(), 1);
    Ok(())
}

#[test]
fn app_ids_are_checked_and_read_back() -> Result<(), EngineError> {
    let steam = app_id_from_canonical("steam:123", "steam");
    assert_eq!(steam.as_deref(), Some("123"));
    assert_eq!(
        app_id_from_canonical("epic:123", "epic").as_deref(),
        Some("123")
    );
    assert_eq!(app_id_from_canonical("epic:123", "steam"), None);
    assert_eq!(app_id_from_canonical("local:abc", "steam"), None);
    for bad in ["", "0", "000", "12345678901", "12a", "-1"] {
        assert!(!valid_app_id(bad), "{bad}");
    }
    let mut wrong = inputs(&[""]);
    wrong.app_id = "abc".to_owned();
    assert_eq!(
        generate(&wrong).err().map(|e| e.code),
        Some("emulator.invalidAppId")
    );

    let generated = generate(&inputs(&["a/b"]))?;
    let binding = OverlayBinding {
        extension_id: "e".to_owned(),
        confirmed: true,
        extra_files: generated.files,
    };
    assert_eq!(app_id_of(&binding).as_deref(), Some("480"));
    Ok(())
}

#[test]
fn the_most_it_writes_is_the_engine_limit() -> Result<(), EngineError> {
    let dirs: Vec<String> = (0..16).map(|n| format!("d{n}")).collect();
    let refs: Vec<&str> = dirs.iter().map(String::as_str).collect();
    assert_eq!(generate(&inputs(&refs))?.files.len(), 64);
    Ok(())
}
