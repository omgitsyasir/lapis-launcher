//! The folder a game is shared from. The engine keeps `.lapis-vanilla/tree.json` in every
//! install, and the receiving sidecar refuses any folder with a `.lapis-vanilla`, so a game is
//! shared from a mirror of its files without that folder. Files are hard linked when the
//! volume allows it, copied otherwise.

use std::fmt;
use std::io;
use std::path::Path;

use super::diskspace::free_bytes;

/// Room kept free on the mirror's volume on top of the copy.
const MARGIN: u64 = 256 * 1024 * 1024;

/// The copy fallback would not fit; carried inside an `io::Error`.
#[derive(Debug)]
pub struct NoSpace {
    pub need: u64,
    pub free: u64,
}

impl fmt::Display for NoSpace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Sharing this game needs about {} MB free on the launcher's drive, and only {} MB is free.",
            self.need / 1_000_000,
            self.free / 1_000_000
        )
    }
}

impl std::error::Error for NoSpace {}

/// The `NoSpace` inside an error from `build`, if that is what it is.
pub fn no_space(e: &io::Error) -> Option<&NoSpace> {
    e.get_ref()?.downcast_ref::<NoSpace>()
}

fn skipped(name: &std::ffi::OsStr) -> bool {
    name.to_string_lossy()
        .eq_ignore_ascii_case(".lapis-vanilla")
}

/// Hard links when the volume allows it; the first copy checks the free space once.
struct Mirror {
    size: u64,
    checked: bool,
}

impl Mirror {
    fn link_or_copy(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        if std::fs::hard_link(from, to).is_ok() {
            return Ok(());
        }
        if !self.checked {
            self.checked = true;
            let need = self.size.saturating_add(MARGIN);
            let free = to.parent().and_then(free_bytes);
            if let Some(free) = free.filter(|free| *free < need) {
                return Err(io::Error::other(NoSpace { need, free }));
            }
        }
        std::fs::copy(from, to).map(|_| ())
    }

    fn walk(&mut self, from: &Path, to: &Path, root: bool) -> io::Result<()> {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            if root && skipped(&entry.file_name()) {
                continue;
            }
            let kind = entry.file_type()?;
            let target = to.join(entry.file_name());
            if kind.is_dir() {
                self.walk(&entry.path(), &target, false)?;
            } else if kind.is_file() {
                self.link_or_copy(&entry.path(), &target)?;
            }
        }
        Ok(())
    }
}

/// Whether the mirror already at `to` is the one a record describes: same folder, same tree
/// hash, and the folder still there.
pub fn matches(
    to: &Path,
    recorded_path: &str,
    recorded_hash: Option<&str>,
    tree_hash: &str,
) -> bool {
    Path::new(recorded_path) == to && recorded_hash == Some(tree_hash) && to.is_dir()
}

/// Rebuilds `to` (inside `root`) as a mirror of `from`, whose files total `size` bytes.
pub fn build(root: &Path, from: &Path, to: &Path, size: u64) -> io::Result<()> {
    remove(root, to);
    let mut mirror = Mirror {
        size,
        checked: false,
    };
    mirror
        .walk(from, to, true)
        .inspect_err(|_| remove(root, to))
}

/// Deletes a mirror, but only one that really lives inside `root` (links resolved); a missing
/// one is fine. A hard link is only unlinked and a junction or symlink is removed, not followed.
pub fn remove(root: &Path, path: &Path) {
    let (Ok(root), Ok(real)) = (root.canonicalize(), path.canonicalize()) else {
        return;
    };
    if real == root || !real.starts_with(&root) {
        eprintln!("[p2p] refused to remove {}: not a mirror", path.display());
        return;
    }
    if let Err(e) = std::fs::remove_dir_all(&real) {
        if e.kind() != io::ErrorKind::NotFound {
            eprintln!("[p2p] could not remove {}: {e}", path.display());
        }
    }
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod tests;
