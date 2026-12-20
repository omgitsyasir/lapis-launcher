//! Parsing and validation for `bundled-extensions.json`.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::XtaskError;

/// Target platform suffix for bundled extension release assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Linux,
}

impl Platform {
    /// Detects the host OS platform for extension asset selection.
    pub fn current() -> Result<Self, XtaskError> {
        if cfg!(target_os = "windows") {
            Ok(Self::Windows)
        } else if cfg!(target_os = "linux") {
            Ok(Self::Linux)
        } else {
            Err(XtaskError::Usage(
                "unsupported host OS; pass --platform windows|linux".to_owned(),
            ))
        }
    }

    /// Parses `--platform` CLI values.
    pub fn parse(value: &str) -> Result<Self, XtaskError> {
        match value {
            "windows" => Ok(Self::Windows),
            "linux" => Ok(Self::Linux),
            other => Err(XtaskError::Usage(format!(
                "invalid --platform '{other}' (expected 'windows' or 'linux')"
            ))),
        }
    }

    /// Release zip filename published on GitHub for this platform.
    pub fn asset_name(self) -> &'static str {
        match self {
            Self::Windows => "lapis-extension-windows.zip",
            Self::Linux => "lapis-extension-linux.zip",
        }
    }
}

/// One pinned official extension entry from `bundled-extensions.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Pin {
    pub id: String,
    pub repo: String,
    pub tag: String,
}

#[derive(Debug, Deserialize)]
struct RawPinFile {
    version: Option<u32>,
    extensions: Option<Vec<RawPin>>,
}

#[derive(Debug, Deserialize)]
struct RawPin {
    id: Option<String>,
    repo: Option<String>,
    tag: Option<String>,
}

/// Reads and validates a `bundled-extensions.json` pin file.
pub fn load_and_validate_pins(path: &Path) -> Result<Vec<Pin>, XtaskError> {
    let raw = fs::read_to_string(path).map_err(|source| XtaskError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_pins_json(&raw, path)
}

/// Parses and validates `bundled-extensions.json` text.
pub fn parse_pins_json(raw: &str, path: &Path) -> Result<Vec<Pin>, XtaskError> {
    let doc: RawPinFile = serde_json::from_str(raw).map_err(|source| XtaskError::Json {
        path: path.to_path_buf(),
        source,
    })?;

    let mut problems = Vec::new();
    if doc.version != Some(1) {
        problems.push(format!("version must be 1, got {:?}", doc.version));
    }

    let mut pins = Vec::new();
    match doc.extensions {
        Some(entries) if !entries.is_empty() => {
            let mut seen = HashSet::new();
            for (idx, entry) in entries.into_iter().enumerate() {
                validate_entry(idx, entry, &mut seen, &mut problems, &mut pins);
            }
        }
        _ => problems.push("extensions must be a non-empty array".to_owned()),
    }

    if !problems.is_empty() {
        let joined = problems
            .into_iter()
            .map(|p| format!("- {p}"))
            .collect::<Vec<_>>()
            .join("\n");
        return Err(XtaskError::Validation(joined));
    }

    Ok(pins)
}

fn validate_entry(
    idx: usize,
    entry: RawPin,
    seen: &mut HashSet<String>,
    problems: &mut Vec<String>,
    out: &mut Vec<Pin>,
) {
    let where_ctx = format!("extensions[{idx}]");
    let id = entry.id.unwrap_or_default();
    let repo = entry.repo.unwrap_or_default();
    let tag = entry.tag.unwrap_or_default();

    if !is_valid_id(&id) {
        problems.push(format!("{where_ctx}: invalid id '{id}'"));
    } else if !seen.insert(id.clone()) {
        problems.push(format!("{where_ctx}: duplicate id '{id}'"));
    }

    if !is_valid_repo(&repo) {
        problems.push(format!(
            "{where_ctx}: repo must be owner/name, got '{repo}'"
        ));
    }

    if tag.trim().is_empty() {
        problems.push(format!("{where_ctx}: tag is missing"));
    }

    out.push(Pin { id, repo, tag });
}

fn is_valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_valid_repo(repo: &str) -> bool {
    let Some((owner, name)) = repo.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && !name.is_empty()
        && !name.contains('/')
        && owner.chars().all(is_repo_char)
        && name.chars().all(is_repo_char)
}

fn is_repo_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')
}

/// Builds the GitHub release asset download URL for a pin and platform.
pub fn release_zip_url(pin: &Pin, platform: Platform) -> String {
    let encoded_tag = percent_encode_segment(&pin.tag);
    let asset = platform.asset_name();
    format!(
        "https://github.com/{}/releases/download/{encoded_tag}/{asset}",
        pin.repo
    )
}

fn percent_encode_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_pins() -> Result<(), Box<dyn std::error::Error>> {
        let json = r#"{
            "version": 1,
            "extensions": [
                { "id": "lapis-hud", "repo": "omgitsyasir/lapis-hud", "tag": "v0.2.0-beta.1" }
            ]
        }"#;
        let pins = parse_pins_json(json, Path::new("bundled-extensions.json"))?;
        assert_eq!(pins.len(), 1);
        assert_eq!(
            release_zip_url(&pins[0], Platform::Windows),
            "https://github.com/omgitsyasir/lapis-hud/releases/download/v0.2.0-beta.1/lapis-extension-windows.zip"
        );
        Ok(())
    }

    #[test]
    fn rejects_bad_version_and_duplicate_id() {
        let json = r#"{
            "version": 2,
            "extensions": [
                { "id": "lapis-hud", "repo": "omgitsyasir/lapis-hud", "tag": "v1" },
                { "id": "lapis-hud", "repo": "bad", "tag": "" }
            ]
        }"#;
        let Err(err) = parse_pins_json(json, Path::new("bundled-extensions.json")) else {
            panic!("expected invalid pin file to be rejected");
        };
        let msg = err.to_string();
        assert!(msg.contains("version must be 1"));
        assert!(msg.contains("duplicate id"));
        assert!(msg.contains("repo must be owner/name"));
        assert!(msg.contains("tag is missing"));
    }
}
