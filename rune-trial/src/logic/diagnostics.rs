//! Diagnostics helpers: log level classification, redaction, and report export.

use std::path::Path;

use chrono::{DateTime, Utc};

use crate::logic::routes::{LogEntry, LogLevel};

/// Classifies a log message into a coarse severity for filtering.
pub fn classify_level(message: &str) -> LogLevel {
    let lower = message.to_lowercase();
    if lower.contains("failed")
        || lower.contains("error")
        || lower.contains("panic")
        || lower.contains("denied")
    {
        LogLevel::Error
    } else if lower.contains("warn")
        || lower.contains("skipped")
        || lower.contains("disabled")
        || lower.contains("retry")
        || lower.contains("unsupported")
        || lower.contains("limit")
    {
        LogLevel::Warn
    } else {
        LogLevel::Info
    }
}

/// Redacts secrets and personal identifiers from diagnostic text.
pub fn redact(input: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in input.lines() {
        out.push(redact_line(line));
    }
    out.join("\n")
}

fn redact_line(line: &str) -> String {
    let lower = line.to_lowercase();
    let sensitive = lower.contains("token")
        || lower.contains("passphrase")
        || lower.contains("password")
        || lower.contains("secret")
        || lower.contains("authorization")
        || lower.contains("api_key")
        || lower.contains("bearer ");
    let mut result = if sensitive {
        let prefix = line.split([':', '=']).next().unwrap_or(line).trim();
        if prefix.is_empty() {
            "[redacted]".to_owned()
        } else {
            format!("{prefix}: [redacted]")
        }
    } else {
        line.to_owned()
    };
    result = redact_paths(&result);
    result
}

fn redact_paths(input: &str) -> String {
    // Collapse long absolute-looking paths to their final two components to avoid leaking user names.
    let mut out = String::with_capacity(input.len());
    let mut token = String::new();
    let flush = |token: &mut String, out: &mut String| {
        if token.is_empty() {
            return;
        }
        let is_path = (token.contains(":\\") || token.starts_with('/')) && token.len() > 18;
        if is_path {
            let normalized = token.replace('\\', "/");
            let parts: Vec<&str> = normalized.split('/').filter(|p| !p.is_empty()).collect();
            if parts.len() >= 2 {
                out.push_str("…/");
                out.push_str(parts[parts.len() - 2]);
                out.push('/');
                out.push_str(parts[parts.len() - 1]);
            } else {
                out.push('…');
            }
        } else {
            out.push_str(token);
        }
        token.clear();
    };
    for ch in input.chars() {
        if ch.is_whitespace() || ch == '"' || ch == '\'' {
            flush(&mut token, &mut out);
            out.push(ch);
        } else {
            token.push(ch);
        }
    }
    flush(&mut token, &mut out);
    out
}

/// Formats entries into a redacted diagnostics report with a timestamp header.
pub fn format_log_report(entries: &[LogEntry], header_note: &str, now: DateTime<Utc>) -> String {
    let mut out = String::new();
    out.push_str("Lapis Launcher diagnostic log\n");
    out.push_str(&format!("Generated: {}\n", now.to_rfc3339()));
    if !header_note.trim().is_empty() {
        out.push_str(&format!("Context: {}\n", redact(header_note.trim())));
    }
    out.push_str("---\n");
    for entry in entries {
        out.push_str(&format!(
            "[{}] [{}] {}\n",
            entry.at.format("%Y-%m-%d %H:%M:%S UTC"),
            entry.level.label().to_uppercase(),
            redact(&entry.message)
        ));
    }
    redact(&out)
}

/// Writes a redacted log report next to `prefs` (or to the temp dir as fallback).
pub fn export_log_file(
    entries: &[LogEntry],
    header_note: &str,
    prefs_dir: Option<&Path>,
    now: DateTime<Utc>,
) -> std::io::Result<std::path::PathBuf> {
    let dir = prefs_dir
        .map(Path::to_path_buf)
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!(
        "lapis-diagnostics-{}.log",
        now.format("%Y%m%d-%H%M%S")
    ));
    std::fs::write(&file, format_log_report(entries, header_note, now))?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_log_levels() {
        assert_eq!(classify_level("Sync failed: timeout"), LogLevel::Error);
        assert_eq!(classify_level("Transfer retry scheduled"), LogLevel::Warn);
        assert_eq!(classify_level("Started in mock mode"), LogLevel::Info);
    }

    #[test]
    fn redacts_secrets_and_long_paths() {
        let text = "Authorization: Bearer abc123\nOpened C:\\Users\\alice\\AppData\\Roaming\\Lapis\\launcher\\file.bin\nplain line";
        let redacted = redact(text);
        assert!(!redacted.contains("abc123"));
        assert!(!redacted.contains("alice"));
        assert!(redacted.contains("[redacted]"));
        assert!(redacted.contains("plain line"));
        assert!(redacted.contains("launcher/file.bin"));
    }

    #[test]
    fn report_contains_entries_and_export_writes_file() {
        let entries = vec![LogEntry {
            at: Utc::now(),
            level: LogLevel::Info,
            message: "Started".to_owned(),
        }];
        let report = format_log_report(&entries, "token=secret", Utc::now());
        assert!(report.contains("[INFO] Started"));
        assert!(!report.contains("secret"));

        let dir = std::env::temp_dir().join(format!("lapis-diag-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = export_log_file(&entries, "", Some(&dir), Utc::now());
        assert!(path.is_ok());
        if let Ok(p) = path {
            assert!(p.exists());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
