//! The JSON shapes the window's TypeScript types rely on.

use std::error::Error;

use lapis_engine::{
    AchievementFormatDto, AchievementSource, AchievementSourceTest, BundledFailure, BundledReport,
    CandidateArtwork, CanonicalId, CapabilityDto, DlcEntry, EmulatorSaveDir, EmulatorSaves,
    EngineEvent, ExtensionConfigDto, ExtensionSource, GameCapabilities, GameProcessorConfig, Hook,
    InstalledVersionInput, LibraryCandidate, OverlayRole, ProbeTarget, ProcessorTrigger,
    ScriptReport, ScriptShell, SearchCandidate, SourceTestError,
};
use serde_json::{json, Value};
use uuid::Uuid;

type Test = Result<(), Box<dyn Error>>;

#[test]
fn a_library_candidate_is_flat_and_camel_case() -> Test {
    let candidate = LibraryCandidate {
        candidate: SearchCandidate {
            canonical_id: CanonicalId::parse("steam:1245620")?,
            title: "Elden".to_owned(),
            release_year: Some(2022),
            tags: Vec::new(),
            artwork: CandidateArtwork::default(),
            short_description: None,
        },
        in_library: Some(Uuid::nil()),
    };
    let value = serde_json::to_value(candidate)?;
    assert_eq!(value["canonicalId"], "steam:1245620");
    assert_eq!(value["releaseYear"], 2022);
    assert!(value.get("inLibrary").is_some());
    assert!(value.get("candidate").is_none());
    Ok(())
}

#[test]
fn a_script_report_uses_camel_case_keys() -> Test {
    let report: ScriptReport = serde_json::from_value(json!({
        "hook": "postExit", "exitCode": 3, "timedOut": false, "durationMs": 7,
        "stdoutTail": "a", "stderrTail": "b",
    }))?;
    let value = serde_json::to_value(report)?;
    for key in [
        "exitCode",
        "timedOut",
        "durationMs",
        "stdoutTail",
        "stderrTail",
    ] {
        assert!(value.get(key).is_some(), "{key}");
    }
    assert_eq!(value["hook"], "postExit");
    Ok(())
}

#[test]
fn the_emulator_save_dir_names_its_mode() -> Test {
    let dir = EmulatorSaveDir {
        path: "saves".into(),
        exists: false,
        mode: EmulatorSaves::PerGame,
    };
    let value = serde_json::to_value(dir)?;
    assert_eq!(value["mode"], "perGame");
    assert_eq!(value["exists"], false);
    assert_eq!(serde_json::to_value(EmulatorSaves::Shared)?, "shared");
    Ok(())
}

#[test]
fn shells_hooks_and_setup_have_the_names_the_window_uses() -> Test {
    assert_eq!(serde_json::to_value(ScriptShell::Powershell)?, "powershell");
    assert_eq!(
        serde_json::from_value::<Hook>(json!("preLaunch"))?,
        Hook::PreLaunch
    );
    let capabilities = serde_json::to_value(GameCapabilities::default())?;
    assert!(matches!(
        capabilities["setup"].as_str(),
        Some("notInstalled" | "needsSetup" | "ready")
    ));
    for (text, ok) in [
        ("notInstalled", true),
        ("needsSetup", true),
        ("ready", true),
        ("x", false),
    ] {
        let mut value: Value = capabilities.clone();
        value["setup"] = json!(text);
        assert_eq!(
            serde_json::from_value::<GameCapabilities>(value).is_ok(),
            ok
        );
    }
    Ok(())
}

#[test]
fn processor_events_use_the_names_and_fields_the_window_reads() -> Test {
    let id = Uuid::nil();
    let started = EngineEvent::ProcessorStarted {
        game_id: id,
        tool_id: "t".to_owned(),
        trigger: ProcessorTrigger::Auto,
    };
    assert_eq!(
        serde_json::to_value(started)?,
        json!({
            "type": "processorStarted", "gameId": id.to_string(),
            "toolId": "t", "trigger": "auto"
        })
    );
    let record = json!({
        "status": "failed", "sourceSha256": "ab", "toolId": "t",
        "ranAt": "2026-01-02T03:04:05Z", "message": "no"
    });
    let finished = EngineEvent::ProcessorFinished {
        game_id: id,
        record: serde_json::from_value(record.clone())?,
    };
    let value = serde_json::to_value(finished)?;
    assert_eq!(value["type"], "processorFinished");
    assert_eq!(value["gameId"], id.to_string());
    assert_eq!(value["record"]["status"], "failed");
    assert_eq!(value["record"]["toolId"], "t");
    Ok(())
}

#[test]
fn probe_targets_and_new_inputs_read_camel_case() -> Test {
    let id = Uuid::new_v4();
    let by_id: ProbeTarget = serde_json::from_value(json!({ "gameId": id.to_string() }))?;
    assert!(matches!(by_id, ProbeTarget::Game(game) if game == id));
    let by_path: ProbeTarget = serde_json::from_value(json!({ "path": "C:/Games/X" }))?;
    assert!(matches!(by_path, ProbeTarget::Path(_)));
    let config: GameProcessorConfig =
        serde_json::from_value(json!({ "enabled": true, "toolId": "t", "exe": "bin/x.exe" }))?;
    assert_eq!(config.tool_id.as_deref(), Some("t"));
    assert_eq!(config.exe.as_deref(), Some("bin/x.exe"));
    let version: InstalledVersionInput = serde_json::from_value(json!({
        "buildId": "42", "branch": "beta",
        "depots": [{ "depotId": "7", "manifestId": null }]
    }))?;
    assert_eq!((version.build_id.as_str(), version.depots.len()), ("42", 1));
    Ok(())
}

#[test]
fn a_dlc_entry_reports_its_override_and_derived_active() -> Test {
    let mut entry: DlcEntry = serde_json::from_value(json!({ "name": "Pack" }))?;
    entry.installed = true;
    entry.active_override = Some(false);
    entry.active = entry.effective_active();
    let value = serde_json::to_value(entry)?;
    assert_eq!(value["activeOverride"], false);
    assert_eq!(value["active"], false);
    Ok(())
}

#[test]
fn extension_sources_and_the_bundled_report_use_the_names_the_window_reads() -> Test {
    for (source, name) in [
        (ExtensionSource::Bundled, "bundled"),
        (ExtensionSource::Github, "github"),
        (ExtensionSource::File, "file"),
        (ExtensionSource::Folder, "folder"),
    ] {
        assert_eq!(serde_json::to_value(source)?, name);
    }
    let report = BundledReport {
        installed: vec!["a".to_owned()],
        updated: Vec::new(),
        failed: vec![BundledFailure {
            file: "a.zip".to_owned(),
            reason: "bad".to_owned(),
        }],
    };
    let value = serde_json::to_value(report)?;
    assert_eq!(value["installed"][0], "a");
    assert_eq!(value["failed"][0]["file"], "a.zip");
    assert_eq!(value["failed"][0]["reason"], "bad");
    Ok(())
}

#[test]
fn a_config_change_names_the_extension() -> Test {
    let event = EngineEvent::ExtensionConfigChanged {
        id: "lapis-meta-steam".to_owned(),
    };
    assert_eq!(
        serde_json::to_value(event)?,
        json!({"type": "extensionConfigChanged", "id": "lapis-meta-steam"})
    );
    Ok(())
}

#[test]
fn an_extension_config_carries_its_schema_and_value() -> Test {
    let config = ExtensionConfigDto {
        schema: Some(json!({"type": "object"})),
        value: json!({"a": 1}),
        secrets_set: vec!["/webApiKey".to_owned()],
        secret_store_available: true,
    };
    let value = serde_json::to_value(config)?;
    assert_eq!(value["schema"]["type"], "object");
    assert_eq!(value["value"]["a"], 1);
    assert_eq!(value["secretsSet"], json!(["/webApiKey"]));
    assert_eq!(value["secretStoreAvailable"], true);
    let none = ExtensionConfigDto {
        schema: None,
        value: json!({}),
        secrets_set: Vec::new(),
        secret_store_available: false,
    };
    let none = serde_json::to_value(none)?;
    assert_eq!(none["schema"], Value::Null);
    assert_eq!(none["secretsSet"], json!([]));
    assert_eq!(none["secretStoreAvailable"], false);
    Ok(())
}

#[test]
fn the_engine_status_lists_its_startup_notices() -> Test {
    let status = super::EngineStatus {
        connected: true,
        error: None,
        report: None,
        notices: vec!["hello".to_owned()],
    };
    let value = serde_json::to_value(status)?;
    assert_eq!(value["notices"][0], "hello");
    Ok(())
}

#[test]
fn a_capability_names_its_overlay_role_only_for_overlays() -> Test {
    let overlay = CapabilityDto {
        extension_id: "e".to_owned(),
        version: "1.0.0".to_owned(),
        folder: "f".into(),
        key: "overlay:x".to_owned(),
        permissions: Vec::new(),
        entry_points: Vec::new(),
        role: Some(OverlayRole::Emulator),
        emulates: Some("steam".to_owned()),
    };
    let value = serde_json::to_value(&overlay)?;
    assert_eq!(value["role"], "emulator");
    assert_eq!(value["emulates"], "steam");
    let other = CapabilityDto {
        role: None,
        emulates: None,
        ..overlay
    };
    let value = serde_json::to_value(other)?;
    assert!(value.get("role").is_none() && value.get("emulates").is_none());
    Ok(())
}

#[test]
fn achievement_sources_formats_and_dry_runs_use_the_names_the_window_reads() -> Test {
    let rule: AchievementSource =
        serde_json::from_value(json!({"path": "{InstallDir}/a.ini", "format": "codex"}))?;
    assert_eq!(
        serde_json::to_value(&rule)?,
        json!({"path": "{InstallDir}/a.ini", "format": "codex"})
    );
    let format = AchievementFormatDto {
        id: "gse".to_owned(),
        display_name: "Goldberg".to_owned(),
        default_paths: vec!["a".to_owned()],
    };
    let value = serde_json::to_value(format)?;
    assert_eq!(value["displayName"], "Goldberg");
    assert_eq!(value["defaultPaths"], json!(["a"]));
    let mut test = AchievementSourceTest {
        matched_files: vec!["C:/x.ini".into()],
        parsed: 12,
        unlocked: 3,
        error: None,
    };
    let value = serde_json::to_value(&test)?;
    assert_eq!(value["matchedFiles"], json!(["C:/x.ini"]));
    assert_eq!(
        (value["parsed"].clone(), value["unlocked"].clone()),
        (12.into(), 3.into())
    );
    assert!(value.get("error").is_none());
    test.error = Some(SourceTestError {
        code: "achievements.sourceUnreadable".to_owned(),
        message: "x".to_owned(),
    });
    let value = serde_json::to_value(&test)?;
    assert_eq!(value["error"]["code"], "achievements.sourceUnreadable");
    Ok(())
}
