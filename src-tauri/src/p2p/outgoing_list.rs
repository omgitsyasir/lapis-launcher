//! What the window shows of this device's offers, with live upload progress.

use serde::Serialize;
use serde_json::{json, Value};

use super::daemon_file::rfc3339;
use super::host::P2pHost;
use super::outgoing::norm;
use super::pairing::friends;
use super::rpc::CALL_TIMEOUT;
use super::shares;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingFriend {
    pub device_id: String,
    pub name: Option<String>,
    pub offered_at: String,
    pub expires_at: String,
    pub bytes_done: Option<u64>,
    pub bytes_total: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingOffer {
    pub share: String,
    pub kind: String,
    pub title: String,
    pub game_id: Option<String>,
    pub extension_id: Option<String>,
    pub version: Option<String>,
    pub withdrawn: bool,
    pub withdrawn_reason: Option<String>,
    pub friends: Vec<OutgoingFriend>,
}

impl P2pHost {
    /// Records with the live upload progress of each friend.
    pub async fn outgoing_list(&self) -> Vec<OutgoingOffer> {
        let link = self.link().ok();
        let names = match &link {
            Some(l) => friends(&**l).await.unwrap_or_default(),
            None => Vec::new(),
        };
        let transfers = match &link {
            Some(l) => l
                .call("v1.transfer.list", json!({}), CALL_TIMEOUT)
                .await
                .unwrap_or_default(),
            None => Value::Null,
        };
        let transfers = transfers.as_array().cloned().unwrap_or_default();
        self.store
            .outgoing()
            .into_iter()
            .map(|r| {
                let friends = r.friends.iter().map(|f| {
                    let upload = transfers.iter().find(|t| {
                        t.get("direction").and_then(Value::as_str) == Some("out")
                            && t.get("peer").and_then(Value::as_str) == Some(&f.device_id)
                            && norm(t.get("source").and_then(Value::as_str).unwrap_or_default())
                                .starts_with(&norm(&r.path))
                    });
                    let number = |k: &str| upload.and_then(|t| t.get(k)).and_then(Value::as_u64);
                    OutgoingFriend {
                        device_id: f.device_id.clone(),
                        name: names
                            .iter()
                            .find(|n| n.device_id == f.device_id)
                            .map(|n| n.name.clone()),
                        offered_at: rfc3339(f.offered_at),
                        expires_at: rfc3339(f.offered_at + shares::EXPIRY_SECS),
                        bytes_done: number("bytesDone"),
                        bytes_total: number("bytesTotal"),
                    }
                });
                OutgoingOffer {
                    share: r.share.clone(),
                    kind: r.kind.clone(),
                    title: r.title.clone(),
                    game_id: r.game_id.clone(),
                    extension_id: r.extension_id.clone(),
                    version: r.version.clone(),
                    withdrawn: r.withdrawn.is_some(),
                    withdrawn_reason: r.withdrawn.clone(),
                    friends: friends.collect(),
                }
            })
            .collect()
    }
}
