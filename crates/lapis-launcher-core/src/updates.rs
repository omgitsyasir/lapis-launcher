//! Pure-Rust beta-aware GitHub Releases update check.

use std::time::Duration;

use lapis_engine::EngineError;
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::error::engine_error;

/// The running launcher version from `Cargo.toml`.
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// GitHub Releases API endpoint (returns latest releases including prereleases).
pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/omgitsyasir/lapis-launcher/releases?per_page=30";

/// Application version and updater capability info exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub updater_enabled: bool,
    pub updater_note: Option<String>,
}

/// Information about a newer available release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    pub date: Option<String>,
    pub notes: Option<String>,
    pub html_url: String,
    pub prerelease: bool,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
    body: Option<String>,
    html_url: String,
}

/// Returns static application version and updater state.
pub fn app_info() -> AppInfo {
    AppInfo {
        version: CURRENT_VERSION.to_owned(),
        updater_enabled: true,
        updater_note: None,
    }
}

fn parse_version_for_channel(raw: &str, gpui_only: bool) -> Option<Version> {
    let trimmed = raw.trim();
    let stripped = if gpui_only {
        trimmed.strip_prefix("gpui-v")?
    } else {
        trimmed
            .strip_prefix("gpui-v")
            .or_else(|| trimmed.strip_prefix('v'))
            .or_else(|| trimmed.strip_prefix('V'))
            .unwrap_or(trimmed)
    };
    Version::parse(stripped).ok()
}

fn parse_version(raw: &str) -> Option<Version> {
    parse_version_for_channel(raw, false)
}

/// Parses a GitHub Releases JSON array, optionally including prereleases.
pub fn parse_releases_with_channel(
    json_body: &str,
    current_version: &str,
    include_prereleases: bool,
) -> Result<Option<UpdateInfo>, EngineError> {
    let gpui_only = current_version.contains("-gpui");
    let current = parse_version(current_version).ok_or_else(|| {
        engine_error(
            "update.checkFailed",
            format!("The update check failed: invalid current version {current_version}"),
        )
    })?;
    let releases: Vec<GitHubRelease> = serde_json::from_str(json_body).map_err(|err| {
        engine_error(
            "update.checkFailed",
            format!("The update check failed: {err}"),
        )
    })?;

    let mut best: Option<(Version, GitHubRelease, bool)> = None;
    for release in releases {
        if release.draft {
            continue;
        }
        let Some(ver) = parse_version_for_channel(&release.tag_name, gpui_only) else {
            continue;
        };
        let is_pre = release.prerelease || !ver.pre.is_empty();
        if !include_prereleases && is_pre {
            continue;
        }
        if ver <= current {
            continue;
        }
        let replaces = best.as_ref().is_none_or(|(best_ver, _, _)| ver > *best_ver);
        if replaces {
            best = Some((ver, release, is_pre));
        }
    }

    Ok(best.map(|(ver, release, is_pre)| {
        let notes = release
            .body
            .map(|b| b.trim().to_owned())
            .filter(|b| !b.is_empty());
        UpdateInfo {
            version: ver.to_string(),
            current_version: current.to_string(),
            date: release.published_at,
            notes,
            html_url: release.html_url,
            prerelease: is_pre,
        }
    }))
}

/// Parses a GitHub Releases JSON array, enabling prereleases automatically when `current_version`
/// is itself a prerelease.
pub fn parse_releases_json(
    json_body: &str,
    current_version: &str,
) -> Result<Option<UpdateInfo>, EngineError> {
    let current = parse_version(current_version).ok_or_else(|| {
        engine_error(
            "update.checkFailed",
            format!("The update check failed: invalid current version {current_version}"),
        )
    })?;
    parse_releases_with_channel(json_body, current_version, !current.pre.is_empty())
}

/// Maps a raw update check error message to an `EngineError`.
pub fn check_error(text: &str) -> EngineError {
    let lower = text.to_lowercase();
    if lower.contains("404")
        || lower.contains("not found")
        || lower.contains("could not fetch a valid release json")
    {
        return engine_error(
            "update.noRelease",
            "No published release yet. Check back after the next release.",
        );
    }
    engine_error(
        "update.checkFailed",
        format!("The update check failed: {text}"),
    )
}

fn fetch_releases_blocking() -> Result<Option<UpdateInfo>, EngineError> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let user_agent = format!("lapis-launcher/{CURRENT_VERSION}");
    let mut response = agent
        .get(RELEASES_API_URL)
        .header("User-Agent", &user_agent)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| match err {
            ureq::Error::StatusCode(404) => check_error("404 Not Found"),
            other => check_error(&other.to_string()),
        })?;
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|err| check_error(&err.to_string()))?;
    parse_releases_json(&body, CURRENT_VERSION)
}

/// Checks GitHub Releases for a newer version matching the current release channel.
pub async fn check_update() -> Result<Option<UpdateInfo>, EngineError> {
    tokio::task::spawn_blocking(fetch_releases_blocking)
        .await
        .map_err(|err| check_error(&err.to_string()))?
}

#[cfg(test)]
#[path = "updates_tests.rs"]
mod tests;
