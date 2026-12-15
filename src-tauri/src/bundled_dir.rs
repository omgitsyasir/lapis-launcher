//! Where the extension zips the launcher ships are looked for.

use std::path::{Path, PathBuf};

/// The folder of bundled extension zips: `<resource_dir>/extensions` when it exists, else the
/// development folder when it exists, else none (nothing is installed, and that is no error).
pub fn pick_bundled_dir(
    resource_dir: Option<&Path>,
    dev_dir: Option<&Path>,
    is_dir: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    resource_dir
        .map(|dir| dir.join("extensions"))
        .filter(|dir| is_dir(dir))
        .or_else(|| dev_dir.filter(|dir| is_dir(dir)).map(Path::to_path_buf))
}

#[cfg(test)]
#[path = "bundled_dir_tests.rs"]
mod tests;
