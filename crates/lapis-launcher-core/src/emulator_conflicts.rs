//! Another Steam emulator's or crack's files in a game folder: replacing its library with
//! Lapis's own can make a pre-cracked game crash on start, so binding and launching are
//! refused while these are present.

use std::collections::BTreeSet;
use std::path::Path;

/// File names that belong to a third-party Steam emulator or crack (lowercased). A name is
/// either exact, or a prefix for a family of files (`Skidrow.ini`, `onlinefix64.dll`).
const EXACT: &[&str] = &["steam_emu.ini", "cream_api.ini"];
const PREFIXES: &[&str] = &[
    "skidrow",
    "onlinefix",
    "smartsteamemu",
    "coldclientloader",
    "steamclient_loader",
    "steamclient64.dll",
];
const SUFFIXES: &[&str] = &[".rne"];

fn marker(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    EXACT.contains(&lower.as_str())
        || PREFIXES.iter().any(|prefix| lower.starts_with(prefix))
        || SUFFIXES.iter().any(|suffix| lower.ends_with(suffix))
}

/// The folders to look in: the install root plus the folder of every library from the
/// probe (game-relative, `/` separated).
fn folders(libraries: &[String]) -> Vec<String> {
    let mut found = BTreeSet::new();
    found.insert(String::new());
    for library in libraries {
        let folder = match library.rsplit_once('/') {
            Some((dir, _)) => dir.to_owned(),
            None => String::new(),
        };
        found.insert(folder);
    }
    found.into_iter().collect()
}

/// Relative paths (install-relative, `/` separated, sorted) of foreign emulator or crack
/// files found in the install root and beside each replaced library.
pub fn scan(install_dir: &Path, libraries: &[String]) -> Vec<String> {
    let mut found = BTreeSet::new();
    for folder in folders(libraries) {
        let dir = if folder.is_empty() {
            install_dir.to_path_buf()
        } else {
            install_dir.join(folder.replace('/', std::path::MAIN_SEPARATOR_STR))
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) || !marker(&name) {
                continue;
            }
            let path = if folder.is_empty() {
                name
            } else {
                format!("{folder}/{name}")
            };
            found.insert(path);
        }
    }
    found.into_iter().collect()
}

#[cfg(test)]
#[path = "emulator_conflicts_tests.rs"]
mod tests;
