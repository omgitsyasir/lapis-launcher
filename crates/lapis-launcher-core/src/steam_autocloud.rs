//! Recovers Steam Auto-Cloud saves that exist only in Steam's local cache
//! (`<Steam>/userdata/<account>/<appid>/ac/<root>/<path>/<files>`), copying missing files into
//! the real host save folder so Lapis can snapshot and upload them. Existing host files are
//! never overwritten.

use std::path::{Path, PathBuf};

use crate::host_scan::{expand_ufs_root, resolve_ufs_path};
use crate::steam_snapshot::UfsSaveRule;

/// Candidate Steam installation folders that contain a `userdata` directory.
pub fn steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for var in ["STEAM_PATH", "STEAM_DIR", "STEAM_HOME"] {
        if let Some(value) = std::env::var_os(var).filter(|v| !v.is_empty()) {
            roots.push(PathBuf::from(value));
        }
    }
    for var in ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"] {
        if let Some(value) = std::env::var_os(var).filter(|v| !v.is_empty()) {
            roots.push(PathBuf::from(value).join("Steam"));
        }
    }
    roots.push(PathBuf::from("C:/Steam"));
    roots.retain(|root| root.join("userdata").is_dir());
    roots.sort();
    roots.dedup();
    roots
}

/// Copies missing save files for `app_id` from Steam's local Auto-Cloud cache into the host
/// save folders resolved from `rules`. Returns how many files were copied.
pub fn recover_missing_saves(
    app_id: &str,
    rules: &[UfsSaveRule],
    install_dir: Option<&Path>,
) -> usize {
    if app_id.is_empty() || !app_id.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }
    let mut copied = 0;
    for steam in steam_roots() {
        copied += recover_from_root(&steam, app_id, rules, install_dir);
    }
    copied
}

fn recover_from_root(
    steam: &Path,
    app_id: &str,
    rules: &[UfsSaveRule],
    install_dir: Option<&Path>,
) -> usize {
    let Ok(accounts) = std::fs::read_dir(steam.join("userdata")) else {
        return 0;
    };
    let mut copied = 0;
    for account in accounts.flatten() {
        let ac = account.path().join(app_id).join("ac");
        if !ac.is_dir() {
            continue;
        }
        for rule in rules {
            let Some(relative) = relative_rule_dir(&rule.root, &rule.path) else {
                continue;
            };
            let source_dir = ac.join(&relative);
            if !source_dir.is_dir() {
                continue;
            }
            let Some(dest_dir) = resolve_ufs_path(&rule.root, &rule.path, install_dir) else {
                continue;
            };
            copied += copy_missing_matches(&source_dir, &dest_dir, &rule.pattern);
        }
    }
    copied
}

/// Root token plus safe relative segments under it (no traversal or tokens).
pub(crate) fn relative_rule_dir(root: &str, path: &str) -> Option<PathBuf> {
    let root = root.trim();
    if root.is_empty() || root == "." || root == ".." || root.contains(['/', '\\', ':', '{', '}']) {
        return None;
    }
    let mut out = PathBuf::from(root);
    for segment in path.replace('\\', "/").split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." || segment.contains(':') || segment.contains('{') {
            return None;
        }
        out.push(segment);
    }
    Some(out)
}

fn copy_missing_matches(source_dir: &Path, dest_dir: &Path, pattern: &str) -> usize {
    if pattern.is_empty() || pattern.contains(['/', '\\', '{', '}']) {
        return 0;
    }
    let Ok(entries) = std::fs::read_dir(source_dir) else {
        return 0;
    };
    let mut copied = 0;
    for entry in entries.flatten() {
        let source = entry.path();
        if !source.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !lapis_domain::glob_matches(pattern, &name, true) {
            continue;
        }
        let dest = dest_dir.join(&name);
        if dest.is_file() {
            continue;
        }
        if std::fs::create_dir_all(dest_dir).is_ok() && std::fs::copy(&source, &dest).is_ok() {
            copied += 1;
        }
    }
    copied
}

/// Resolves a UFS host directory for tests or diagnostics; `None` when the root is unknown.
pub fn host_rule_dir(root: &str, path: &str, install_dir: Option<&Path>) -> Option<PathBuf> {
    let base = expand_ufs_root(root, install_dir)?;
    let relative = relative_rule_dir(root, path)?;
    Some(base.join(relative.strip_prefix(root).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_rule_dir_rejects_unsafe_paths() {
        assert!(
            relative_rule_dir(
                "WinAppDataLocalLow",
                "Questing Goose Studio/Probably Stolen"
            )
            .is_some()
        );
        assert!(relative_rule_dir("WinAppDataLocalLow", "../escape").is_none());
        assert!(relative_rule_dir("WinAppDataLocalLow", "{Steam3AccountID}").is_none());
        assert!(relative_rule_dir("C:/Windows", "x").is_none());
    }

    #[test]
    fn recovers_saves_from_steam_userdata_ac_cache() {
        let base =
            std::env::temp_dir().join(format!("lapis-autocloud-root-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let steam = base.join("steam");
        let install = base.join("game");
        let ac = steam
            .join("userdata")
            .join("797439156")
            .join("4348910")
            .join("ac")
            .join("gameinstall")
            .join("Saves");
        std::fs::create_dir_all(&ac).expect("create ac dir");
        std::fs::create_dir_all(&install).expect("create install dir");
        std::fs::write(ac.join("save_0.es3"), b"save").expect("write save");
        std::fs::write(ac.join("ignore.txt"), b"no").expect("write other");
        let rules = [UfsSaveRule {
            root: "gameinstall".to_owned(),
            path: "Saves".to_owned(),
            pattern: "*.es3".to_owned(),
        }];
        assert_eq!(
            recover_from_root(&steam, "4348910", &rules, Some(&install)),
            1
        );
        assert_eq!(
            std::fs::read(install.join("Saves").join("save_0.es3")).expect("read copied"),
            b"save"
        );
        assert!(!install.join("Saves").join("ignore.txt").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn copy_missing_matches_only_copies_matching_missing_files() {
        let base =
            std::env::temp_dir().join(format!("lapis-autocloud-test-{}", std::process::id()));
        let src = base.join("src");
        let dst = base.join("dst");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&src).expect("create src");
        std::fs::create_dir_all(&dst).expect("create dst");
        std::fs::write(src.join("save_0.es3"), b"new").expect("write src");
        std::fs::write(src.join("other.txt"), b"no").expect("write other");
        std::fs::write(dst.join("SaveFile.es3"), b"old").expect("write dst");
        assert_eq!(copy_missing_matches(&src, &dst, "*.es3"), 1);
        assert_eq!(
            std::fs::read(dst.join("save_0.es3")).expect("read copied"),
            b"new"
        );
        assert_eq!(
            std::fs::read(dst.join("SaveFile.es3")).expect("read kept"),
            b"old"
        );
        assert!(!dst.join("other.txt").exists());
        assert_eq!(copy_missing_matches(&src, &dst, "*.es3"), 0);
        let _ = std::fs::remove_dir_all(&base);
    }
}
