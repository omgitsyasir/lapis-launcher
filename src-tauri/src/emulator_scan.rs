//! Finding the folders that hold the library an emulator replaces. The emulator's settings
//! are read beside that library, so each such folder gets its own files.

use std::collections::BTreeSet;
use std::path::Path;

use lapis_engine::EngineError;

use crate::library_edit::error;

const MAX_DEPTH: usize = 8;
const MAX_ENTRIES: usize = 20_000;
pub const MAX_DIRS: usize = 16;

/// What Lapis keeps in a game folder; never searched.
fn is_lapis_folder(name: &str) -> bool {
    name.to_lowercase().starts_with(".lapis")
}

/// Folders of `install_dir`, relative with `/` (empty for the root), that hold a file named
/// like one of `targets`. Links are not followed. A walk that runs out of budget keeps what
/// it found.
pub fn find_target_dirs(
    install_dir: &Path,
    targets: &[String],
) -> Result<Vec<String>, EngineError> {
    let wanted: Vec<String> = targets.iter().map(|t| t.to_lowercase()).collect();
    let mut found = BTreeSet::new();
    let mut visited = 0usize;
    let mut stack = vec![(install_dir.to_path_buf(), String::new(), 0usize)];
    'walk: while let Some((dir, relative, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            visited += 1;
            if visited > MAX_ENTRIES {
                break 'walk;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().into_owned();
            if kind.is_dir() && depth < MAX_DEPTH && !is_lapis_folder(&name) {
                let below = if relative.is_empty() {
                    name
                } else {
                    format!("{relative}/{name}")
                };
                stack.push((entry.path(), below, depth + 1));
            } else if kind.is_file() && wanted.contains(&name.to_lowercase()) {
                found.insert(relative.clone());
            }
        }
    }
    if found.is_empty() {
        return Err(error(
            "emulator.noTarget",
            "This game has no Steam API library for the emulator to replace.",
        ));
    }
    if found.len() > MAX_DIRS {
        return Err(error(
            "emulator.tooManyTargets",
            "This game has too many folders with a Steam API library to bind safely.",
        ));
    }
    Ok(found.into_iter().collect())
}

#[cfg(test)]
#[path = "emulator_scan_tests.rs"]
mod tests;
