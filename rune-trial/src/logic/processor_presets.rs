//! Steamless flag presets, derived processor-tool variants, and user-saved custom presets.

use lapis_domain::{ProcessorSettings, ProcessorTool};
use serde::{Deserialize, Serialize};

/// Maximum user-saved custom presets kept in preferences.
pub const MAX_CUSTOM_PRESETS: usize = 16;
/// Maximum processor tools the engine accepts.
const MAX_TOOLS: usize = 32;

/// One optional Steamless CLI flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamlessFlag {
    KeepBind,
    Realign,
    RecalcChecksum,
    KeepStub,
}

impl SteamlessFlag {
    pub const ALL: [Self; 4] = [
        Self::KeepBind,
        Self::Realign,
        Self::RecalcChecksum,
        Self::KeepStub,
    ];

    pub fn cli(self) -> &'static str {
        match self {
            Self::KeepBind => "--keepbind",
            Self::Realign => "--realign",
            Self::RecalcChecksum => "--recalcchecksum",
            Self::KeepStub => "--keepstub",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::KeepBind => "Keep bind",
            Self::Realign => "Realign",
            Self::RecalcChecksum => "Recalc checksum",
            Self::KeepStub => "Keep stub",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::KeepBind => "keepbind",
            Self::Realign => "realign",
            Self::RecalcChecksum => "recalcchecksum",
            Self::KeepStub => "keepstub",
        }
    }

    pub fn is_set(self, flags: &SteamlessFlags) -> bool {
        match self {
            Self::KeepBind => flags.keep_bind,
            Self::Realign => flags.realign,
            Self::RecalcChecksum => flags.recalc_checksum,
            Self::KeepStub => flags.keep_stub,
        }
    }

    pub fn set(self, flags: &mut SteamlessFlags, enabled: bool) {
        match self {
            Self::KeepBind => flags.keep_bind = enabled,
            Self::Realign => flags.realign = enabled,
            Self::RecalcChecksum => flags.recalc_checksum = enabled,
            Self::KeepStub => flags.keep_stub = enabled,
        }
    }
}

/// The selected Steamless CLI flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SteamlessFlags {
    pub keep_bind: bool,
    pub realign: bool,
    pub recalc_checksum: bool,
    pub keep_stub: bool,
}

impl SteamlessFlags {
    pub fn is_empty(self) -> bool {
        !(self.keep_bind || self.realign || self.recalc_checksum || self.keep_stub)
    }

    pub fn toggle(&mut self, flag: SteamlessFlag) {
        let next = !flag.is_set(self);
        flag.set(self, next);
    }

    /// The CLI arguments for these flags, ending with the `{input}` placeholder.
    pub fn args(self) -> String {
        let mut parts: Vec<&str> = vec!["--quiet"];
        for flag in SteamlessFlag::ALL {
            if flag.is_set(&self) {
                parts.push(flag.cli());
            }
        }
        parts.push("{input}");
        parts.join(" ")
    }

    /// Read the flags back out of an arguments string.
    pub fn from_args(args: &str) -> Self {
        let lower = args.to_ascii_lowercase();
        let has = |cli: &str| lower.split_whitespace().any(|part| part == cli);
        Self {
            keep_bind: has("--keepbind"),
            realign: has("--realign"),
            recalc_checksum: has("--recalcchecksum"),
            keep_stub: has("--keepstub"),
        }
    }

    /// Human-readable summary: `Standard` or `Keep bind + Realign`.
    pub fn label(self) -> String {
        let mut names: Vec<&str> = Vec::new();
        for flag in SteamlessFlag::ALL {
            if flag.is_set(&self) {
                names.push(flag.label());
            }
        }
        if names.is_empty() {
            "Standard".to_owned()
        } else {
            names.join(" + ")
        }
    }

    /// Stable lowercase tool id suffix for the flags.
    pub fn suffix(self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        for flag in SteamlessFlag::ALL {
            if flag.is_set(&self) {
                parts.push(flag.slug());
            }
        }
        parts.join("-")
    }
}

/// Derived tool id for a Steamless base tool and flag set.
pub fn preset_tool_id(base_id: &str, flags: SteamlessFlags) -> String {
    if flags.is_empty() {
        return base_id.to_owned();
    }
    let base = if is_steamless_id(base_id) {
        base_id.to_owned()
    } else {
        "steamless".to_owned()
    };
    format!("{base}-{}", flags.suffix())
}

fn is_steamless_id(id: &str) -> bool {
    id.to_ascii_lowercase().contains("steamless")
}

/// Whether `tool` looks like a Steamless CLI (by id or program file name).
pub fn is_steamless_tool(tool: &ProcessorTool) -> bool {
    if is_steamless_id(&tool.id) || is_steamless_id(&tool.name) {
        return true;
    }
    let file = tool
        .path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(tool.path.as_str())
        .to_ascii_lowercase();
    file.contains("steamless")
}

/// Finds the primary Steamless tool (the plain `steamless` id wins).
pub fn base_steamless_tool(settings: &ProcessorSettings) -> Option<&ProcessorTool> {
    settings
        .tools
        .iter()
        .find(|t| t.id.eq_ignore_ascii_case("steamless"))
        .or_else(|| settings.tools.iter().find(|t| is_steamless_tool(t)))
}

/// Reads the active flags from a tool's arguments.
pub fn flags_of_tool(tool: &ProcessorTool) -> SteamlessFlags {
    SteamlessFlags::from_args(&tool.args)
}

/// Creates or updates the derived tool for `flags` from `base`, returning the tool id.
pub fn ensure_flag_tool(
    settings: &mut ProcessorSettings,
    base: &ProcessorTool,
    flags: SteamlessFlags,
) -> Result<String, String> {
    if flags.is_empty() {
        return Ok(base.id.clone());
    }
    let id = preset_tool_id(&base.id, flags);
    let name = format!("{} ({})", base.name, flags.label());
    let args = flags.args();
    if let Some(existing) = settings.tools.iter_mut().find(|t| t.id == id) {
        existing.name = name;
        existing.path = base.path.clone();
        existing.args = args;
        existing.output_pattern = base.output_pattern.clone();
        existing.timeout_sec = base.timeout_sec;
        return Ok(id);
    }
    if settings.tools.len() >= MAX_TOOLS {
        return Err(format!(
            "The engine allows at most {MAX_TOOLS} processor tools."
        ));
    }
    settings.tools.push(ProcessorTool {
        id: id.clone(),
        name,
        path: base.path.clone(),
        args,
        output_pattern: base.output_pattern.clone(),
        timeout_sec: base.timeout_sec,
    });
    Ok(id)
}

/// A user-saved custom processor tool preset (path is filled in when it is added).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProcessorPreset {
    pub name: String,
    pub args: String,
    pub output_pattern: String,
    pub timeout_sec: u32,
}

impl Default for ProcessorPreset {
    fn default() -> Self {
        Self {
            name: String::new(),
            args: "{input} {output}".to_owned(),
            output_pattern: "{exeName}".to_owned(),
            timeout_sec: 120,
        }
    }
}

/// Built-in argument templates shown in the processors settings.
pub struct PresetTemplate {
    pub name: &'static str,
    pub description: &'static str,
    pub args: &'static str,
    pub output_pattern: &'static str,
}

pub const BUILTIN_TEMPLATES: &[PresetTemplate] = &[
    PresetTemplate {
        name: "Steamless (standard)",
        description: "Unpack with --quiet; output {exeName}.unpacked.exe.",
        args: "--quiet {input}",
        output_pattern: "{exeName}.unpacked.exe",
    },
    PresetTemplate {
        name: "Custom patcher",
        description: "Generic {input} -> {output} template for your own CLI patcher.",
        args: "{input} {output}",
        output_pattern: "{exeName}",
    },
];

/// Result of a built-in Steamless preset button.
pub enum FlagPresetResult {
    /// The tool id of the derived Steamless tool.
    ToolId(String),
    /// No Steamless base tool is configured yet.
    NoBaseTool,
    /// The settings refused the new tool.
    Failed(String),
}

/// Adds or updates the derived Steamless tool for `flags` in `settings`.
pub fn apply_flag_preset(
    settings: &mut ProcessorSettings,
    flags: SteamlessFlags,
) -> FlagPresetResult {
    let Some(base) = base_steamless_tool(settings).cloned() else {
        return FlagPresetResult::NoBaseTool;
    };
    match ensure_flag_tool(settings, &base, flags) {
        Ok(id) => FlagPresetResult::ToolId(id),
        Err(err) => FlagPresetResult::Failed(err),
    }
}

/// Inserts or replaces a user preset by case-insensitive name.
pub fn upsert_custom_preset(list: &mut Vec<ProcessorPreset>, preset: ProcessorPreset) -> bool {
    let name = preset.name.trim().to_owned();
    if name.is_empty() {
        return false;
    }
    let mut clean = preset;
    clean.name = name;
    clean.timeout_sec = clean.timeout_sec.clamp(1, 3600);
    if let Some(existing) = list
        .iter_mut()
        .find(|p| p.name.eq_ignore_ascii_case(&clean.name))
    {
        *existing = clean;
        return true;
    }
    if list.len() >= MAX_CUSTOM_PRESETS {
        return false;
    }
    list.push(clean);
    true
}

pub fn remove_custom_preset(list: &mut Vec<ProcessorPreset>, name: &str) {
    list.retain(|p| !p.name.eq_ignore_ascii_case(name));
}

#[cfg(test)]
mod tests {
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
            SteamlessFlags::from_args("--quiet --keepstub --recalcchecksum {input}")
                .recalc_checksum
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
        assert!(
            matches!(result, FlagPresetResult::ToolId(ref id) if id == "steamless-recalcchecksum")
        );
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
}
