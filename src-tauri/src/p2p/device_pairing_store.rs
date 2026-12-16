//! What the "Add my device" flow remembers between daemon events: the pairing sessions that
//! were started as device pairs, and the devices that paired but were not promoted yet.
//! `<data_dir>/launcher/p2p/device-pairing.json`, written whole through a temp file and a rename.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// Every read-change-write takes this turn, whichever task asks.
static TURN: Mutex<()> = Mutex::new(());

/// How long a session is kept when the daemon's expiry cannot be read.
pub const FALLBACK_LIFETIME: u64 = 15 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub started_at: u64,
    pub expires_at: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    #[serde(default)]
    pub sessions: BTreeMap<String, Session>,
    /// Paired as a device, but the promotion failed: the peer is still `restricted`.
    #[serde(default)]
    pub unfinished: Vec<String>,
}

pub struct DeviceStore {
    path: PathBuf,
}

/// Seconds since the Unix epoch for `2026-01-31T12:00:00Z`, or `None` for any other shape.
pub fn parse_rfc3339(text: &str) -> Option<u64> {
    let text = text.trim().strip_suffix('Z')?;
    let (date, time) = text.split_once('T')?;
    let time = time.split('.').next()?;
    let mut d = date.split('-').map(|p| p.parse::<i64>());
    let (year, month, day) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let mut t = time.split(':').map(|p| p.parse::<i64>());
    let (hour, minute, second) = (t.next()?.ok()?, t.next()?.ok()?, t.next()?.ok()?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + hour * 3_600 + minute * 60 + second).ok()
}

impl DeviceStore {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            path: data_dir
                .join("launcher")
                .join("p2p")
                .join("device-pairing.json"),
        }
    }

    /// The file as it is at `now`: unreadable or missing is empty, expired sessions are gone.
    pub fn read(&self, now: u64) -> Data {
        let mut data: Data = std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        data.sessions.retain(|_, s| s.expires_at > now);
        data
    }

    fn write(&self, data: &Data) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?;
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        lapis_fs::write_atomic(&self.path, &bytes).map_err(|e| e.to_string())
    }

    /// Runs `edit` on the current data; the file is written only when it answers `true`.
    fn change(&self, now: u64, edit: impl FnOnce(&mut Data) -> bool) -> Result<bool, String> {
        let _turn = TURN
            .lock()
            .map_err(|_| "the device store is busy".to_owned())?;
        let mut data = self.read(now);
        let changed = edit(&mut data);
        if changed {
            self.write(&data)?;
        }
        Ok(changed)
    }

    /// Records a session that was started as a device pair.
    pub fn add_session(&self, id: &str, session: Session, now: u64) -> Result<(), String> {
        self.change(now, |d| {
            d.sessions.insert(id.to_owned(), session);
            true
        })
        .map(|_| ())
    }

    /// Removes the session; `true` only if it was recorded and had not expired.
    pub fn take_session(&self, id: &str, now: u64) -> Result<bool, String> {
        self.change(now, |d| d.sessions.remove(id).is_some())
    }

    pub fn add_unfinished(&self, device_id: &str, now: u64) -> Result<(), String> {
        self.change(now, |d| {
            if !d.unfinished.iter().any(|id| id == device_id) {
                d.unfinished.push(device_id.to_owned());
            }
            true
        })
        .map(|_| ())
    }

    /// `true` if the id was listed.
    pub fn remove_unfinished(&self, device_id: &str, now: u64) -> Result<bool, String> {
        self.change(now, |d| {
            let before = d.unfinished.len();
            d.unfinished.retain(|id| id != device_id);
            before != d.unfinished.len()
        })
    }
}

#[cfg(test)]
#[path = "device_pairing_store_tests.rs"]
mod tests;
