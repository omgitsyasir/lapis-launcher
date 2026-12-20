//! Opt-in localhost-only HTTP API with bearer-token auth (disabled unless enabled in Settings).
//!
//! The server binds `127.0.0.1` only, uses std/tokio sockets (no extra dependencies), and never
//! exposes secrets, tokens, or local file paths beyond game install folders.

use std::time::Duration;

use lapis_engine::{EngineError, LaunchRequestDto};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::watch;

use crate::automation;
use crate::backend::Backend;
use crate::error::engine_error;

/// Default port used by the local API.
pub const DEFAULT_API_PORT: u16 = 47123;
const MAX_REQUEST_BYTES: usize = 64 * 1024;

/// Handle for a running local API server; dropping the app or calling [`stop`] shuts it down.
pub struct HttpApiServer {
    pub port: u16,
    shutdown: watch::Sender<bool>,
}

impl HttpApiServer {
    /// Signals the accept loop to stop and releases the listener.
    pub fn stop(&self) {
        let _ = self.shutdown.send(true);
    }
}

/// A parsed HTTP request handed to [`handle_api_request`].
#[derive(Debug, Clone)]
pub struct ApiRequest {
    pub method: String,
    pub path: String,
    pub query: Option<String>,
    pub authorization: Option<String>,
}

/// A response produced by [`handle_api_request`].
#[derive(Debug, Clone)]
pub struct ApiResponse {
    pub status: u16,
    pub body: String,
}

impl ApiResponse {
    fn json(status: u16, value: Value) -> Self {
        Self {
            status,
            body: value.to_string(),
        }
    }

    fn error(status: u16, code: &str, message: &str) -> Self {
        Self::json(
            status,
            json!({ "ok": false, "error": { "code": code, "message": message } }),
        )
    }

    fn reason(&self) -> &'static str {
        match self.status {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            404 => "Not Found",
            405 => "Method Not Allowed",
            500 => "Internal Server Error",
            _ => "OK",
        }
    }
}

/// Constant-time-ish bearer token check.
pub fn token_matches(authorization: Option<&str>, expected: &str) -> bool {
    if expected.is_empty() {
        return false;
    }
    let Some(raw) = authorization else {
        return false;
    };
    let Some(token) = raw
        .trim()
        .strip_prefix("Bearer ")
        .or_else(|| raw.trim().strip_prefix("bearer "))
    else {
        return false;
    };
    let (a, b) = (token.trim().as_bytes(), expected.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Extracts a decoded query parameter from a raw query string.
pub fn query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        (k == key).then(|| percent_decode(v))
    })
}

fn selector_from(req: &ApiRequest, prefix: &str) -> Option<String> {
    if let Some(rest) = req.path.strip_prefix(prefix).filter(|r| !r.is_empty())
        && let Some(decoded) = rest.strip_prefix('/')
        && !decoded.is_empty()
    {
        return Some(percent_decode(decoded));
    }
    req.query
        .as_deref()
        .and_then(|q| query_param(q, "id").or_else(|| query_param(q, "game")))
}

async fn backend_error(err: EngineError) -> ApiResponse {
    let status = match err.code {
        "cli.gameNotFound" | "cli.noSource" | "cli.usage" | "game.running"
        | "game.notInstalled" => 400,
        _ => 500,
    };
    ApiResponse::error(status, err.code, &err.message)
}

/// Routes one authenticated request to the backend.
pub async fn handle_api_request(backend: &Backend, token: &str, req: &ApiRequest) -> ApiResponse {
    if !token_matches(req.authorization.as_deref(), token) {
        return ApiResponse::error(
            401,
            "api.unauthorized",
            "Missing or invalid bearer token. Send `Authorization: Bearer <token>`.",
        );
    }
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => ApiResponse::json(
            200,
            json!({
                "ok": true,
                "name": "Lapis Launcher local API",
                "endpoints": ["GET /status", "GET /games", "POST /refresh", "POST /launch?id=<game>", "POST /install?id=<game>"],
            }),
        ),
        ("GET", "/status") => status_response(backend).await,
        ("GET", "/games") => match backend.list_games().await {
            Ok(games) => ApiResponse::json(200, json!({ "ok": true, "games": games_json(&games) })),
            Err(err) => backend_error(err).await,
        },
        ("POST", "/refresh") => match backend.sync_now(None).await {
            Ok(report) => {
                let count = backend.list_games().await.map(|g| g.len()).unwrap_or(0);
                ApiResponse::json(
                    200,
                    json!({ "ok": true, "games": count, "report": format!("{report:?}").chars().take(200).collect::<String>() }),
                )
            }
            Err(err) => backend_error(err).await,
        },
        ("POST", "/launch") => launch_response(backend, req).await,
        ("POST", "/install") => install_response(backend, req).await,
        _ if matches!(
            req.path.as_str(),
            "/" | "/status" | "/games" | "/refresh" | "/launch" | "/install"
        ) =>
        {
            ApiResponse::error(
                405,
                "api.methodNotAllowed",
                "Method not allowed for this endpoint.",
            )
        }
        _ => ApiResponse::error(404, "api.notFound", "Unknown endpoint."),
    }
}

fn games_json(games: &[lapis_domain::GameEntity]) -> Value {
    serde_json::from_str(&automation::library_export_json(games)).unwrap_or_else(|_| json!([]))
}

async fn status_response(backend: &Backend) -> ApiResponse {
    let connected = backend
        .get_engine_status()
        .await
        .map(|s| s.connected)
        .unwrap_or(false);
    let games = backend.list_games().await.unwrap_or_default();
    let installed = games.iter().filter(|g| g.state.has_files()).count();
    let running = games.iter().filter(|g| g.state.is_running()).count();
    ApiResponse::json(
        200,
        json!({
            "ok": true,
            "version": crate::updates::CURRENT_VERSION,
            "mock": backend.is_mock(),
            "engineConnected": connected,
            "games": games.len(),
            "installed": installed,
            "running": running,
        }),
    )
}

async fn launch_response(backend: &Backend, req: &ApiRequest) -> ApiResponse {
    let Some(selector) = selector_from(req, "/launch") else {
        return ApiResponse::error(400, "api.missingId", "Pass `?id=<uuid|canonicalId|title>`.");
    };
    let games = match backend.list_games().await {
        Ok(g) => g,
        Err(err) => return backend_error(err).await,
    };
    let game = match automation::resolve_game(&games, &selector) {
        Ok(g) => g,
        Err(err) => return backend_error(err).await,
    };
    let request = LaunchRequestDto {
        game_id: game.id,
        action: None,
        rom: None,
        client_id: None,
        compat: None,
        extra_args: Vec::new(),
        attributes: Default::default(),
    };
    match backend.launch_game(request).await {
        Ok(result) => ApiResponse::json(
            200,
            json!({
                "ok": true,
                "gameId": game.id.to_string(),
                "title": game.title,
                "sessionId": result.session_id.map(|id| id.to_string()),
                "pid": result.pid,
                "notices": result.notices.len(),
            }),
        ),
        Err(err) => backend_error(err).await,
    }
}

async fn install_response(backend: &Backend, req: &ApiRequest) -> ApiResponse {
    let Some(selector) = selector_from(req, "/install") else {
        return ApiResponse::error(400, "api.missingId", "Pass `?id=<uuid|canonicalId|title>`.");
    };
    let games = match backend.list_games().await {
        Ok(g) => g,
        Err(err) => return backend_error(err).await,
    };
    let game = match automation::resolve_game(&games, &selector) {
        Ok(g) => g,
        Err(err) => return backend_error(err).await,
    };
    let data_dir = backend
        .data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("lapis-data"));
    let request = match automation::install_request_for_game(&game, &data_dir) {
        Ok(r) => r,
        Err(err) => return backend_error(err).await,
    };
    match backend.enqueue_transfer(request).await {
        Ok(result) => ApiResponse::json(
            200,
            json!({
                "ok": true,
                "gameId": game.id.to_string(),
                "title": game.title,
                "jobId": result.job.id.to_string(),
                "alreadyActive": result.already_active,
                "state": format!("{:?}", result.job.state),
            }),
        ),
        Err(err) => backend_error(err).await,
    }
}

fn parse_request(raw: &str) -> Option<ApiRequest> {
    let mut lines = raw.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_ascii_uppercase();
    let target = parts.next()?;
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_owned(), Some(q.to_owned())),
        None => (target.to_owned(), None),
    };
    let mut authorization = None;
    for line in lines {
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("authorization")
        {
            authorization = Some(value.trim().to_owned());
        }
    }
    Some(ApiRequest {
        method,
        path,
        query,
        authorization,
    })
}

async fn write_response(stream: &mut tokio::net::TcpStream, resp: &ApiResponse) {
    let body = resp.body.as_bytes();
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        resp.status,
        resp.reason(),
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body).await;
    let _ = stream.shutdown().await;
}

/// Starts the local API on `127.0.0.1:<port>` (port 0 picks a free port).
pub async fn start_http_api(
    backend: Backend,
    port: u16,
    token: String,
) -> Result<HttpApiServer, EngineError> {
    if token.trim().len() < 16 {
        return Err(engine_error(
            "api.weakToken",
            "The local API token must be at least 16 characters. Regenerate it in Settings.",
        ));
    }
    if port != 0 && port < 1024 {
        return Err(engine_error(
            "api.badPort",
            "Choose a local port between 1024 and 65535 (or 0 for an automatic port).",
        ));
    }
    let listener = TcpListener::bind(("127.0.0.1", port))
        .await
        .map_err(|err| {
            engine_error(
                "api.bindFailed",
                format!("Could not bind 127.0.0.1:{port}: {err}"),
            )
        })?;
    let bound_port = listener
        .local_addr()
        .map_err(|err| engine_error("api.bindFailed", format!("No local address: {err}")))?
        .port();
    let (tx, mut rx) = watch::channel(false);
    let token_clone = token.clone();
    let backend_clone = backend.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = rx.changed() => {
                    if *rx.borrow() {
                        break;
                    }
                }
                accepted = listener.accept() => {
                    let Ok((mut stream, _peer)) = accepted else { continue; };
                    let token = token_clone.clone();
                    let backend = backend_clone.clone();
                    tokio::spawn(async move {
                        let mut buf: Vec<u8> = Vec::new();
                        let mut chunk = [0u8; 2048];
                        let mut header_end: Option<usize> = None;
                        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
                        while buf.len() < MAX_REQUEST_BYTES {
                            let read = match tokio::time::timeout_at(deadline, stream.read(&mut chunk)).await {
                                Ok(Ok(n)) => n,
                                _ => break,
                            };
                            if read == 0 {
                                break;
                            }
                            buf.extend_from_slice(&chunk[..read]);
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                header_end = Some(pos);
                                break;
                            }
                        }
                        let resp = match header_end {
                            Some(pos) => {
                                let raw = String::from_utf8_lossy(&buf[..pos]);
                                match parse_request(&raw) {
                                    Some(req) => handle_api_request(&backend, &token, &req).await,
                                    None => ApiResponse::error(400, "api.badRequest", "Malformed HTTP request."),
                                }
                            }
                            None => ApiResponse::error(400, "api.badRequest", "Malformed HTTP request."),
                        };
                        write_response(&mut stream, &resp).await;
                    });
                }
            }
        }
    });
    Ok(HttpApiServer {
        port: bound_port,
        shutdown: tx,
    })
}

#[cfg(test)]
#[path = "http_api_tests.rs"]
mod tests;
