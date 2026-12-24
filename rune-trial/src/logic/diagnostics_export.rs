//! Crash capture and redacted diagnostics bundle export (zip with logs, status, sanitized prefs).

use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use lapis_launcher_core::updates::CURRENT_VERSION;

use crate::logic::diagnostics::{format_log_report, redact};
use crate::logic::maintenance::crash_logs_dir;
use crate::logic::prefs::UiPrefs;
use crate::logic::profile_transfer::export_profile_json;
use crate::logic::routes::LogEntry;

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

/// The three newest crash reports in `folder`, redacted, as files for a bundle.
pub fn crash_reports(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let named = |name: &str| name.starts_with("crash-") && name.ends_with(".log");
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names: Vec<String> = files
        .filter_map(|f| f.file_name().into_string().ok())
        .filter(|name| named(name))
        .collect();
    // The time is in the name.
    names.sort();
    let newest = names.into_iter().rev().take(3);
    newest
        .filter_map(|name| {
            let text = std::fs::read_to_string(folder.join(&name)).ok()?;
            Some((format!("logs/{name}"), redact(&text).into_bytes()))
        })
        .collect()
}

/// The list of what a bundle holds.
pub fn manifest(files: &[(String, Vec<u8>)], now: DateTime<Utc>) -> (String, Vec<u8>) {
    let list: Vec<_> = files
        .iter()
        .map(|(name, bytes)| serde_json::json!({ "name": name, "bytes": bytes.len() }))
        .collect();
    let manifest = serde_json::json!({
        "schema": "lapis-diagnostics-v1",
        "generatedAt": now.to_rfc3339(),
        "version": CURRENT_VERSION,
        "redacted": true,
        "note": "Secrets, tokens and long absolute paths are redacted; prefs exclude the local API token.",
        "files": list,
    });
    ("manifest.json".into(), manifest.to_string().into_bytes())
}

/// What a bundle is made of, taken from the window's state before the slow part.
pub struct Report {
    pub status: Vec<String>,
    pub log: Vec<LogEntry>,
    pub prefs: UiPrefs,
    /// Where the crash reports lie and the bundle goes.
    pub data: Option<PathBuf>,
}

/// Writes the bundle and says where it is. Reads and packs files, so keep it off the window.
pub fn export_bundle(report: &Report) -> std::io::Result<PathBuf> {
    let now = Utc::now();
    let log = format_log_report(&report.log, "diagnostics bundle", now);
    let mut files = vec![
        ("diagnostics.log".to_string(), log.into_bytes()),
        (
            "status.txt".to_string(),
            redact(&report.status.join("\n")).into_bytes(),
        ),
        (
            "prefs.json".to_string(),
            export_profile_json(&report.prefs, None, false, now).into_bytes(),
        ),
    ];
    if let Some(dir) = &report.data {
        files.extend(crash_reports(&crash_logs_dir(dir)));
    }
    files.push(manifest(&files, now));
    let dir = report.data.clone().unwrap_or_else(std::env::temp_dir);
    let path = dir.join(format!(
        "lapis-diagnostics-{}.zip",
        now.format("%Y%m%d-%H%M%S")
    ));
    write_bundle_zip(&path, &files)?;
    Ok(path)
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

    #[test]
    fn an_exported_bundle_holds_crashes_but_no_token() {
        let dir = tempfile::tempdir().unwrap();
        let logs = dir.path().join("logs");
        std::fs::create_dir_all(&logs).unwrap();
        for name in ["crash-1.log", "crash-2.log", "crash-3.log", "crash-4.log"] {
            std::fs::write(logs.join(name), "boom").unwrap();
        }
        let report = Report {
            status: vec!["Version: 1".into()],
            log: Vec::new(),
            prefs: UiPrefs {
                api_token: Some("very-secret-value".into()),
                ..UiPrefs::default()
            },
            data: Some(dir.path().to_path_buf()),
        };
        let path = export_bundle(&report).unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        assert!(zip.by_name("logs/crash-4.log").is_ok());
        assert!(zip.by_name("logs/crash-1.log").is_err());
        let mut prefs = String::new();
        let mut file = zip.by_name("prefs.json").unwrap();
        std::io::Read::read_to_string(&mut file, &mut prefs).unwrap();
        assert!(!prefs.contains("very-secret-value"));
    }
}
