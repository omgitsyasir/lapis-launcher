//! The messages, as JSON-RPC 2.0 lines.

use std::time::Duration;

use serde_json::{Value, json};

pub const VERSION: u64 = 1;
/// The `id` of `hello`; the queries count up from there.
pub const HELLO: u64 = 0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionInfo {
    pub played: Duration,
    pub name: Option<String>,
    /// The game's cached icon on this machine, from newer engines.
    pub icon_path: Option<String>,
}

/// What a line from the engine says.
#[derive(Debug, PartialEq)]
pub enum Incoming {
    Result {
        id: u64,
        result: Value,
    },
    Error {
        id: u64,
        code: Option<String>,
        unknown_method: bool,
    },
    Suspended(bool),
    Ignored,
}

pub fn hello(token: &str) -> Vec<u8> {
    request(
        HELLO,
        "hello",
        json!({ "token": token, "protocolVersion": VERSION }),
    )
}

pub fn session_info(id: u64) -> Vec<u8> {
    request(id, "sessionInfo", json!({}))
}

fn request(id: u64, method: &str, params: Value) -> Vec<u8> {
    let message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let mut line = message.to_string().into_bytes();
    line.push(b'\n');
    line
}

pub fn decode(line: &[u8]) -> Incoming {
    let Ok(mut message) = serde_json::from_slice::<Value>(line) else {
        return Incoming::Ignored;
    };
    if message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Incoming::Ignored;
    }
    if let Some(method) = message.get("method").and_then(Value::as_str) {
        return match method {
            "suspended" => Incoming::Suspended(true),
            "resumed" => Incoming::Suspended(false),
            _ => Incoming::Ignored,
        };
    }
    let Some(id) = message.get("id").and_then(Value::as_u64) else {
        return Incoming::Ignored;
    };
    if let Some(error) = message.get("error") {
        let code = error.pointer("/data/code").and_then(Value::as_str);
        return Incoming::Error {
            id,
            code: code.map(str::to_owned),
            unknown_method: error.get("code").and_then(Value::as_i64) == Some(-32601),
        };
    }
    match message.get_mut("result") {
        Some(result) => Incoming::Result {
            id,
            result: result.take(),
        },
        None => Incoming::Ignored,
    }
}

/// `None` for a result of another shape.
pub fn read_session(result: &Value) -> Option<SessionInfo> {
    let text = |name| {
        let text = result.get(name).and_then(Value::as_str);
        text.filter(|text| !text.is_empty()).map(str::to_owned)
    };
    Some(SessionInfo {
        played: Duration::from_secs(result.get("playtimeSeconds")?.as_u64()?),
        name: text("gameName"),
        icon_path: text("gameIconPath"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // The examples of `lapis-ipc.md`.

    #[test]
    fn requests_are_written_as_the_protocol_says() {
        let line = String::from_utf8(hello("0123")).unwrap();
        assert!(line.ends_with('\n'));
        let said: Value = serde_json::from_str(&line).unwrap();
        let expected = r#"{"jsonrpc":"2.0","id":0,"method":"hello","params":{"token":"0123","protocolVersion":1}}"#;
        assert_eq!(said, serde_json::from_str::<Value>(expected).unwrap());
    }

    #[test]
    fn a_session_is_read() {
        let line = br#"{"jsonrpc":"2.0","id":9,"result":{"startedAt":"2026-01-02T03:04:05Z","playtimeSeconds":754,"totalPlaytimeSeconds":36754,"gameName":"Half-Life","attributes":{}}}"#;
        let Incoming::Result { id: 9, result } = decode(line) else {
            panic!("not a result");
        };
        let session = read_session(&result).unwrap();
        assert_eq!(session.played, Duration::from_secs(754));
        assert_eq!(session.name.as_deref(), Some("Half-Life"));
        assert_eq!(session.icon_path, None);
        assert_eq!(read_session(&json!({ "gameName": "x" })), None);
    }

    #[test]
    fn errors_and_notifications_are_told_apart() {
        let over = br#"{"jsonrpc":"2.0","id":0,"error":{"code":-32000,"message":"ipc.runOver","data":{"code":"ipc.runOver"}}}"#;
        assert_eq!(
            decode(over),
            Incoming::Error {
                id: 0,
                code: Some("ipc.runOver".into()),
                unknown_method: false
            }
        );
        let suspended = br#"{"jsonrpc":"2.0","method":"suspended","params":{}}"#;
        assert_eq!(decode(suspended), Incoming::Suspended(true));
        for other in [
            &br#"{"jsonrpc":"2.0","method":"friendRequestReceived","params":{}}"#[..],
            br#"{"id":1,"result":{}}"#,
            b"[]",
            b"nonsense",
        ] {
            assert_eq!(decode(other), Incoming::Ignored);
        }
    }
}
