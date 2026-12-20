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

fn pick_default_bundled_dir(
    exe_dir: Option<&Path>,
    workspace_root: Option<&Path>,
    is_debug: bool,
    is_dir: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let resource_dir = exe_dir.and_then(|dir| {
        [dir.join("resources"), dir.to_path_buf()]
            .into_iter()
            .find(|candidate| is_dir(&candidate.join("extensions")))
    });
    let dev_dir = if is_debug {
        workspace_root.and_then(|root| {
            [
                root.join("resources").join("extensions"),
                root.join("src-tauri").join("resources").join("extensions"),
            ]
            .into_iter()
            .find(|candidate| is_dir(candidate))
        })
    } else {
        None
    };
    pick_bundled_dir(resource_dir.as_deref(), dev_dir.as_deref(), is_dir)
}

/// Resolves the bundled extensions folder next to the executable, or in the workspace when
/// running a debug build.
pub fn default_bundled_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent);
    pick_default_bundled_dir(
        exe_dir.as_deref(),
        workspace_root,
        cfg!(debug_assertions),
        |path| path.is_dir(),
    )
}

#[cfg(test)]
#[path = "bundled_dir_tests.rs"]
mod tests;
