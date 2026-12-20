//! Built-in Discord Local RPC WebSocket client (`127.0.0.1:6463..=6472`).
//!
//! Modern Discord desktop builds (and some modded clients) expose local RPC on TCP ports
//! `6463..=6472` without creating `\\.\pipe\discord-ipc-{0..9}`. This lightweight client
//! performs a standard RFC 6455 WebSocket upgrade and sends `SET_ACTIVITY` JSON frames
//! with zero extra crate dependencies.

use std::net::SocketAddr;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const RPC_PORTS: std::ops::RangeInclusive<u16> = 6463..=6472;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(250);
const IO_TIMEOUT: Duration = Duration::from_secs(5);

/// Active Discord Rich Presence payload sent over local RPC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceActivity {
    pub details: String,
    pub state: Option<String>,
    pub started_unix: Option<i64>,
}

/// Attempts to send (or clear when `activity` is `None`) Discord Rich Presence via
/// Discord's local WebSocket RPC server (`127.0.0.1:6463..=6472`).
///
/// Returns `Ok(true)` if Discord acknowledged the `SET_ACTIVITY` command,
/// `Ok(false)` if no RPC WebSocket port answered, or `Err(msg)` on protocol failure.
pub async fn send_presence_ws(
    app_id: &str,
    activity: Option<&PresenceActivity>,
) -> Result<bool, String> {
    let app_id = app_id.trim();
    if app_id.is_empty() || !app_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Discord application ID must be numeric".to_string());
    }

    let mut connected = None;
    for port in RPC_PORTS {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(Ok(stream)) =
            tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(addr)).await
        {
            connected = Some((port, stream));
            break;
        }
    }
    let Some((port, mut stream)) = connected else {
        return Ok(false);
    };

    let key = encode_base64(uuid::Uuid::new_v4().as_bytes());
    let req = format!(
        "GET /?v=1&encoding=json&client_id={app_id} HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Upgrade: websocket\r\n\
         Connection: Upgrade\r\n\
         Sec-WebSocket-Key: {key}\r\n\
         Sec-WebSocket-Version: 13\r\n\
         Origin: https://discord.com\r\n\
         \r\n"
    );

    tokio::time::timeout(IO_TIMEOUT, stream.write_all(req.as_bytes()))
        .await
        .map_err(|_| "Timed out sending WebSocket upgrade".to_string())?
        .map_err(|e| format!("Failed writing WebSocket upgrade: {e}"))?;

    // Read HTTP response headers up to \r\n\r\n.
    let mut header_buf = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    loop {
        let n = tokio::time::timeout(IO_TIMEOUT, stream.read(&mut byte))
            .await
            .map_err(|_| "Timed out reading WebSocket handshake".to_string())?
            .map_err(|e| format!("Failed reading WebSocket handshake: {e}"))?;
        if n == 0 {
            return Err("Discord closed connection during WebSocket handshake".to_string());
        }
        header_buf.push(byte[0]);
        if header_buf.len() >= 4 && header_buf[header_buf.len() - 4..] == *b"\r\n\r\n" {
            break;
        }
        if header_buf.len() > 8192 {
            return Err("WebSocket handshake header too large".to_string());
        }
    }
    let header_str = String::from_utf8_lossy(&header_buf);
    if !header_str.starts_with("HTTP/1.1 101") && !header_str.starts_with("HTTP/1.0 101") {
        return Err(format!(
            "Discord RPC rejected WebSocket upgrade: {}",
            header_str.lines().next().unwrap_or("unknown")
        ));
    }

    // Wait briefly for Discord's DISPATCH READY event.
    let _ = tokio::time::timeout(Duration::from_secs(2), read_ws_text(&mut stream)).await;

    let act_json: Value = match activity {
        Some(a) => {
            let mut obj = json!({
                "details": a.details,
                "assets": { "large_text": "Lapis Launcher" }
            });
            if let Some(st) = &a.state {
                obj["state"] = json!(st);
            }
            if let Some(ts) = a.started_unix {
                obj["timestamps"] = json!({ "start": ts });
            }
            obj
        }
        None => Value::Null,
    };

    let nonce = uuid::Uuid::new_v4().to_string();
    let payload = json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": act_json,
        },
        "nonce": nonce,
    });
    let text = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
    let frame = encode_ws_text_masked(text.as_bytes());
    tokio::time::timeout(IO_TIMEOUT, stream.write_all(&frame))
        .await
        .map_err(|_| "Timed out sending SET_ACTIVITY".to_string())?
        .map_err(|e| format!("Failed writing SET_ACTIVITY: {e}"))?;

    // Wait briefly for ack frame.
    if let Ok(Ok(Some(reply))) =
        tokio::time::timeout(Duration::from_secs(2), read_ws_text(&mut stream)).await
        && let Ok(val) = serde_json::from_str::<Value>(&reply)
        && val["evt"].as_str() == Some("ERROR")
    {
        return Err(val["data"]["message"]
            .as_str()
            .unwrap_or("Discord rejected SET_ACTIVITY")
            .to_string());
    }
    Ok(true)
}

fn encode_ws_text_masked(payload: &[u8]) -> Vec<u8> {
    let mask = *uuid::Uuid::new_v4().as_bytes();
    let mask_key = [mask[0], mask[1], mask[2], mask[3]];
    let len = payload.len();
    let mut out = Vec::with_capacity(len + 14);
    out.push(0x81); // FIN + text frame
    if len <= 125 {
        out.push(0x80 | (len as u8));
    } else if len <= u16::MAX as usize {
        out.push(0x80 | 126);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(0x80 | 127);
        out.extend_from_slice(&(len as u64).to_be_bytes());
    }
    out.extend_from_slice(&mask_key);
    for (i, b) in payload.iter().enumerate() {
        out.push(b ^ mask_key[i % 4]);
    }
    out
}

async fn read_ws_text(stream: &mut TcpStream) -> Result<Option<String>, String> {
    let mut hdr = [0u8; 2];
    stream
        .read_exact(&mut hdr)
        .await
        .map_err(|e| e.to_string())?;
    let opcode = hdr[0] & 0x0F;
    let masked = (hdr[1] & 0x80) != 0;
    let mut len = (hdr[1] & 0x7F) as u64;
    if len == 126 {
        let mut ext = [0u8; 2];
        stream
            .read_exact(&mut ext)
            .await
            .map_err(|e| e.to_string())?;
        len = u16::from_be_bytes(ext) as u64;
    } else if len == 127 {
        let mut ext = [0u8; 8];
        stream
            .read_exact(&mut ext)
            .await
            .map_err(|e| e.to_string())?;
        len = u64::from_be_bytes(ext);
    }
    if len > 1_048_576 {
        return Err("WebSocket frame too large".to_string());
    }
    let mask = if masked {
        let mut m = [0u8; 4];
        stream.read_exact(&mut m).await.map_err(|e| e.to_string())?;
        Some(m)
    } else {
        None
    };
    let mut data = vec![0u8; len as usize];
    stream
        .read_exact(&mut data)
        .await
        .map_err(|e| e.to_string())?;
    if let Some(m) = mask {
        for (i, b) in data.iter_mut().enumerate() {
            *b ^= m[i % 4];
        }
    }
    if opcode == 0x08 {
        return Ok(None);
    }
    if opcode == 0x01 {
        return Ok(Some(String::from_utf8_lossy(&data).into_owned()));
    }
    Ok(None)
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}
