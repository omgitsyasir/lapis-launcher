//! One copy of the library's database, made before the trial first opens it for writing.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

/// A consistent copy, whatever another connection is doing. `None` when it failed.
fn copy(library: &Path, to: &Path) -> Option<()> {
    std::fs::create_dir_all(to.parent()?).ok()?;
    let con = Connection::open_with_flags(library, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    con.execute("VACUUM INTO ?1", [to.to_str()?]).ok()?;
    Some(())
}

/// Does nothing when the copy exists. A failed copy does not stop the engine: it runs the
/// same version as the installed launcher and changes the data the same way.
pub fn once() {
    let paths = || {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        let library = crate::extensions::data_dir()?.join("records.db");
        Some((
            library,
            local.join("dev.lapis.rune-trial/backup/records.db"),
        ))
    };
    let Some((library, to)) = paths() else { return };
    let own = std::env::var_os("LAPIS_DATA_DIR").is_none();
    if own && library.exists() && !to.exists() && copy(&library, &to).is_none() {
        eprintln!("the library's database could not be copied first");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_holds_the_same_rows() {
        let folder = std::env::temp_dir().join(format!("lapis-backup-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (from, to) = (folder.join("a.db"), folder.join("sub/b.db"));
        let con = Connection::open(&from).unwrap();
        con.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE t(x); INSERT INTO t VALUES(7);")
            .unwrap();
        assert!(copy(&from, &to).is_some());
        let copied = Connection::open(&to).unwrap();
        let x: i64 = copied
            .query_row("SELECT x FROM t", [], |r| r.get(0))
            .unwrap();
        assert_eq!(x, 7);
        drop((con, copied));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
