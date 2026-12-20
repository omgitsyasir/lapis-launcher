//! Persistent Discord Local RPC WebSocket client (`127.0.0.1:6463..=6472`).
//!
//! Modern Discord desktop builds (and some modded clients) expose local RPC on TCP ports
//! `6463..=6472` without creating `\\.\pipe\discord-ipc-{0..9}`. Discord immediately clears
//! Rich Presence if the RPC socket is dropped, so this module runs a single persistent
//! owner thread (matching `limusic`'s owner-thread pattern) that holds the WebSocket open,
//! responds to pings, backs off on reconnects, and refreshes the active card every 45s.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const RPC_PORTS: std::ops::RangeInclusive<u16> = 6463..=6472;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(250);
const IO_TIMEOUT: Duration = Duration::from_secs(5);
const RETRY_MIN: Duration = Duration::from_secs(1);
const RETRY_MAX: Duration = Duration::from_secs(15);
const REFRESH_INTERVAL: Duration = Duration::from_secs(45);
const TICK_WAIT: Duration = Duration::from_secs(2);

/// Active Discord Rich Presence payload sent over local RPC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceActivity {
    pub details: String,
    pub state: Option<String>,
    pub started_unix: Option<i64>,
}

enum RpcCmd {
    Update {
        app_id: String,
        activity: Option<PresenceActivity>,
    },
}

static RPC_TX: OnceLock<Mutex<Option<mpsc::Sender<RpcCmd>>>> = OnceLock::new();

/// Sends or clears Discord Rich Presence on the persistent background WebSocket RPC thread.
///
/// Returns `true` once the command is queued on the owner thread (never blocks the UI).
pub fn set_presence_persistent(app_id: String, activity: Option<PresenceActivity>) -> bool {
    let app_id = app_id.trim().to_string();
    if app_id.is_empty() || !app_id.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let slot = RPC_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<RpcCmd>();
        let spawned = std::thread::Builder::new()
            .name("lapis-discord-ws".into())
            .spawn(move || run_owner(rx));
        Mutex::new(spawned.ok().map(|_| tx))
    });
    let Ok(guard) = slot.lock() else {
        return false;
    };
    let Some(tx) = guard.as_ref() else {
        return false;
    };
    tx.send(RpcCmd::Update { app_id, activity }).is_ok()
}

/// Checks whether Discord's local RPC TCP port (`127.0.0.1:6463..=6472`) is currently reachable.
pub fn is_rpc_port_open() -> bool {
    RPC_PORTS.clone().any(|port| {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        TcpStream::connect_timeout(&addr, Duration::from_millis(80)).is_ok()
    })
}

fn run_owner(rx: mpsc::Receiver<RpcCmd>) {
    let mut stream: Option<TcpStream> = None;
    let mut connected_app_id = String::new();
    let mut desired_app_id: Option<String> = None;
    let mut desired_activity: Option<PresenceActivity> = None;
    let mut dirty = false;
    let mut last_push: Option<Instant> = None;
    let mut last_try: Option<Instant> = None;
    let mut backoff = RETRY_MIN;

    loop {
        match rx.recv_timeout(TICK_WAIT) {
            Ok(cmd) => {
                apply_cmd(
                    cmd,
                    &mut desired_app_id,
                    &mut desired_activity,
                    &mut dirty,
                    &mut stream,
                    &mut connected_app_id,
                );
                while let Ok(next) = rx.try_recv() {
                    apply_cmd(
                        next,
                        &mut desired_app_id,
                        &mut desired_activity,
                        &mut dirty,
                        &mut stream,
                        &mut connected_app_id,
                    );
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if let Some(mut s) = stream.take() {
                    let _ = send_set_activity(&mut s, None);
                }
                return;
            }
        }

        let Some(app_id) = desired_app_id.as_deref() else {
            continue;
        };

        // If no activity is desired and we're connected, send clear and keep/drop cleanly.
        if desired_activity.is_none() {
            if dirty && let Some(s) = stream.as_mut() {
                if send_set_activity(s, None).is_err() {
                    stream = None;
                }
                dirty = false;
                last_push = Some(Instant::now());
            }
            continue;
        }

        // Reconnect if disconnected (with backoff).
        if stream.is_none() {
            let can_try = last_try.is_none_or(|t| t.elapsed() >= backoff);
            if !can_try {
                continue;
            }
            last_try = Some(Instant::now());
            match connect_ws(app_id) {
                Ok(s) => {
                    stream = Some(s);
                    connected_app_id = app_id.to_string();
                    backoff = RETRY_MIN;
                    dirty = true;
                }
                Err(_) => {
                    backoff = (backoff * 2).min(RETRY_MAX);
                    continue;
                }
            }
        }

        // Drain any inbound ping/close frames without blocking.
        if let Some(s) = stream.as_mut() {
            if !pump_inbound(s) {
                stream = None;
                dirty = true;
                continue;
            }
        }

        let needs_refresh =
            last_push.is_none_or(|t| t.elapsed() >= REFRESH_INTERVAL) && desired_activity.is_some();
        if (dirty || needs_refresh)
            && let Some(s) = stream.as_mut()
        {
            match send_set_activity(s, desired_activity.as_ref()) {
                Ok(()) => {
                    dirty = false;
                    last_push = Some(Instant::now());
                }
                Err(_) => {
                    stream = None;
                    dirty = true;
                }
            }
        }
    }
}

fn apply_cmd(
    cmd: RpcCmd,
    desired_app_id: &mut Option<String>,
    desired_activity: &mut Option<PresenceActivity>,
    dirty: &mut bool,
    stream: &mut Option<TcpStream>,
    connected_app_id: &mut String,
) {
    match cmd {
        RpcCmd::Update { app_id, activity } => {
            if connected_app_id.as_str() != app_id {
                *stream = None;
                connected_app_id.clear();
            }
            *desired_app_id = Some(app_id);
            *desired_activity = activity;
            *dirty = true;
        }
    }
}

fn connect_ws(app_id: &str) -> Result<TcpStream, String> {
    let mut connected = None;
    for port in RPC_PORTS {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(s) = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            connected = Some((port, s));
            break;
        }
    }
    let Some((port, mut stream)) = connected else {
        return Err("No Discord RPC port open".into());
    };
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));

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
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;

    let mut header_buf = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    loop {
        let n = stream.read(&mut byte).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("Closed during handshake".into());
        }
        header_buf.push(byte[0]);
        if header_buf.len() >= 4 && header_buf[header_buf.len() - 4..] == *b"\r\n\r\n" {
            break;
        }
        if header_buf.len() > 8192 {
            return Err("Header too large".into());
        }
    }
    let header_str = String::from_utf8_lossy(&header_buf);
    if !header_str.starts_with("HTTP/1.1 101") && !header_str.starts_with("HTTP/1.0 101") {
        return Err("WebSocket upgrade rejected".into());
    }

    // Consume DISPATCH READY frame (best effort).
    let _ = read_ws_frame(&mut stream);
    // Switch to short read timeout for non-blocking inbound pumping.
    let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
    Ok(stream)
}

fn send_set_activity(
    stream: &mut TcpStream,
    activity: Option<&PresenceActivity>,
) -> Result<(), String> {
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
    let payload = json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": act_json,
        },
        "nonce": uuid::Uuid::new_v4().to_string(),
    });
    let text = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
    let frame = encode_ws_frame(0x81, text.as_bytes());
    stream.write_all(&frame).map_err(|e| e.to_string())
}

fn pump_inbound(stream: &mut TcpStream) -> bool {
    for _ in 0..8 {
        match read_ws_frame(stream) {
            Ok(Some((0x08, _))) => return false, // CLOSE
            Ok(Some((0x09, payload))) => {
                // Reply to PING with masked PONG
                let pong = encode_ws_frame(0x8A, &payload);
                if stream.write_all(&pong).is_err() {
                    return false;
                }
            }
            Ok(Some(_)) => continue,
            Ok(None) => return true,
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                return true;
            }
            Err(_) => return false,
        }
    }
    true
}

fn encode_ws_frame(first_byte: u8, payload: &[u8]) -> Vec<u8> {
    let mask = *uuid::Uuid::new_v4().as_bytes();
    let mask_key = [mask[0], mask[1], mask[2], mask[3]];
    let len = payload.len();
    let mut out = Vec::with_capacity(len + 14);
    out.push(first_byte);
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

fn read_ws_frame(stream: &mut TcpStream) -> std::io::Result<Option<(u8, Vec<u8>)>> {
    let mut hdr = [0u8; 2];
    match stream.read_exact(&mut hdr) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(Some((0x08, vec![]))),
        Err(e) => return Err(e),
    }
    let opcode = hdr[0] & 0x0F;
    let masked = (hdr[1] & 0x80) != 0;
    let mut len = (hdr[1] & 0x7F) as u64;
    if len == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext)?;
        len = u16::from_be_bytes(ext) as u64;
    } else if len == 127 {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext)?;
        len = u64::from_be_bytes(ext);
    }
    if len > 1_048_576 {
        return Ok(None);
    }
    let mask = if masked {
        let mut m = [0u8; 4];
        stream.read_exact(&mut m)?;
        Some(m)
    } else {
        None
    };
    let mut data = vec![0u8; len as usize];
    stream.read_exact(&mut data)?;
    if let Some(m) = mask {
        for (i, b) in data.iter_mut().enumerate() {
            *b ^= m[i % 4];
        }
    }
    Ok(Some((opcode, data)))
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
