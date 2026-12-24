//! Launcher profile / config backup export & import (secrets are always excluded).

use chrono::{DateTime, Utc};
use lapis_launcher_core::Identity;
use serde::{Deserialize, Serialize};

use crate::logic::prefs::UiPrefs;

/// Schema tag for exported launcher profile/config backups.
pub const PROFILE_SCHEMA: &str = "lapis-profile-v1";

/// Exported launcher profile bundle (preferences + optional Steam identity; no secrets).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileBundle {
    pub schema: String,
    pub exported_at: String,
    pub prefs: UiPrefs,
    #[serde(default)]
    pub identity: Option<Identity>,
}

/// Removes secrets and machine/session-local fields from preferences before export/import.
pub fn sanitize_prefs(mut prefs: UiPrefs) -> UiPrefs {
    prefs.api_token = None;
    prefs.api_enabled = false;
    prefs.snoozed_update_version = None;
    prefs.last_update_check = None;
    prefs.ui_scale = crate::logic::prefs::clamp_ui_scale(prefs.ui_scale);
    prefs.poster_scale = crate::logic::prefs::clamp_poster_scale(prefs.poster_scale);
    prefs
}

/// Builds a pretty JSON profile/backup bundle. `api_token` is stripped even if set in `prefs`.
pub fn export_profile_json(
    prefs: &UiPrefs,
    identity: Option<&Identity>,
    include_identity: bool,
    now: DateTime<Utc>,
) -> String {
    let bundle = ProfileBundle {
        schema: PROFILE_SCHEMA.to_owned(),
        exported_at: now.to_rfc3339(),
        prefs: sanitize_prefs(prefs.clone()),
        identity: if include_identity {
            identity.cloned()
        } else {
            None
        },
    };
    serde_json::to_string_pretty(&bundle).unwrap_or_else(|_| "{}".to_owned())
}

/// Parses an exported bundle (or a bare `ui-prefs.json`), rejecting unknown schemas.
pub fn import_profile_json(raw: &str) -> Result<(UiPrefs, Option<Identity>), String> {
    if let Ok(bundle) = serde_json::from_str::<ProfileBundle>(raw) {
        if bundle.schema != PROFILE_SCHEMA {
            return Err(format!(
                "Unsupported profile schema `{}` (expected `{PROFILE_SCHEMA}`).",
                bundle.schema
            ));
        }
        return Ok((sanitize_prefs(bundle.prefs), bundle.identity));
    }
    if let Ok(prefs) = serde_json::from_str::<UiPrefs>(raw) {
        return Ok((sanitize_prefs(prefs), None));
    }
    Err(
        "Could not parse profile JSON. Expected a lapis-profile-v1 backup file or ui-prefs.json."
            .to_owned(),
    )
}

/// Default export/backup file name for a timestamp.
pub fn default_profile_file_name(now: DateTime<Utc>) -> String {
    format!("lapis-profile-{}.json", now.format("%Y%m%d-%H%M%S"))
}

/// Writes an exported profile bundle to `path`, creating parent folders.
pub fn write_profile_file(path: &std::path::Path, json: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, json)
}

/// Reads and parses a profile backup file from `path`.
pub fn read_profile_file(path: &std::path::Path) -> Result<(UiPrefs, Option<Identity>), String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|err| format!("Could not read {}: {err}", path.display()))?;
    import_profile_json(&raw)
}

#[cfg(test)]
#[path = "profile_transfer_tests.rs"]
mod tests;
