//! The installed launcher's extensions, read-only.

use std::path::PathBuf;

use rusqlite::{Connection, OpenFlags};

pub struct Extension {
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: String,
    pub enabled: bool,
    pub permissions: Vec<String>,
    pub problem: Option<String>,
}

/// The installed launcher's data folder. Debug builds follow `LAPIS_DATA_DIR`, as the engine does.
/// With `--portable` it lies beside the program.
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = crate::logic::prefs::portable_dir() {
        return Some(dir.to_path_buf());
    }
    let other = std::env::var_os("LAPIS_DATA_DIR").filter(|dir| !dir.is_empty());
    if let Some(dir) = other.filter(|_| cfg!(debug_assertions)) {
        return Some(PathBuf::from(dir));
    }
    // Tests never read the player's own library.
    if cfg!(test) {
        return None;
    }
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("dev.lapis.launcher-gpui"))
}

fn query(con: &Connection) -> rusqlite::Result<Vec<Extension>> {
    let mut rows = con.prepare(
        "SELECT id, display_name, version, kind, enabled, permissions, problem
         FROM extensions ORDER BY display_name",
    )?;
    let found = rows.query_map([], |r| {
        let permissions: String = r.get(5)?;
        Ok(Extension {
            id: r.get(0)?,
            name: r.get(1)?,
            version: r.get(2)?,
            kind: r.get(3)?,
            enabled: r.get::<_, i64>(4)? != 0,
            permissions: serde_json::from_str(&permissions).unwrap_or_default(),
            problem: r.get(6)?,
        })
    })?;
    found.collect()
}

pub fn load() -> Vec<Extension> {
    if crate::mode::mocked() {
        return Vec::new();
    }
    data_dir()
        .and_then(|d| {
            let db = d.join("records.db");
            Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()
        })
        .and_then(|c| query(&c).ok())
        .unwrap_or_default()
}
