//! A scripted control connection for the device pairing tests.

use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};

use crate::p2p::rpc::RpcError;
use crate::p2p::supervisor_types::Fut;
use crate::p2p::supervisor_types::Link;

pub type Test = Result<(), Box<dyn Error>>;

pub const NOW: u64 = 1_000;

/// A control connection that records every call and answers from a script.
pub struct ScriptLink {
    pub calls: Mutex<Vec<(String, Value)>>,
    pub peers: Mutex<Value>,
    pub role_fails: AtomicBool,
}

impl ScriptLink {
    pub fn new(peers: Value) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            peers: Mutex::new(peers),
            role_fails: AtomicBool::new(false),
        }
    }

    pub fn calls(&self) -> Vec<(String, Value)> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }

    /// `(peer, role)` of every role this link was sent.
    pub fn roles(&self) -> Vec<(String, String)> {
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        self.calls()
            .iter()
            .filter(|(m, _)| m == "v1.peer.role")
            .filter_map(|(_, p)| Some((text(p, "peer")?, text(p, "role")?)))
            .collect()
    }

    pub fn names(&self) -> Vec<String> {
        self.calls().into_iter().map(|(m, _)| m).collect()
    }
}

impl Link for ScriptLink {
    fn call<'a>(
        &'a self,
        method: &'a str,
        params: Value,
        _: Duration,
    ) -> Fut<'a, Result<Value, RpcError>> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((method.to_owned(), params.clone()));
        }
        let result = match method {
            "v1.pair.start" => Ok(json!({"sessionId": "S1", "code": "K7Q2-9XPM",
                "uri": "lapis://pair?v=1&id=x", "expiresAt": "2999-01-01T00:00:00Z"})),
            "v1.pair.accept" => Ok(json!({"deviceId": "PEER-1", "remoteName": "Deck",
                "role": "restricted", "state": "connected-lan"})),
            "v1.peers.list" => Ok(self.peers.lock().map(|p| p.clone()).unwrap_or_default()),
            "v1.peer.role"
                if params.get("role").is_some() && self.role_fails.load(Ordering::SeqCst) =>
            {
                Err(RpcError::unavailable("no"))
            }
            // The daemon refuses unknown fields: a role does not go through peer.set.
            "v1.peer.set" if params.get("role").is_some() => Err(RpcError::unavailable("bad")),
            _ => Ok(json!({})),
        };
        Box::pin(async move { result })
    }
}

pub fn peer(id: &str, role: &str) -> Value {
    json!({"deviceId": id, "name": id, "role": role})
}
