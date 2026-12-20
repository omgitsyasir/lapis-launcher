use super::*;

#[test]
fn export_excludes_api_token_and_round_trips() {
    let prefs = UiPrefs {
        api_token: Some("super-secret-token-value".to_owned()),
        api_enabled: true,
        theme_preset: "tokyo-night".to_owned(),
        language: "es".to_owned(),
        ..UiPrefs::default()
    };
    let identity = Identity {
        account_name: "Player".to_owned(),
        steam_id64: "76561198000000001".to_owned(),
        language: "english".to_owned(),
        generated: false,
    };
    let json = export_profile_json(&prefs, Some(&identity), true, Utc::now());
    assert!(!json.contains("super-secret-token-value"));
    assert!(json.contains("\"api_enabled\": false"));
    let parsed = import_profile_json(&json);
    assert!(parsed.is_ok());
    if let Ok((restored, id)) = parsed {
        assert_eq!(restored.api_token, None);
        assert!(!restored.api_enabled);
        assert_eq!(restored.theme_preset, "tokyo-night");
        assert_eq!(restored.language, "es");
        assert_eq!(id.map(|i| i.account_name), Some("Player".to_owned()));
    }
    let without_id = export_profile_json(&prefs, Some(&identity), false, Utc::now());
    assert!(
        import_profile_json(&without_id)
            .map(|(_, id)| id.is_none())
            .unwrap_or(false)
    );
}

#[test]
fn import_accepts_bare_prefs_and_rejects_garbage() {
    let prefs = UiPrefs {
        api_token: Some("leak".to_owned()),
        ..UiPrefs::default()
    };
    let raw = serde_json::to_string(&prefs).unwrap_or_default();
    let parsed = import_profile_json(&raw);
    assert!(parsed.is_ok());
    if let Ok((p, id)) = parsed {
        assert_eq!(p.api_token, None);
        assert!(id.is_none());
    }
    assert!(import_profile_json("not json").is_err());
    assert!(import_profile_json(r#"{"schema":"other","exportedAt":"x","prefs":{}}"#).is_err());
}

#[test]
fn file_round_trip() {
    let path = std::env::temp_dir().join(format!("lapis-profile-test-{}.json", std::process::id()));
    let json = export_profile_json(&UiPrefs::default(), None, false, Utc::now());
    assert!(write_profile_file(&path, &json).is_ok());
    let read = read_profile_file(&path);
    assert!(read.is_ok());
    let _ = std::fs::remove_file(&path);
}
