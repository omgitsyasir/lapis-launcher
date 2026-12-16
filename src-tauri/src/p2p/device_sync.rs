//! The `lapis-p2p-sync` extension's side of linking devices: its daemon address, its one remote
//! ("My devices") and the member list it reports. The member list is read here, in Rust, with the
//! engine's generic extension call; the window never gets that call.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::daemon_file;
use super::device_pairing::{self, Linked};
use super::device_pairing_store::DeviceStore;
use super::host::{P2pEvent, P2pHost};
use super::supervisor_types::Link;
use lapis_engine::EngineError;

/// The device-group Remote extension.
pub const SYNC_EXTENSION: &str = "lapis-p2p-sync";
const REMOTE_NAME: &str = "My devices";

/// Linking and the remote setup take turns.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SyncExtension {
    Missing,
    Ready,
}

/// What `x.members` reports for one paired device. Everything but the id may be absent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeviceMember {
    pub device_id: String,
    pub name: Option<String>,
    pub role: Option<String>,
    pub online: Option<bool>,
    pub engine_device_id: Option<String>,
    pub last_pull_at: Option<String>,
    pub head_seq: Option<u64>,
    pub state: Option<String>,
}

/// The members out of an `x.members` answer: a list, or an object holding `members`.
pub fn parse_members(answer: &Value) -> Vec<DeviceMember> {
    let list = answer.get("members").unwrap_or(answer);
    let members = list.as_array().map(Vec::as_slice).unwrap_or_default();
    members
        .iter()
        .filter_map(|m| serde_json::from_value::<DeviceMember>(m.clone()).ok())
        .filter(|m| !m.device_id.is_empty())
        .collect()
}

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

/// `maxInstances` is 1, so a second add is refused with `sync.notARemote`: the remote is there.
fn is_already_added(code: &str) -> bool {
    code == "sync.notARemote"
}

/// The address in `daemon.json`, which exists while the daemon runs.
fn control_address(host: &P2pHost) -> Option<String> {
    let bytes = std::fs::read(daemon_file::path(&host.paths.ext_data)).ok()?;
    let file: Value = serde_json::from_slice(&bytes).ok()?;
    let address = file.get("controlAddress")?.as_str()?;
    (!address.is_empty()).then(|| address.to_owned())
}

impl P2pHost {
    async fn sync_installed(&self) -> bool {
        match self.engine.extensions().await {
            Ok(o) => o.extensions.iter().any(|e| e.id == SYNC_EXTENSION),
            Err(_) => false,
        }
    }

    /// Points the sync extension at the running daemon, only when the address differs.
    pub async fn ensure_sync_config(&self) -> SyncExtension {
        if !self.sync_installed().await {
            return SyncExtension::Missing;
        }
        let Some(address) = control_address(self) else {
            return SyncExtension::Ready;
        };
        let current = self.engine.extension_config(SYNC_EXTENSION).await;
        if let Some(new) = current
            .ok()
            .and_then(|c| with_control_address(&c.value, &address))
        {
            if let Err(e) = self.engine.set_extension_config(SYNC_EXTENSION, new).await {
                eprintln!("[p2p] could not set the sync daemon address: {}", e.message);
            }
        }
        SyncExtension::Ready
    }

    /// After a device was linked: the address, and the remote once.
    pub async fn link_sync(&self) -> SyncExtension {
        let _turn = TURN.lock().await;
        let state = self.ensure_sync_config().await;
        if state == SyncExtension::Ready {
            let exists = self
                .engine
                .remotes()
                .await
                .map(|all| all.iter().any(|r| r.extension_id == SYNC_EXTENSION));
            if let Ok(false) = exists {
                let added = self
                    .engine
                    .add_remote(SYNC_EXTENSION, json!({}), Some(REMOTE_NAME.to_owned()))
                    .await;
                if let Err(e) = added {
                    if !is_already_added(e.code) {
                        eprintln!("[p2p] could not add the device remote: {}", e.message);
                    }
                }
            }
        }
        state
    }

    /// Repair: sets the address again (when it differs) and adds the remote if it is missing.
    pub async fn repair_sync(&self) -> SyncExtension {
        self.link_sync().await
    }

    /// `x.members` of the device remote; `[]` when the extension or its remote is absent.
    pub async fn device_members(&self) -> Result<Vec<DeviceMember>, EngineError> {
        let remote = self
            .engine
            .remotes()
            .await?
            .into_iter()
            .find(|r| r.extension_id == SYNC_EXTENSION);
        let Some(remote) = remote else {
            return Ok(Vec::new());
        };
        let params = json!({"remoteId": remote.remote_id});
        let answer = self
            .engine
            .extension_call(SYNC_EXTENSION, "x.members", params)
            .await?;
        Ok(parse_members(&answer))
    }

    pub fn device_store(&self) -> DeviceStore {
        DeviceStore::new(&self.paths.data_dir)
    }

    /// The device flow's part of `pair.succeeded`; the message to show when it was a device pair.
    pub async fn on_device_paired(&self, link: &dyn Link, data: &Value) -> Option<String> {
        let store = self.device_store();
        let Linked { device, promoted } =
            device_pairing::on_pair_succeeded(link, &store, data, device_pairing::now()).await?;
        if promoted {
            self.link_sync().await;
        }
        self.emit(P2pEvent::FriendsChanged);
        Some(if promoted {
            format!("Linked {}. It now syncs with this device.", device.name)
        } else {
            format!("Paired with {}, but linking is not finished.", device.name)
        })
    }

    pub fn on_device_pair_failed(&self, data: &Value) {
        device_pairing::on_pair_failed(&self.device_store(), data, device_pairing::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn members_are_read_from_a_list_or_an_object_and_skip_what_has_no_id() {
        let list = json!([
            {"deviceId": "A-1", "name": "Deck", "engineDeviceId": "E-1", "online": true},
            {"name": "no id"},
            "junk"
        ]);
        let members = parse_members(&list);
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].engine_device_id.as_deref(), Some("E-1"));
        assert_eq!(parse_members(&json!({"members": list.clone()})), members);
        assert!(parse_members(&json!({"x": 1})).is_empty());
    }

    #[test]
    fn a_second_add_is_taken_as_already_present() {
        assert!(is_already_added("sync.notARemote"));
        assert!(!is_already_added("sync.other"));
    }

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
