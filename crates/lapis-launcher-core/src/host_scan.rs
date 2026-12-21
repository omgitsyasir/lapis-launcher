//! Pass 2 read-only host scan: redistributables, existing save folders, and multi-variant
//! SteamID save detection. Never deletes or overwrites user saves.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::steam_snapshot::UfsSaveRule;

/// Result of scanning the local host for one game's runtime deps and existing saves.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HostScanReport {
    pub redistributables: Vec<RedistStatus>,
    pub discovered_saves: Vec<DiscoveredSave>,
}

/// Advisory status of a common game runtime DLL on Windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedistStatus {
    pub name: String,
    pub present: bool,
}

/// An existing save folder discovered from a UFS rule on this host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredSave {
    pub rule_root: String,
    pub resolved_path: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub newest_unix: Option<u64>,
    /// Numeric SteamID subdirectories detected inside this save folder (multi-variant hint).
    pub steam_id_dirs: Vec<String>,
}

const WINDOWS_REDISTS: &[(&str, &str)] = &[
    ("VC++ 2015–2022 (x64)", "vcruntime140.dll"),
    ("VC++ C++ Runtime", "msvcp140.dll"),
    ("DirectX Shader Compiler", "d3dcompiler_47.dll"),
    ("XInput (Controller)", "xinput1_4.dll"),
    ("Vulkan Runtime", "vulkan-1.dll"),
];

/// Runs a fast, read-only Pass 2 host scan for the given UFS save rules.
pub fn scan_host(save_rules: &[UfsSaveRule], install_dir: Option<&Path>) -> HostScanReport {
    let redistributables = scan_redists();
    let mut discovered_saves = Vec::new();
    for rule in save_rules {
        let Some(base) = expand_ufs_root(&rule.root, install_dir) else {
            continue;
        };
        let cleaned = clean_ufs_subpath(&rule.path);
        let target = if cleaned.is_empty() {
            base
        } else {
            base.join(cleaned)
        };
        if !target.is_dir() {
            continue;
        }
        let (file_count, total_bytes, newest_unix, steam_id_dirs) = inspect_save_dir(&target);
        if file_count > 0 || !steam_id_dirs.is_empty() {
            discovered_saves.push(DiscoveredSave {
                rule_root: rule.root.clone(),
                resolved_path: target.to_string_lossy().to_string(),
                file_count,
                total_bytes,
                newest_unix,
                steam_id_dirs,
            });
        }
    }
    HostScanReport {
        redistributables,
        discovered_saves,
    }
}

fn scan_redists() -> Vec<RedistStatus> {
    #[cfg(windows)]
    {
        let sys32 = std::env::var_os("SystemRoot")
            .map(|r| PathBuf::from(r).join("System32"))
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows\System32"));
        WINDOWS_REDISTS
            .iter()
            .map(|(name, dll)| RedistStatus {
                name: (*name).to_owned(),
                present: sys32.join(dll).is_file(),
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        let _ = WINDOWS_REDISTS;
        Vec::new()
    }
}

/// Resolves a Steam UFS `(root, path)` rule to a concrete host directory path.
pub fn resolve_ufs_path(root: &str, subpath: &str, install_dir: Option<&Path>) -> Option<PathBuf> {
    let base = expand_ufs_root(root, install_dir)?;
    let cleaned = clean_ufs_subpath(subpath);
    if cleaned.is_empty() {
        Some(base)
    } else {
        Some(base.join(cleaned))
    }
}

/// Resolves a Steam UFS root token (`WinAppDataRoaming`, etc.) to a host directory.
pub fn expand_ufs_root(root: &str, install_dir: Option<&Path>) -> Option<PathBuf> {
    let key = root.to_ascii_lowercase();
    match key.as_str() {
        "gameinstall" => install_dir.map(Path::to_path_buf),
        "winappdataroaming" => std::env::var_os("APPDATA").map(PathBuf::from),
        "winappdatalocal" => std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
        "winappdatalocallow" => std::env::var_os("USERPROFILE")
            .map(|u| PathBuf::from(u).join("AppData").join("LocalLow")),
        "winmydocuments" => {
            std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Documents"))
        }
        "winsavedgames" => {
            std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Saved Games"))
        }
        _ => None,
    }
}

fn clean_ufs_subpath(raw: &str) -> String {
    // Stop before any `{Steam3AccountID}` / `{64BitSteamID}` segment so we scan the parent
    // folder, and drop traversal/absolute prefixes so a rule can never escape its UFS root.
    let mut parts = Vec::new();
    for seg in raw.split(['/', '\\']) {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." || seg.contains(':') {
            break;
        }
        if seg.contains('{') && seg.contains('}') {
            break;
        }
        parts.push(seg);
    }
    parts.join(std::path::MAIN_SEPARATOR_STR)
}

fn inspect_save_dir(dir: &Path) -> (usize, u64, Option<u64>, Vec<String>) {
    let mut file_count = 0usize;
    let mut total_bytes = 0u64;
    let mut newest: Option<u64> = None;
    let mut steam_id_dirs = Vec::new();

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten().take(256) {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            if path.is_dir() {
                if (6..=20).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_digit()) {
                    steam_id_dirs.push(name);
                }
                if let Ok(sub) = std::fs::read_dir(&path) {
                    for s in sub.flatten().take(256) {
                        if let Ok(meta) = s.metadata()
                            && meta.is_file()
                        {
                            file_count += 1;
                            total_bytes = total_bytes.saturating_add(meta.len());
                            if let Ok(m) = meta.modified() {
                                let ts = m
                                    .duration_since(SystemTime::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                newest = Some(newest.map_or(ts, |prev| prev.max(ts)));
                            }
                        }
                    }
                }
            } else if let Ok(meta) = entry.metadata()
                && meta.is_file()
            {
                file_count += 1;
                total_bytes = total_bytes.saturating_add(meta.len());
                if let Ok(m) = meta.modified() {
                    let ts = m
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    newest = Some(newest.map_or(ts, |prev| prev.max(ts)));
                }
            }
        }
    }
    steam_id_dirs.sort();
    (file_count, total_bytes, newest, steam_id_dirs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_subpath_before_steam_id_placeholder() {
        assert_eq!(
            clean_ufs_subpath("Team Cherry/Hollow Knight Silksong/{Steam3AccountID}"),
            format!(
                "Team Cherry{}Hollow Knight Silksong",
                std::path::MAIN_SEPARATOR
            )
        );
        assert_eq!(clean_ufs_subpath("EldenRing/{64BitSteamID}"), "EldenRing");
    }

    #[test]
    fn subpath_cannot_escape_the_ufs_root() {
        assert_eq!(clean_ufs_subpath("../../Windows/System32"), "");
        assert_eq!(clean_ufs_subpath("Game/../../Secrets"), "Game");
        assert_eq!(clean_ufs_subpath("C:\\Windows\\System32"), "");
        assert_eq!(
            clean_ufs_subpath("./Game/./Saves"),
            format!("Game{}Saves", std::path::MAIN_SEPARATOR)
        );
    }
}
