//! `<dataDir>/daemon.json`, which tells the extension's sidecar where the daemon is.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::process::StartedInfo;

pub fn path(extension_data: &Path) -> PathBuf {
    extension_data.join("daemon.json")
}

/// Seconds since the Unix epoch.
pub fn epoch_secs(now: SystemTime) -> u64 {
    now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `2026-01-31T12:00:00Z` for a count of seconds since the epoch.
pub fn rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    // Civil date from a day count (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// Fields (v 1): `controlAddress`, `deviceId`, `version`, `pid`, `startedAt`, and
/// `transferDirectory` (the absolute sync inbox the sidecar scans for `lapis-sync-*`).
pub fn write(
    extension_data: &Path,
    info: &StartedInfo,
    pid: Option<u32>,
    transfer_dir: &Path,
) -> Result<(), String> {
    let file = json!({
        "v": 1,
        "controlAddress": info.control_address,
        "deviceId": info.device_id,
        "version": info.version,
        "pid": pid,
        "startedAt": rfc3339(epoch_secs(SystemTime::now())),
        "transferDirectory": transfer_dir.to_string_lossy(),
    });
    std::fs::create_dir_all(extension_data).map_err(|e| e.to_string())?;
    lapis_fs::write_atomic(&path(extension_data), file.to_string().as_bytes())
        .map_err(|e| e.to_string())
}

/// A missing file is fine.
pub fn delete(extension_data: &Path) {
    if let Err(e) = lapis_fs::remove_file_if_exists(&path(extension_data)) {
        eprintln!("could not remove daemon.json: {e}");
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::p2p::Scratch;

    #[test]
    fn dates_are_formatted_in_utc() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_709_210_096), "2024-02-29T12:34:56Z");
        assert_eq!(rfc3339(4_102_444_799), "2099-12-31T23:59:59Z");
    }

    #[test]
    fn the_file_is_written_whole_and_deleted() -> Result<(), Box<dyn Error>> {
        let scratch = Scratch::new()?;
        let info = StartedInfo {
            control_address: "pipe".to_owned(),
            device_id: "DEV".to_owned(),
            version: "v0.1.0".to_owned(),
        };
        write(&scratch.0, &info, Some(7), Path::new("sync-inbox"))?;
        let text = std::fs::read_to_string(path(&scratch.0))?;
        let value: serde_json::Value = serde_json::from_str(&text)?;
        assert_eq!(value["v"], 1);
        assert_eq!(value["controlAddress"], "pipe");
        assert_eq!(value["deviceId"], "DEV");
        assert_eq!(value["pid"], 7);
        assert_eq!(value["transferDirectory"], "sync-inbox");
        assert!(value["startedAt"]
            .as_str()
            .is_some_and(|t| t.ends_with('Z')));
        delete(&scratch.0);
        delete(&scratch.0);
        assert!(!path(&scratch.0).exists());
        Ok(())
    }
}
