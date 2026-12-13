//! The pure parts of installing extensions: turning what the window sends into engine
//! options, checking a file path, and refusing to enable what is not approved.

use std::path::PathBuf;

use lapis_engine::{
    ApprovalState, EngineError, ExtensionsOverview, InstallOptions, InstalledExtension,
};
use serde::Deserialize;

use crate::library_edit::error;

/// Where to install from: `owner/repo`, plus which release. There is no token field on
/// purpose: private repositories are not offered here.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallSourceDto {
    pub repo: String,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub tag_prefix: Option<String>,
}

fn clean(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
}

impl InstallSourceDto {
    /// The repository, trimmed.
    pub fn repo(&self) -> String {
        self.repo.trim().to_owned()
    }

    pub fn options(&self) -> InstallOptions {
        InstallOptions {
            tag: clean(self.tag.clone()),
            tag_prefix: clean(self.tag_prefix.clone()),
            asset_pattern: None,
            github_token: None,
        }
    }
}

/// A path that names a `.zip` file (the file itself is checked by the engine).
pub fn check_zip_path(path: &str) -> Result<PathBuf, EngineError> {
    let trimmed = path.trim();
    let bad = |message: &str| error("extension.badArchive", message);
    if trimmed.is_empty() {
        return Err(bad("Choose a .zip file to install."));
    }
    let path = PathBuf::from(trimmed);
    let is_zip = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if is_zip {
        Ok(path)
    } else {
        Err(bad("That is not a .zip file."))
    }
}

/// The fingerprint a person compares with the publisher's; `None` for a bad key.
pub fn fingerprint(key: &str) -> Option<String> {
    lapis_extensions::publisher_fingerprint(key.trim())
}

/// Enabling needs an approved build (or one that carries only data). Disabling is always fine.
pub fn ensure_enableable(
    overview: &ExtensionsOverview,
    id: &str,
    enabled: bool,
) -> Result<(), EngineError> {
    if !enabled {
        return Ok(());
    }
    match overview.extensions.iter().find(|e| e.id == id) {
        Some(extension) => ensure_usable(extension),
        // Not installed: the engine reports that itself.
        None => Ok(()),
    }
}

pub fn ensure_usable(extension: &InstalledExtension) -> Result<(), EngineError> {
    match extension.approval {
        ApprovalState::Approved | ApprovalState::NotRequired => Ok(()),
        _ => Err(error(
            "extension.notUsable",
            &extension
                .problem
                .clone()
                .unwrap_or_else(|| "Approve this version before enabling it.".to_owned()),
        )),
    }
}

#[cfg(test)]
#[path = "extension_install_tests.rs"]
mod tests;
