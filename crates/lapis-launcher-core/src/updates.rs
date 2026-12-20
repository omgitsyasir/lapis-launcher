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

/// User-selectable update channel shown in `Settings → About`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateChannel {
    /// Full-visibility beta releases (e.g. `v0.1.4-beta.1`, published with `prerelease: false`).
    #[default]
    Beta,
    /// Cutting-edge prereleases (`gpui-v*` or GitHub prereleases).
    PreRelease,
}

impl UpdateChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Beta => "beta",
            Self::PreRelease => "pre-release",
        }
    }

    pub fn from_pref(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pre-release" | "prerelease" | "pre" => Self::PreRelease,
            _ => Self::Beta,
        }
    }
}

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
    #[serde(default)]
    pub installer_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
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
    #[serde(default)]
    assets: Vec<GitHubAsset>,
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

/// The retired Tauri launcher used unprefixed v0.2–v0.5 tags. A 0.1.x GPUI build must never
/// offer those as updates just because 0.5 sorts above 0.1 in SemVer.
fn is_retired_tauri_release(current: &Version, tag: &str, candidate: &Version) -> bool {
    let gpui_line = current.major == 0 && current.minor <= 1;
    let gpui_tag = tag.trim().starts_with("gpui-v");
    gpui_line && !gpui_tag && (candidate.major != 0 || candidate.minor > 1)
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
        if is_retired_tauri_release(&current, &release.tag_name, &ver) {
            continue;
        }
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
        let installer_url = release
            .assets
            .iter()
            .find(|a| {
                let n = a.name.to_ascii_lowercase();
                if cfg!(windows) {
                    n.ends_with("windows-x64-setup.exe") || n.ends_with(".exe")
                } else {
                    n.ends_with("linux-x64.tar.gz")
                }
            })
            .map(|a| a.browser_download_url.clone());
        UpdateInfo {
            version: ver.to_string(),
            current_version: current.to_string(),
            date: release.published_at,
            notes,
            html_url: release.html_url,
            prerelease: is_pre,
            installer_url,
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

/// Parses a GitHub Releases JSON array for an explicit [`UpdateChannel`].
pub fn parse_releases_for_channel(
    json_body: &str,
    current_version: &str,
    channel: UpdateChannel,
) -> Result<Option<UpdateInfo>, EngineError> {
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
        let is_gpui_tag = release.tag_name.trim().starts_with("gpui-v");
        let is_beta_tag = release.tag_name.trim().contains("-beta.");
        let accepted = match channel {
            // Beta follows non-prerelease releases (and v*-beta.* published with prerelease: false).
            UpdateChannel::Beta => !release.prerelease && (!is_gpui_tag || is_beta_tag),
            // Pre-release includes gpui-v* and GitHub prereleases.
            UpdateChannel::PreRelease => release.prerelease || is_gpui_tag,
        };
        if !accepted {
            continue;
        }
        let Some(ver) = parse_version_for_channel(&release.tag_name, false) else {
            continue;
        };
        if is_retired_tauri_release(&current, &release.tag_name, &ver) {
            continue;
        }
        if ver <= current {
            continue;
        }
        let replaces = best.as_ref().is_none_or(|(best_ver, _, _)| ver > *best_ver);
        if replaces {
            let is_pre = release.prerelease || !ver.pre.is_empty();
            best = Some((ver, release, is_pre));
        }
    }

    Ok(best.map(|(ver, release, is_pre)| {
        let notes = release
            .body
            .map(|b| b.trim().to_owned())
            .filter(|b| !b.is_empty());
        let installer_url = release
            .assets
            .iter()
            .find(|a| {
                let n = a.name.to_ascii_lowercase();
                if cfg!(windows) {
                    n.ends_with("windows-x64-setup.exe") || n.ends_with(".exe")
                } else {
                    n.ends_with("linux-x64.tar.gz")
                }
            })
            .map(|a| a.browser_download_url.clone());
        UpdateInfo {
            version: ver.to_string(),
            current_version: current.to_string(),
            date: release.published_at,
            notes,
            html_url: release.html_url,
            prerelease: is_pre,
            installer_url,
        }
    }))
}

fn fetch_releases_for_channel_blocking(
    channel: UpdateChannel,
) -> Result<Option<UpdateInfo>, EngineError> {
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
    parse_releases_for_channel(&body, CURRENT_VERSION, channel)
}

/// Checks GitHub Releases for a newer version matching the selected [`UpdateChannel`].
pub async fn check_update_for_channel(
    channel: UpdateChannel,
) -> Result<Option<UpdateInfo>, EngineError> {
    tokio::task::spawn_blocking(move || fetch_releases_for_channel_blocking(channel))
        .await
        .map_err(|err| check_error(&err.to_string()))?
}

/// Checks GitHub Releases for a newer version matching the current release channel.
pub async fn check_update() -> Result<Option<UpdateInfo>, EngineError> {
    tokio::task::spawn_blocking(fetch_releases_blocking)
        .await
        .map_err(|err| check_error(&err.to_string()))?
}

fn download_and_launch_blocking(
    url: String,
    version: String,
) -> Result<std::path::PathBuf, EngineError> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(180)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let user_agent = format!("lapis-launcher/{CURRENT_VERSION}");
    let mut response = agent
        .get(&url)
        .header("User-Agent", &user_agent)
        .call()
        .map_err(|err| engine_error("update.downloadFailed", format!("Download failed: {err}")))?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut response.body_mut().as_reader(), &mut bytes)
        .map_err(|err| engine_error("update.downloadFailed", format!("Read failed: {err}")))?;
    let safe_ver: String = version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
        .collect();
    let ext = if cfg!(windows) { "exe" } else { "tar.gz" };
    let dest = std::env::temp_dir().join(format!("lapis-launcher-update-{safe_ver}.{ext}"));
    std::fs::write(&dest, &bytes)
        .map_err(|err| engine_error("update.writeFailed", format!("Write failed: {err}")))?;
    if cfg!(windows) {
        std::process::Command::new(&dest).spawn().map_err(|err| {
            engine_error(
                "update.launchFailed",
                format!("Installer launch failed: {err}"),
            )
        })?;
    }
    Ok(dest)
}

/// Downloads the release installer to the temp directory and launches it.
pub async fn download_and_launch_update(
    url: String,
    version: String,
) -> Result<std::path::PathBuf, EngineError> {
    tokio::task::spawn_blocking(move || download_and_launch_blocking(url, version))
        .await
        .map_err(|err| {
            engine_error(
                "update.downloadFailed",
                format!("Download task failed: {err}"),
            )
        })?
}

#[cfg(test)]
#[path = "updates_tests.rs"]
mod tests;
