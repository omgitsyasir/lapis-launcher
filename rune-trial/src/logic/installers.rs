//! The installers kept in `<data>/updates`: which are the launcher's own, which one to go
//! back to, and which to delete.

use std::path::{Path, PathBuf};

use semver::Version;

const ENDING: &str = "-windows-x64-setup.exe";
/// The name the updater gives an installer whose release did not name one.
const FALLBACK: &str = "lapis-launcher-update-";

/// An installer of the launcher, by its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installer {
    pub version: Version,
    pub path: PathBuf,
}

/// The version in one of the launcher's own installer names; `None` for any other file.
pub fn version_in(name: &str) -> Option<Version> {
    let middle = match name.strip_prefix(FALLBACK) {
        Some(rest) => rest.strip_suffix(".exe")?,
        None => name.strip_prefix("lapis-launcher-")?.strip_suffix(ENDING)?,
    };
    let middle = middle.strip_prefix("gpui-").unwrap_or(middle);
    Version::parse(middle.strip_prefix('v').unwrap_or(middle)).ok()
}

/// Every installer of the launcher in `updates` and `updates/previous`, the newest first.
pub fn list(updates: &Path) -> Vec<Installer> {
    let mut found = Vec::new();
    for folder in [updates.to_path_buf(), updates.join("previous")] {
        let Ok(files) = std::fs::read_dir(folder) else {
            continue;
        };
        for file in files.flatten() {
            // A link is not followed: what it names is not ours.
            let plain = file.file_type().is_ok_and(|kind| kind.is_file());
            let version = file.file_name().to_str().and_then(version_in);
            if let Some(version) = version.filter(|_| plain) {
                found.push(Installer {
                    version,
                    path: file.path(),
                });
            }
        }
    }
    found.sort_by(|a, b| b.version.cmp(&a.version).then_with(|| a.path.cmp(&b.path)));
    found
}

/// The installer to go back to: the newest one older than the version that runs.
pub fn previous(updates: &Path, current: &str) -> Option<Installer> {
    let current = Version::parse(current).ok()?;
    list(updates).into_iter().find(|i| i.version < current)
}

/// Deletes the launcher's old installers and returns the bytes freed. Kept are the installer
/// of the version that runs, a newer one waiting to be installed, and the one before the
/// current; of each version only one file. No other file is touched.
pub fn prune(updates: &Path, current: &str) -> u64 {
    let Ok(current) = Version::parse(current) else {
        return 0;
    };
    let all = list(updates);
    let newest = all.first().map(|i| i.version.clone());
    let before = all.iter().find(|i| i.version < current);
    let before = before.map(|i| i.version.clone());
    let mut kept: Vec<Version> = Vec::new();
    let mut freed = 0;
    for installer in &all {
        let version = &installer.version;
        let wanted = *version == current || Some(version) == newest.as_ref();
        if (wanted || Some(version) == before.as_ref()) && !kept.contains(version) {
            kept.push(version.clone());
            continue;
        }
        let size = std::fs::metadata(&installer.path).map_or(0, |m| m.len());
        if std::fs::remove_file(&installer.path).is_ok() {
            freed += size;
        }
    }
    freed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(version: &str) -> String {
        format!("lapis-launcher-gpui-v{version}{ENDING}")
    }

    #[test]
    fn only_own_names_carry_a_version() {
        let name = "lapis-launcher-gpui-v0.1.8-pre.10-windows-x64-setup.exe";
        assert_eq!(version_in(name), Version::parse("0.1.8-pre.10").ok());
        assert!(version_in("lapis-launcher-v0.2.0-windows-x64-setup.exe").is_some());
        assert!(version_in("lapis-launcher-update-0.1.9.exe").is_some());
        for other in [
            "last-update.json",
            "setup.exe",
            "lapis-launcher-notes.exe",
            "lapis-launcher-gpui-v0.1.8-pre.10-windows-x64.zip",
        ] {
            assert_eq!(version_in(other), None, "{other}");
        }
    }

    #[test]
    fn old_copies_go_and_everything_else_stays() {
        let dir = tempfile::tempdir().unwrap();
        let updates = dir.path();
        let old = updates.join("previous");
        std::fs::create_dir_all(&old).unwrap();
        for version in ["0.1.8-pre.8", "0.1.8-pre.9", "0.1.8-pre.10", "0.1.8-pre.11"] {
            std::fs::write(updates.join(named(version)), "four").unwrap();
            std::fs::write(old.join(named(version)), "four").unwrap();
        }
        for other in ["last-update.json", "my-game-setup.exe", "previous/save.dat"] {
            std::fs::write(updates.join(other), "mine").unwrap();
        }
        let back = previous(updates, "0.1.8-pre.10").unwrap();
        assert_eq!(back.version.to_string(), "0.1.8-pre.9");
        assert_eq!(prune(updates, "0.1.8-pre.10"), 5 * 4);
        let left: Vec<String> = list(updates)
            .iter()
            .map(|i| i.version.to_string())
            .collect();
        assert_eq!(left, ["0.1.8-pre.11", "0.1.8-pre.10", "0.1.8-pre.9"]);
        assert!(previous(updates, "0.1.8-pre.10").is_some());
        for other in ["last-update.json", "my-game-setup.exe", "previous/save.dat"] {
            assert!(updates.join(other).exists(), "{other}");
        }
        assert_eq!(prune(updates, "0.1.8-pre.10"), 0);
    }

    #[test]
    fn nothing_to_go_back_to_without_an_older_one() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(named("0.1.8-pre.10")), "x").unwrap();
        assert_eq!(previous(dir.path(), "0.1.8-pre.10"), None);
    }
}
