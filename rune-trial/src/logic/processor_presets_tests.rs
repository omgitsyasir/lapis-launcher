use super::*;

fn steamless_tool() -> ProcessorTool {
    ProcessorTool {
        id: "steamless".to_owned(),
        name: "Steamless CLI".to_owned(),
        path: "C:/tools/Steamless.CLI.exe".to_owned(),
        args: "--quiet {input}".to_owned(),
        output_pattern: "{exeName}.unpacked.exe".to_owned(),
        timeout_sec: 120,
    }
}

#[test]
fn flag_args_and_labels_round_trip() {
    let mut flags = SteamlessFlags::default();
    assert!(flags.is_empty());
    assert_eq!(flags.args(), "--quiet {input}");
    assert_eq!(flags.label(), "Standard");
    flags.toggle(SteamlessFlag::KeepBind);
    flags.toggle(SteamlessFlag::Realign);
    assert_eq!(flags.args(), "--quiet --keepbind --realign {input}");
    assert_eq!(flags.label(), "Keep bind + Realign");
    assert_eq!(SteamlessFlags::from_args(&flags.args()), flags);
    assert!(SteamlessFlags::from_args("--quiet --keepstub --recalcchecksum {input}").keep_stub);
    assert!(
        SteamlessFlags::from_args("--quiet --keepstub --recalcchecksum {input}").recalc_checksum
    );
}

#[test]
fn derived_tool_ids_are_valid_and_updated_in_place() {
    let base = steamless_tool();
    let mut settings = ProcessorSettings {
        tools: vec![base.clone()],
    };
    let flags = SteamlessFlags {
        keep_bind: true,
        keep_stub: true,
        ..Default::default()
    };
    let id = preset_tool_id("steamless", flags);
    assert_eq!(id, "steamless-keepbind-keepstub");
    assert_eq!(
        preset_tool_id("custom", SteamlessFlags::default()),
        "custom"
    );
    let created_id = ensure_flag_tool(&mut settings, &base, flags).unwrap_or_default();
    assert_eq!(created_id, id);
    assert_eq!(settings.tools.len(), 2);
    let created = settings.tools.iter().find(|t| t.id == id);
    assert!(created.is_some_and(|t| t.check().is_ok() && t.args.contains("--keepbind")));
    let more = SteamlessFlags {
        keep_bind: true,
        keep_stub: true,
        realign: true,
        ..Default::default()
    };
    let more_id = ensure_flag_tool(&mut settings, &base, more).unwrap_or_default();
    assert_eq!(more_id, "steamless-keepbind-realign-keepstub");
    assert_eq!(settings.tools.len(), 3);
    assert!(
        settings
            .tools
            .iter()
            .any(|t| t.id == more_id && t.args.contains("--realign"))
    );
}

#[test]
fn preset_application_requires_a_steamless_base() {
    let mut empty = ProcessorSettings::default();
    assert!(matches!(
        apply_flag_preset(&mut empty, SteamlessFlags::default()),
        FlagPresetResult::NoBaseTool
    ));
    let mut settings = ProcessorSettings {
        tools: vec![steamless_tool()],
    };
    let result = apply_flag_preset(
        &mut settings,
        SteamlessFlags {
            recalc_checksum: true,
            ..Default::default()
        },
    );
    assert!(matches!(result, FlagPresetResult::ToolId(ref id) if id == "steamless-recalcchecksum"));
    assert!(is_steamless_tool(&settings.tools[0]));
}

#[test]
fn custom_presets_upsert_deduplicate_and_cap() {
    let mut list = Vec::new();
    assert!(!upsert_custom_preset(
        &mut list,
        ProcessorPreset {
            name: "  ".into(),
            ..Default::default()
        }
    ));
    let mut first = ProcessorPreset {
        name: "My Patcher".into(),
        args: "{input}".into(),
        timeout_sec: 0,
        ..Default::default()
    };
    assert!(upsert_custom_preset(&mut list, first.clone()));
    first.timeout_sec = 45;
    assert!(upsert_custom_preset(&mut list, first.clone()));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].timeout_sec, 45);
    first.name = "UNIQUE".into();
    assert!(upsert_custom_preset(&mut list, first));
    remove_custom_preset(&mut list, "my patcher");
    assert_eq!(list.len(), 1);
    for i in 0..(MAX_CUSTOM_PRESETS + 3) {
        upsert_custom_preset(
            &mut list,
            ProcessorPreset {
                name: format!("preset-{i}"),
                ..Default::default()
            },
        );
    }
    assert_eq!(list.len(), MAX_CUSTOM_PRESETS);
}
