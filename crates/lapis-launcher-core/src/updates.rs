//! Pure-Rust beta-aware GitHub Releases update check.

use std::path::Path;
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
    /// Release asset file name of the installer (used to match `SHA256SUMS`).
    #[serde(default)]
    pub asset_name: Option<String>,
    /// Published SHA-256 hex digest for the installer asset, when available.
    #[serde(default)]
    pub checksum: Option<String>,
    /// Where the checksum came from (`GitHub asset digest` or `SHA256SUMS asset`).
    #[serde(default)]
    pub checksum_source: Option<String>,
    /// Release tag the update was found under.
    #[serde(default)]
    pub tag_name: Option<String>,
    /// URL of a published `SHA256SUMS` asset in the release, when present.
    #[serde(default)]
    pub checksum_manifest_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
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

    Ok(best.map(|(ver, release, is_pre)| build_update_info(&current, ver, release, is_pre)))
}

fn build_update_info(
    current: &Version,
    ver: Version,
    release: GitHubRelease,
    is_pre: bool,
) -> UpdateInfo {
    let notes = release
        .body
        .map(|b| b.trim().to_owned())
        .filter(|b| !b.is_empty());
    let installer = release.assets.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        if cfg!(windows) {
            n.ends_with("windows-x64-setup.exe") || n.ends_with(".exe")
        } else {
            n.ends_with("linux-x64.tar.gz")
        }
    });
    let installer_url = installer.map(|a| a.browser_download_url.clone());
    let asset_name = installer.map(|a| a.name.clone());
    let asset_digest = installer
        .and_then(|a| a.digest.as_deref())
        .and_then(crate::checksum::normalize_checksum);
    let checksum_source = asset_digest
        .as_ref()
        .map(|_| "GitHub asset digest".to_owned());
    let manifest_url = release
        .assets
        .iter()
        .find(|a| {
            let n = a.name.trim().to_ascii_lowercase();
            n == "sha256sums" || n == "sha256sums.txt"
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
        asset_name,
        checksum: asset_digest,
        checksum_source,
        tag_name: Some(release.tag_name),
        checksum_manifest_url: manifest_url,
    }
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

    Ok(best.map(|(ver, release, is_pre)| build_update_info(&current, ver, release, is_pre)))
}

fn make_agent(timeout_secs: u64) -> ureq::Agent {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_secs)))
        .build();
    ureq::Agent::new_with_config(config)
}

fn user_agent() -> String {
    format!("lapis-launcher/{CURRENT_VERSION}")
}

fn fetch_text(agent: &ureq::Agent, url: &str, accept: &str) -> Result<String, String> {
    let mut response = agent
        .get(url)
        .header("User-Agent", &user_agent())
        .header("Accept", accept)
        .call()
        .map_err(|err| err.to_string())?;
    response
        .body_mut()
        .read_to_string()
        .map_err(|err| err.to_string())
}

fn resolve_manifest_checksum(agent: &ureq::Agent, info: &mut UpdateInfo) {
    if info.checksum.is_some() {
        return;
    }
    let (Some(manifest_url), Some(asset_name)) =
        (info.checksum_manifest_url.clone(), info.asset_name.clone())
    else {
        return;
    };
    let Ok(text) = fetch_text(agent, &manifest_url, "text/plain") else {
        return;
    };
    let sums = crate::checksum::parse_sha256sums(&text);
    if let Some(digest) = crate::checksum::checksum_for_asset(&sums, &asset_name) {
        info.checksum = Some(digest);
        info.checksum_source = Some("SHA256SUMS asset".to_owned());
    }
}

fn fetch_releases_for_channel_blocking(
    channel: UpdateChannel,
) -> Result<Option<UpdateInfo>, EngineError> {
    let agent = make_agent(15);
    let body =
        fetch_text(&agent, RELEASES_API_URL, "application/vnd.github+json").map_err(|err| {
            if err.contains("404") {
                check_error("404 Not Found")
            } else {
                check_error(&err)
            }
        })?;
    let mut update = parse_releases_for_channel(&body, CURRENT_VERSION, channel)?;
    if let Some(info) = update.as_mut() {
        resolve_manifest_checksum(&agent, info);
    }
    Ok(update)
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

/// True when `channel` accepts a release tag/prerelease combination.
pub fn channel_accepts_tag(channel: UpdateChannel, tag: &str, prerelease: bool) -> bool {
    let is_gpui_tag = tag.trim().starts_with("gpui-v");
    let is_beta_tag = tag.trim().contains("-beta.");
    match channel {
        UpdateChannel::Beta => !prerelease && (!is_gpui_tag || is_beta_tag),
        UpdateChannel::PreRelease => prerelease || is_gpui_tag,
    }
}

/// Defense-in-depth guard run before staging/installing an update: blocks downgrades,
/// retired legacy (Tauri) tags, and releases that do not match the selected channel.
pub fn validate_update_candidate(
    current_version: &str,
    info: &UpdateInfo,
    channel: UpdateChannel,
) -> Result<(), EngineError> {
    let current = parse_version(current_version).ok_or_else(|| {
        engine_error(
            "update.guard",
            format!("Cannot verify update: invalid current version {current_version}"),
        )
    })?;
    let candidate = parse_version(&info.version).ok_or_else(|| {
        engine_error(
            "update.guard",
            format!(
                "Cannot verify update: invalid target version {}",
                info.version
            ),
        )
    })?;
    if let Some(tag) = info.tag_name.as_deref().filter(|t| !t.trim().is_empty()) {
        if is_retired_tauri_release(&current, tag, &candidate) {
            return Err(engine_error(
                "update.legacyBlocked",
                "Blocked: this is a retired legacy release tag and cannot be installed by Lapis Launcher.",
            ));
        }
        if !channel_accepts_tag(channel, tag, info.prerelease) {
            return Err(engine_error(
                "update.channelBlocked",
                format!(
                    "Blocked: release {tag} is not offered on the {} channel. Switch channel in Settings → About first.",
                    channel.as_str()
                ),
            ));
        }
    }
    if candidate <= current {
        return Err(engine_error(
            "update.downgradeBlocked",
            format!(
                "Blocked: v{} is not newer than the installed v{}. Automatic downgrades are disabled.",
                info.version, current_version
            ),
        ));
    }
    Ok(())
}

/// A verified installer downloaded into the updates staging folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StagedInstaller {
    pub version: String,
    pub path: std::path::PathBuf,
    pub asset_name: Option<String>,
    pub sha256: String,
    pub size_bytes: u64,
    pub verified: bool,
    pub previous_path: Option<std::path::PathBuf>,
    pub staged_at: String,
}

fn safe_stem(version: &str) -> String {
    version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
        .collect()
}

fn installer_file_name(info: &UpdateInfo, asset_name: &str) -> String {
    let base = asset_name.rsplit(['/', '\\']).next().unwrap_or(asset_name);
    let safe: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if safe.len() > 8 && safe.contains('.') {
        safe
    } else {
        let ext = if cfg!(windows) { "exe" } else { "tar.gz" };
        format!("lapis-launcher-update-{}.{ext}", safe_stem(&info.version))
    }
}

fn download_bytes(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>, EngineError> {
    let mut response = agent
        .get(url)
        .header("User-Agent", &user_agent())
        .call()
        .map_err(|err| engine_error("update.downloadFailed", format!("Download failed: {err}")))?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut response.body_mut().as_reader(), &mut bytes)
        .map_err(|err| engine_error("update.downloadFailed", format!("Read failed: {err}")))?;
    Ok(bytes)
}

fn rotate_previous(updates_dir: &Path, keep_name: &str) -> Option<std::path::PathBuf> {
    let entries = std::fs::read_dir(updates_dir).ok()?;
    let previous_dir = updates_dir.join("previous");
    let mut kept: Option<std::path::PathBuf> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !path.is_file() || name == keep_name || name.ends_with(".json") {
            continue;
        }
        let _ = std::fs::create_dir_all(&previous_dir);
        let dest = previous_dir.join(&name);
        let _ = std::fs::remove_file(&dest);
        if std::fs::copy(&path, &dest).is_ok() {
            kept = Some(dest);
        }
    }
    kept
}

fn stage_update_blocking(
    info: UpdateInfo,
    updates_dir: std::path::PathBuf,
) -> Result<StagedInstaller, EngineError> {
    let Some(url) = info.installer_url.clone() else {
        return Err(engine_error(
            "update.noInstaller",
            "This release has no installer asset for this platform.",
        ));
    };
    let Some(expected) = info
        .checksum
        .as_deref()
        .and_then(crate::checksum::normalize_checksum)
    else {
        return Err(engine_error(
            "update.checksumUnavailable",
            "Verification unavailable: this release publishes no SHA-256 checksum for its installer. Refusing to install automatically — open the release page to download manually.",
        ));
    };
    let agent = make_agent(180);
    let bytes = download_bytes(&agent, &url)?;
    let actual = crate::checksum::sha256_hex(&bytes);
    if actual != expected {
        return Err(engine_error(
            "update.checksumMismatch",
            format!(
                "Checksum mismatch: the downloaded installer hashed to {actual}, but the release published {expected}. The download was discarded."
            ),
        ));
    }
    std::fs::create_dir_all(&updates_dir)
        .map_err(|err| engine_error("update.writeFailed", format!("Write failed: {err}")))?;
    let file_name = installer_file_name(&info, info.asset_name.as_deref().unwrap_or(""));
    let previous = rotate_previous(&updates_dir, &file_name);
    let dest = updates_dir.join(&file_name);
    std::fs::write(&dest, &bytes)
        .map_err(|err| engine_error("update.writeFailed", format!("Write failed: {err}")))?;
    let staged = StagedInstaller {
        version: info.version.clone(),
        path: dest,
        asset_name: info.asset_name.clone(),
        sha256: actual,
        size_bytes: bytes.len() as u64,
        verified: true,
        previous_path: previous,
        staged_at: chrono::Utc::now().to_rfc3339(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&staged) {
        let _ = std::fs::write(updates_dir.join("last-update.json"), json);
    }
    Ok(staged)
}

/// Downloads the installer for `info`, verifies its SHA-256 against the published checksum,
/// and stages it under `updates_dir` without launching it. Previous installers are kept in
/// `<updates_dir>/previous/` for rollback.
pub async fn stage_update_installer(
    info: UpdateInfo,
    updates_dir: std::path::PathBuf,
) -> Result<StagedInstaller, EngineError> {
    tokio::task::spawn_blocking(move || stage_update_blocking(info, updates_dir))
        .await
        .map_err(|err| {
            engine_error(
                "update.downloadFailed",
                format!("Download task failed: {err}"),
            )
        })?
}

/// Launches an already staged installer on Windows; on other platforms the file is kept for
/// manual installation (returns `Ok(false)`).
pub async fn launch_staged_installer(path: std::path::PathBuf) -> Result<bool, EngineError> {
    tokio::task::spawn_blocking(move || launch_installer_blocking(&path))
        .await
        .map_err(|err| {
            engine_error(
                "update.launchFailed",
                format!("Installer launch task failed: {err}"),
            )
        })?
}

fn launch_installer_blocking(path: &std::path::Path) -> Result<bool, EngineError> {
    if !path.is_file() {
        return Err(engine_error(
            "update.launchFailed",
            "The staged installer file is missing. Download the update again.",
        ));
    }
    if cfg!(windows) {
        std::process::Command::new(path).spawn().map_err(|err| {
            engine_error(
                "update.launchFailed",
                format!("Installer launch failed: {err}"),
            )
        })?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Reads the last staged update record from `<updates_dir>/last-update.json`.
pub fn read_last_update_record(updates_dir: &Path) -> Option<StagedInstaller> {
    let bytes = std::fs::read(updates_dir.join("last-update.json")).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Newest installer retained in `<updates_dir>/previous/` for rollback, if any.
pub fn previous_installer(updates_dir: &Path) -> Option<std::path::PathBuf> {
    let dir = updates_dir.join("previous");
    let mut files: Vec<(std::time::SystemTime, std::path::PathBuf)> = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, path))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.into_iter().next().map(|(_, path)| path)
}

/// Launches the retained previous installer (rollback after a bad update).
pub async fn launch_previous_installer(
    updates_dir: std::path::PathBuf,
) -> Result<bool, EngineError> {
    let Some(path) = previous_installer(&updates_dir) else {
        return Err(engine_error(
            "update.noRollback",
            "No previous installer is kept yet. A previous installer is saved automatically the next time an update is staged.",
        ));
    };
    launch_staged_installer(path).await
}

#[cfg(test)]
#[path = "updates_tests.rs"]
mod tests;
