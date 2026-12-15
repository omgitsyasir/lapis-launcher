//! What the host asserts about the daemon's config on every start, and the one setting the
//! launcher keeps itself (the device name).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    #[serde(default)]
    device_name: Option<String>,
}

/// `<data_dir>/launcher/p2p-settings.json`.
pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join("launcher").join("p2p-settings.json")
}

fn load(path: &Path) -> Settings {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save_device_name(path: &Path, name: &str) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(&Settings {
        device_name: Some(name.to_owned()),
    })
    .map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    lapis_fs::write_atomic(path, &text).map_err(|e| e.to_string())
}

/// The OS host name, trimmed, or `Lapis device`.
pub fn host_name() -> String {
    let from_env = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok();
    let from_file = || std::fs::read_to_string("/etc/hostname").ok();
    from_env
        .or_else(from_file)
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Lapis device".to_owned())
}

/// The name the user chose; on the first run only, the host name, which is then kept.
pub fn device_name(path: &Path) -> String {
    if let Some(name) = load(path).device_name {
        return name;
    }
    let name = host_name();
    if let Err(e) = save_device_name(path, &name) {
        eprintln!("could not save the device name: {e}");
    }
    name
}

/// The `v1.config.set` calls made after every start, then the caller's extras. Setting
/// `transfer.directory` every start also moves an older install off its previous folder
/// (nothing in the old folder is touched).
pub fn config_calls(
    transfer_dir: &Path,
    name: &str,
    extra: &[(String, Value)],
) -> Vec<(String, Value)> {
    let mut calls = vec![
        ("device.name".to_owned(), json!(name)),
        ("mesh.enabled".to_owned(), json!(false)),
        ("proxy.enabled".to_owned(), json!(false)),
        ("control.http.enabled".to_owned(), json!(false)),
        (
            "transfer.directory".to_owned(),
            json!(transfer_dir.to_string_lossy()),
        ),
    ];
    calls.extend(extra.iter().cloned());
    calls
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::p2p::Scratch;

    #[test]
    fn the_baseline_turns_networking_extras_off_and_never_touches_trust() {
        let calls = config_calls(
            Path::new("sync-inbox"),
            "PC",
            &[("listen.addresses".to_owned(), json!([]))],
        );
        let paths: Vec<&str> = calls.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(
            paths,
            [
                "device.name",
                "mesh.enabled",
                "proxy.enabled",
                "control.http.enabled",
                "transfer.directory",
                "listen.addresses"
            ]
        );
        for forbidden in [
            "autoAccept",
            "allowAllTrusted",
            "roles",
            "relay",
            "discovery",
        ] {
            assert!(!paths.iter().any(|p| p.contains(forbidden)), "{forbidden}");
        }
        assert_eq!(calls[1].1, json!(false));
        assert_eq!(calls[4].1, json!("sync-inbox"));
    }

    #[test]
    fn the_host_name_is_used_once_then_the_users_choice_wins() -> Result<(), Box<dyn Error>> {
        let scratch = Scratch::new()?;
        let path = settings_path(&scratch.0);
        let first = device_name(&path);
        assert!(!first.is_empty());
        assert_eq!(device_name(&path), first);
        save_device_name(&path, "Ada's laptop")?;
        assert_eq!(device_name(&path), "Ada's laptop");
        Ok(())
    }
}
