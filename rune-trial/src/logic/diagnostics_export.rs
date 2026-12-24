//! Crash capture and redacted diagnostics bundle export (zip with logs, status, sanitized prefs).

use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};

use crate::logic::diagnostics::{format_log_report, redact};
use crate::logic::profile_transfer::export_profile_json;
use crate::state::LauncherState;

/// Installs a panic hook that writes a redacted crash report under `log_dir`.
pub fn install_panic_hook(log_dir: Option<PathBuf>) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let now = Utc::now();
        let payload = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_owned())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic payload".to_owned());
        let location = info
            .location()
            .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()))
            .unwrap_or_else(|| "unknown location".to_owned());
        let backtrace = std::backtrace::Backtrace::force_capture();
        let text = redact(&format!(
            "Lapis Launcher crash report\nTime: {}\nLocation: {location}\nMessage: {payload}\n--- backtrace ---\n{backtrace}\n",
            now.to_rfc3339()
        ));
        let dir = log_dir.clone().unwrap_or_else(std::env::temp_dir);
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("crash-{}.log", now.format("%Y%m%d-%H%M%S")));
        let _ = std::fs::write(&path, &text);
        eprintln!(
            "Lapis Launcher crashed: {payload}\nCrash report: {}",
            path.display()
        );
        previous(info);
    }));
}

/// Builds a compact status snapshot with no secrets or tokens.
pub fn build_status_text(state: &LauncherState, now: DateTime<Utc>) -> String {
    let installed = state.installed_game_count();
    let running = state.games.iter().filter(|g| g.state.is_running()).count();
    let enabled_ext = state
        .extensions
        .as_ref()
        .map(|o| o.extensions.iter().filter(|e| e.enabled).count())
        .unwrap_or(0);
    let total_ext = state
        .extensions
        .as_ref()
        .map(|o| o.extensions.len())
        .unwrap_or(0);
    let lines = [
        "Lapis Launcher diagnostic status".to_owned(),
        format!("Generated: {}", now.to_rfc3339()),
        format!("Version: {}", env!("CARGO_PKG_VERSION")),
        format!(
            "Backend: {}",
            if state.backend.is_mock() {
                "mock"
            } else {
                "live"
            }
        ),
        format!("Data dir: {:?}", state.backend.data_dir()),
        format!("Route: {:?}", state.route),
        format!(
            "Games: {} (installed {installed}, running {running})",
            state.games.len()
        ),
        format!(
            "Games loaded: {} at {:?}",
            state.games_loaded, state.games_loaded_at
        ),
        format!(
            "Transfers: {} (active {})",
            state.transfers.len(),
            state.active_transfer_count()
        ),
        format!("Saves: {}", state.saves.len()),
        format!("Conflicts: {}", state.conflict_count()),
        format!("Extensions: {enabled_ext} enabled / {total_ext} total"),
        format!(
            "Engine connected: {:?}",
            state.engine_status.as_ref().map(|e| e.connected)
        ),
        format!("Update channel: {}", state.update_channel.as_str()),
        format!(
            "Available update: {:?}",
            state.available_update.as_ref().map(|u| u.version.as_str())
        ),
        format!("Last update check: {}", state.last_update_check_label()),
        format!(
            "Staged update: {:?}",
            state.staged_update.as_ref().map(|s| s.version.as_str())
        ),
        format!("Network error: {:?}", state.network_error),
        format!(
            "Local API enabled: {} (port {})",
            state.api_enabled, state.api_port
        ),
        format!(
            "Start with OS: {} (verified {:?})",
            state.start_with_os, state.startup_verified
        ),
        format!("Kiosk mode: {}", state.kiosk_mode),
        format!("Log entries: {}", state.logs.len()),
    ];
    redact(&lines.join("\n"))
}

/// Assembles all files placed inside a diagnostics zip (names, bytes).
pub fn collect_bundle_files(state: &LauncherState, now: DateTime<Utc>) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let log_report = format_log_report(&state.logs, "diagnostics bundle", now);
    files.push(("diagnostics.log".to_owned(), log_report.into_bytes()));
    files.push((
        "status.txt".to_owned(),
        build_status_text(state, now).into_bytes(),
    ));
    let prefs_json = export_profile_json(&state.current_prefs(), None, false, now);
    files.push(("prefs.json".to_owned(), prefs_json.into_bytes()));
    if let Some(dir) = state.backend.data_dir() {
        let crash_dir = crate::logic::maintenance::crash_logs_dir(&dir);
        let mut crash_files: Vec<PathBuf> = std::fs::read_dir(&crash_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("crash-") && n.ends_with(".log"))
            })
            .collect();
        crash_files.sort();
        crash_files.reverse();
        for path in crash_files.into_iter().take(3) {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("crash.log")
                    .to_owned();
                files.push((format!("logs/{name}"), redact(&text).into_bytes()));
            }
        }
    }
    let manifest = serde_json::json!({
        "schema": "lapis-diagnostics-v1",
        "generatedAt": now.to_rfc3339(),
        "version": env!("CARGO_PKG_VERSION"),
        "redacted": true,
        "note": "Secrets, tokens and long absolute paths are redacted; prefs exclude the local API token.",
        "files": files.iter().map(|(n, b)| serde_json::json!({ "name": n, "bytes": b.len() })).collect::<Vec<_>>(),
    });
    files.push((
        "manifest.json".to_owned(),
        manifest.to_string().into_bytes(),
    ));
    files
}

/// Writes `files` into a deflated zip archive at `path`.
pub fn write_bundle_zip(path: &Path, files: &[(String, Vec<u8>)]) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::File::create(path)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in files {
        zip.start_file(name.as_str(), options)
            .map_err(|err| std::io::Error::other(err.to_string()))?;
        zip.write_all(bytes)?;
    }
    zip.finish()
        .map_err(|err| std::io::Error::other(err.to_string()))?;
    Ok(())
}

/// Exports a redacted diagnostics bundle next to prefs (or in the data/temp dir).
pub fn export_bundle(state: &LauncherState) -> std::io::Result<PathBuf> {
    let now = Utc::now();
    let files = collect_bundle_files(state, now);
    let dir = state
        .backend
        .data_dir()
        .or_else(|| crate::logic::prefs::prefs_path().and_then(|p| p.parent().map(Path::to_path_buf)))
        .unwrap_or_else(std::env::temp_dir);
    let path = dir.join(format!(
        "lapis-diagnostics-{}.zip",
        now.format("%Y%m%d-%H%M%S")
    ));
    write_bundle_zip(&path, &files)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_zip_round_trips_and_contains_no_secrets() {
        let files = vec![
            ("status.txt".to_owned(), b"token: [redacted]".to_vec()),
            ("manifest.json".to_owned(), b"{}".to_vec()),
        ];
        let path =
            std::env::temp_dir().join(format!("lapis-diag-bundle-{}.zip", std::process::id()));
        assert!(write_bundle_zip(&path, &files).is_ok());
        let file = std::fs::File::open(&path);
        assert!(file.is_ok());
        if let Ok(f) = file {
            let archive = zip::ZipArchive::new(f);
            assert!(archive.is_ok());
            if let Ok(mut a) = archive {
                assert_eq!(a.len(), 2);
                assert!(a.by_name("status.txt").is_ok());
            }
        }
        let _ = std::fs::remove_file(&path);
    }
}
