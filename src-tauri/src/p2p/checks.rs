//! Whether the daemon may run, and whether the file about to run is the one that was installed.
//! DESIGN 3(b) and 3(c).

use std::path::{Path, PathBuf};

use lapis_engine::{ApprovalState, ExtensionsOverview, RegistryDto};
use serde_json::Value;

pub const EXTENSION_ID: &str = "lapis-p2p";
pub const CAPABILITY: &str = "acquisition:p2p";
const MANIFEST_CAP: u64 = 1 << 20;

/// The installed package to run the daemon from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub folder: PathBuf,
    pub version: String,
}

/// A check failed; the daemon is not started and not retried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckError(pub String);

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CheckError {}

/// The daemon's manifest entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaemonFile {
    pub path: PathBuf,
    pub size: u64,
    pub blake3: String,
}

/// This OS as a package platform: `windows`, `macos` or `linux`.
pub fn platform() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// The program the manifest must name second on this OS.
pub fn daemon_entry() -> &'static str {
    if cfg!(windows) {
        "bin/lapis-p2p.exe"
    } else {
        "bin/lapis-p2p"
    }
}

/// `Some` exactly while the installed `lapis-p2p` is enabled, approved, usable and the one the
/// registry uses for `acquisition:p2p`, without a conflict.
pub fn eligible(overview: &ExtensionsOverview, registry: &RegistryDto) -> Option<Target> {
    let record = overview.extensions.iter().find(|e| e.id == EXTENSION_ID)?;
    let usable = record.enabled
        && record.approval == ApprovalState::Approved
        && record.problem.is_none()
        && record.provides.iter().any(|p| p == CAPABILITY);
    if !usable || registry.conflicts.iter().any(|c| c.key == CAPABILITY) {
        return None;
    }
    let entry = registry
        .acquisition
        .iter()
        .find(|c| c.key == CAPABILITY && c.extension_id == EXTENSION_ID)?;
    Some(Target {
        folder: entry.folder.clone(),
        version: entry.version.clone(),
    })
}

/// Reads the package manifest: `entryPoints[1]` must be the daemon and have a `files[]` entry.
pub fn check_manifest(folder: &Path) -> Result<DaemonFile, CheckError> {
    let fail = |m: &str| CheckError(m.to_owned());
    let path = folder.join("lapis-extension.json");
    let meta = std::fs::metadata(&path).map_err(|e| CheckError(format!("no manifest: {e}")))?;
    if meta.len() > MANIFEST_CAP {
        return Err(fail("the manifest is too large"));
    }
    let bytes = std::fs::read(&path).map_err(|e| CheckError(format!("no manifest: {e}")))?;
    let manifest: Value =
        serde_json::from_slice(&bytes).map_err(|e| CheckError(format!("bad manifest: {e}")))?;
    let entry = manifest
        .get("entryPoints")
        .and_then(Value::as_array)
        .and_then(|a| a.get(1))
        .and_then(Value::as_str)
        .ok_or_else(|| fail("the manifest has no daemon entry point"))?;
    if entry != daemon_entry() {
        return Err(CheckError(format!(
            "the daemon entry point is {entry}, expected {}",
            daemon_entry()
        )));
    }
    let listed = manifest
        .get("files")
        .and_then(Value::as_array)
        .and_then(|files| {
            files
                .iter()
                .find(|f| f.get("path").and_then(Value::as_str) == Some(entry))
        })
        .ok_or_else(|| fail("the daemon is not listed in the manifest files"))?;
    let size = listed.get("size").and_then(Value::as_u64);
    let blake3 = listed.get("blake3").and_then(Value::as_str);
    match (size, blake3) {
        (Some(size), Some(blake3)) => Ok(DaemonFile {
            path: folder.join(entry),
            size,
            blake3: blake3.to_ascii_lowercase(),
        }),
        _ => Err(fail("the daemon's manifest entry has no size or hash")),
    }
}

/// Hashes the file right before it is run. Blocking.
pub fn verify_daemon_file(file: &DaemonFile) -> Result<(), CheckError> {
    let (size, hash) = lapis_fs::hash_file(&file.path)
        .map_err(|e| CheckError(format!("cannot read the daemon: {e}")))?;
    if size != file.size || hash != file.blake3 {
        return Err(CheckError(
            "the daemon file does not match its manifest".to_owned(),
        ));
    }
    Ok(())
}

fn major_minor(version: &str) -> Option<(u32, u32)> {
    let mut parts = version.trim_start_matches('v').split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// `capabilities --json` / `v1.capabilities`: control API v1, version 0.1, tier standard and
/// the features this host relies on.
pub fn check_capabilities(report: &Value) -> Result<(), CheckError> {
    let bad = |m: String| Err(CheckError(m));
    let api = report
        .pointer("/protocols/controlApi")
        .and_then(Value::as_str);
    if api != Some("v1") {
        return bad(format!("control API {api:?} is not v1"));
    }
    let version = report.get("version").and_then(Value::as_str).unwrap_or("");
    if major_minor(version) != Some((0, 1)) {
        return bad(format!("daemon version {version:?} is not 0.1.x"));
    }
    let tier = report.get("tier").and_then(Value::as_str).unwrap_or("");
    if tier != "standard" {
        return bad(format!("daemon tier {tier:?} is not standard"));
    }
    let features: Vec<&str> = report
        .get("features")
        .and_then(Value::as_array)
        .map(|all| {
            all.iter()
                .filter_map(|f| f.get("name").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    for needed in ["transfer", "transfer.multisource", "pairing", "roles"] {
        if !features.contains(&needed) {
            return bad(format!("the daemon lacks the {needed} feature"));
        }
    }
    Ok(())
}

/// Unix sockets cannot have paths of 104 bytes or more. A long home is reached through a
/// symlink under `$XDG_RUNTIME_DIR/dev.lapis.launcher/p2p`, which is then passed as `--home`.
#[cfg(unix)]
pub fn socket_home(home: &Path, runtime_dir: Option<&Path>) -> Result<PathBuf, CheckError> {
    let socket = home.join("lapis").join("control.sock");
    if socket.as_os_str().len() < 100 {
        return Ok(home.to_path_buf());
    }
    let runtime = runtime_dir.ok_or_else(|| CheckError("data folder path too long".to_owned()))?;
    let link = runtime.join("dev.lapis.launcher").join("p2p");
    let io = |e: std::io::Error| CheckError(format!("cannot link the data folder: {e}"));
    if let Some(parent) = link.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    match std::fs::read_link(&link) {
        Ok(target) if target == home => return Ok(link),
        Ok(_) => std::fs::remove_file(&link).map_err(io)?,
        Err(_) => {}
    }
    std::os::unix::fs::symlink(home, &link).map_err(io)?;
    Ok(link)
}

#[cfg(not(unix))]
pub fn socket_home(home: &Path, _runtime_dir: Option<&Path>) -> Result<PathBuf, CheckError> {
    Ok(home.to_path_buf())
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
