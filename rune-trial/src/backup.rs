//! Copies of the library's database and the settings, one set for each version of the
//! launcher, made before that version first opens them.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};
use semver::Version;

/// So many versions keep their copies.
const KEPT: usize = 3;
const LIBRARY: &str = "records.db";
const SETTINGS: &str = "ui-prefs.json";

/// A consistent copy, whatever another connection is doing.
fn copy(library: &Path, to: &Path) -> Result<(), String> {
    let text = to.to_str().ok_or("the folder's name is not readable")?;
    let con = Connection::open_with_flags(library, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| e.to_string())?;
    con.execute("VACUUM INTO ?1", [text])
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Copies `data` into `backups/<version>` unless that is there already.
fn keep(data: &Path, backups: &Path, version: &str) -> Result<(), String> {
    let folder = backups.join(version);
    if folder.join(LIBRARY).exists() || !data.join(LIBRARY).exists() {
        return Ok(());
    }
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let settings = data.join(SETTINGS);
    if settings.exists() {
        std::fs::copy(&settings, folder.join(SETTINGS)).map_err(|e| e.to_string())?;
    }
    // Under its real name only once whole, so that half a copy is never taken for one.
    let half = folder.join("records.part");
    let _ = std::fs::remove_file(&half);
    copy(&data.join(LIBRARY), &half)?;
    std::fs::rename(&half, folder.join(LIBRARY)).map_err(|e| e.to_string())?;
    thin(backups, version);
    Ok(())
}

/// Deletes the copies of all but the newest versions, and never those of `current`. Only the
/// two files made here go; a folder with anything else in it stays.
fn thin(backups: &Path, current: &str) {
    let folders = std::fs::read_dir(backups).into_iter().flatten().flatten();
    let mut versions: Vec<Version> = folders
        .filter_map(|f| Version::parse(f.file_name().to_str()?).ok())
        .filter(|v| v.to_string() != current)
        .collect();
    versions.sort();
    versions.reverse();
    for old in versions.iter().skip(KEPT - 1) {
        let folder = backups.join(old.to_string());
        for file in [LIBRARY, SETTINGS] {
            let _ = std::fs::remove_file(folder.join(file));
        }
        let _ = std::fs::remove_dir(folder);
    }
}

/// Does nothing when this version made its copies before, or on a library that is a copy
/// itself. A failure does not stop the engine; it is only told.
pub fn once() {
    let own = std::env::var_os("LAPIS_DATA_DIR").is_none();
    let paths = || Some((crate::extensions::data_dir()?, crate::mode::own_dir()?));
    let Some((data, mine)) = paths().filter(|_| own && !crate::mode::mocked()) else {
        return;
    };
    let version = lapis_launcher_core::updates::CURRENT_VERSION;
    let backups: PathBuf = mine.join("backup");
    if let Err(error) = keep(&data, &backups, version) {
        eprintln!("the library's database could not be copied first: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_version_copies_once_and_three_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let (data, backups) = (dir.path().join("data"), dir.path().join("backup"));
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join(SETTINGS), "{}").unwrap();
        let con = Connection::open(data.join(LIBRARY)).unwrap();
        con.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE t(x); INSERT INTO t VALUES(7);")
            .unwrap();
        keep(&data, &backups, "0.1.8-pre.9").unwrap();
        con.execute("UPDATE t SET x = 8", []).unwrap();
        // A second start of the same version leaves the first copy alone.
        keep(&data, &backups, "0.1.8-pre.9").unwrap();
        let copied = Connection::open(backups.join("0.1.8-pre.9").join(LIBRARY)).unwrap();
        let x = copied.query_row("SELECT x FROM t", [], |r| r.get::<_, i64>(0));
        assert_eq!(x, Ok(7));
        drop(copied);
        assert!(backups.join("0.1.8-pre.9").join(SETTINGS).exists());

        for version in ["0.1.8-pre.10", "0.1.8", "0.2.0"] {
            keep(&data, &backups, version).unwrap();
        }
        assert!(!backups.join("0.1.8-pre.9").exists());
        // Going back to an old version keeps that version's own copy.
        keep(&data, &backups, "0.1.7").unwrap();
        for version in ["0.1.7", "0.1.8", "0.2.0"] {
            assert!(backups.join(version).join(LIBRARY).exists(), "{version}");
        }
    }

    #[test]
    fn a_library_that_cannot_be_read_leaves_no_copy() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(LIBRARY), "not a database at all").unwrap();
        let backups = dir.path().join("backup");
        assert!(keep(dir.path(), &backups, "1.0.0").is_err());
        assert!(!backups.join("1.0.0").join(LIBRARY).exists());
    }
}
