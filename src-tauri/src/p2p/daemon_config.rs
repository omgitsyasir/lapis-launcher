//! The lapis-p2p daemon's address in the config of the extensions that talk to it
//! (`daemon.controlAddress`). Core restarts a running sidecar when its config changes.

use serde_json::{json, Map, Value};

use super::daemon_file;
use super::host::P2pHost;

/// The friends transport.
pub const FRIENDS_EXTENSION: &str = "lapis-p2p-friends";

/// The config with `daemon.controlAddress` set, or `None` when it already is.
pub fn with_control_address(config: &Value, address: &str) -> Option<Value> {
    let current = config
        .pointer("/daemon/controlAddress")
        .and_then(Value::as_str);
    if current == Some(address) {
        return None;
    }
    let mut root = config.as_object().cloned().unwrap_or_default();
    let mut daemon = root
        .get("daemon")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_else(Map::new);
    daemon.insert("controlAddress".to_owned(), json!(address));
    root.insert("daemon".to_owned(), Value::Object(daemon));
    Some(Value::Object(root))
}

/// The address in `daemon.json`, which exists while the daemon runs.
fn control_address(host: &P2pHost) -> Option<String> {
    let bytes = std::fs::read(daemon_file::path(&host.paths.ext_data)).ok()?;
    let file: Value = serde_json::from_slice(&bytes).ok()?;
    let address = file.get("controlAddress")?.as_str()?;
    (!address.is_empty()).then(|| address.to_owned())
}

impl P2pHost {
    /// Points `extension` at the running daemon, only when the address differs; `false` when it
    /// is not installed.
    pub async fn ensure_daemon_config(&self, extension: &str) -> bool {
        match self.engine.extensions().await {
            Ok(o) if o.extensions.iter().any(|e| e.id == extension) => {}
            _ => return false,
        }
        let Some(address) = control_address(self) else {
            return true;
        };
        let current = self.engine.extension_config(extension).await;
        if let Some(new) = current
            .ok()
            .and_then(|c| with_control_address(&c.value, &address))
        {
            if let Err(e) = self.engine.set_extension_config(extension, new).await {
                eprintln!(
                    "[p2p] could not set the daemon address of {extension}: {}",
                    e.message
                );
            }
        }
        true
    }

    /// The friends transport needs no action from the user, only the address.
    pub async fn ensure_friends_config(&self) {
        self.ensure_daemon_config(FRIENDS_EXTENSION).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_is_set_only_when_it_differs_and_other_fields_stay() {
        let config = json!({"poll": 5, "daemon": {"controlAddress": "old", "x": 1}});
        let new = with_control_address(&config, "new");
        assert_eq!(
            new,
            Some(json!({"poll": 5, "daemon": {"controlAddress": "new", "x": 1}}))
        );
        assert_eq!(with_control_address(&config, "old"), None);
        assert_eq!(
            with_control_address(&json!({}), "a"),
            Some(json!({"daemon": {"controlAddress": "a"}}))
        );
    }
}
