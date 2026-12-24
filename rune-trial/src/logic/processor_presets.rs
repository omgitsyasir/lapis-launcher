//! Steamless flag presets, derived processor-tool variants, and user-saved custom presets.

use lapis_domain::{
    MAX_PROCESSOR_TIMEOUT_SECONDS, MAX_PROCESSOR_TOOLS, MIN_PROCESSOR_TIMEOUT_SECONDS,
    ProcessorSettings, ProcessorTool,
};
use serde::{Deserialize, Serialize};

/// Maximum user-saved custom presets kept in preferences.
pub const MAX_CUSTOM_PRESETS: usize = 16;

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
    if settings.tools.len() >= MAX_PROCESSOR_TOOLS {
        return Err(format!(
            "The engine allows at most {MAX_PROCESSOR_TOOLS} processor tools."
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
    clean.timeout_sec = clean
        .timeout_sec
        .clamp(MIN_PROCESSOR_TIMEOUT_SECONDS, MAX_PROCESSOR_TIMEOUT_SECONDS);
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
#[path = "processor_presets_tests.rs"]
mod tests;
