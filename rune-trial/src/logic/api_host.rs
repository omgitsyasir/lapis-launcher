//! The local HTTP API, for this computer only.
//!
//! The requests are answered by the launcher's core, all but `/install`: the core would also
//! take a game from the depot, which does not check who owns it.

use std::time::Duration;

use lapis_launcher_core::http_api::{
    ApiRequest, ApiResponse, handle_api_request, query_param, token_matches,
};
use lapis_launcher_core::{Backend, automation};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use crate::engine::source;

const HEAD_LIMIT: usize = 64 * 1024;
const HEAD_TIME: Duration = Duration::from_secs(5);
pub const TOKEN_MIN: usize = 16;
pub const PORT_MIN: u16 = 1024;

/// The running API. Dropping it stops it.
pub struct ApiHost {
    pub port: u16,
    _stop: watch::Sender<()>,
}

impl ApiHost {
    /// Listens on 127.0.0.1. Port 0 takes any free one.
    pub async fn start(backend: Backend, port: u16, token: String) -> Result<ApiHost, String> {
        if token.trim().len() < TOKEN_MIN {
            return Err("The access token is too short. Make a new one.".into());
        }
        if port != 0 && port < PORT_MIN {
            return Err("Choose a port between 1024 and 65535.".into());
        }
        let listener = TcpListener::bind(("127.0.0.1", port))
            .await
            .map_err(|e| format!("Port {port} could not be used; choose another one. ({e})"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let (stop, mut stopped) = watch::channel(());
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    // The only news is that the sender is gone.
                    _ = stopped.changed() => break,
                    came = listener.accept() => match came {
                        Ok((stream, _)) => {
                            tokio::spawn(serve(stream, backend.clone(), token.clone()));
                        }
                        // Out of sockets, perhaps: do not spin on it.
                        Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
                    },
                }
            }
        });
        Ok(ApiHost { port, _stop: stop })
    }
}

pub fn base_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

/// 64 random hexadecimal digits.
pub fn generate_api_token() -> String {
    let half = || uuid::Uuid::new_v4().simple().to_string();
    half() + &half()
}

fn answer(status: u16, value: Value) -> ApiResponse {
    ApiResponse {
        status,
        body: value.to_string(),
    }
}

fn refusal(status: u16, code: &str, message: &str) -> ApiResponse {
    answer(
        status,
        json!({ "ok": false, "error": { "code": code, "message": message } }),
    )
}

async fn serve(mut stream: TcpStream, backend: Backend, token: String) {
    let head = tokio::time::timeout(HEAD_TIME, read_head(&mut stream)).await;
    let request = head.ok().flatten().and_then(|head| parse(&head));
    let response = match request {
        Some(request) => respond(&backend, &token, &request).await,
        None => refusal(400, "api.badRequest", "Malformed HTTP request."),
    };
    let reason = match response.status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    };
    let head = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        response.status,
        response.body.len()
    );
    // A caller that hung up has no use for the answer.
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(response.body.as_bytes()).await;
    let _ = stream.shutdown().await;
}

/// Everything up to the empty line; no endpoint takes a body.
async fn read_head(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut chunk = [0_u8; 2048];
    while head.len() < HEAD_LIMIT {
        let count = stream.read(&mut chunk).await.ok().filter(|n| *n > 0)?;
        // The end may lie across two reads.
        let from = head.len().saturating_sub(3);
        head.extend_from_slice(&chunk[..count]);
        if let Some(end) = head[from..].windows(4).position(|w| w == b"\r\n\r\n") {
            head.truncate(from + end);
            return Some(String::from_utf8_lossy(&head).into_owned());
        }
    }
    None
}

fn parse(head: &str) -> Option<ApiRequest> {
    let mut lines = head.lines();
    let mut first = lines.next()?.split_whitespace();
    let method = first.next()?.to_ascii_uppercase();
    let target = first.next()?;
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path, Some(query.to_string())),
        None => (target, None),
    };
    let mut named = lines.filter_map(|line| line.split_once(':'));
    let authorization = named
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("authorization"))
        .map(|(_, value)| value.trim().to_string());
    Some(ApiRequest {
        method,
        path: path.to_string(),
        query,
        authorization,
    })
}

async fn respond(backend: &Backend, token: &str, request: &ApiRequest) -> ApiResponse {
    let known = token_matches(request.authorization.as_deref(), token);
    if known && request.method == "POST" && request.path == "/install" {
        return install(backend, request).await;
    }
    handle_api_request(backend, token, request).await
}

async fn install(backend: &Backend, request: &ApiRequest) -> ApiResponse {
    let query = request.query.as_deref().unwrap_or_default();
    let Some(wanted) = query_param(query, "id").or_else(|| query_param(query, "game")) else {
        return refusal(400, "api.missingId", "Pass `?id=<uuid|canonicalId|title>`.");
    };
    let games = match backend.list_games().await {
        Ok(games) => games,
        Err(error) => return refusal(500, error.code, &error.message),
    };
    let game = match automation::resolve_game(&games, &wanted) {
        Ok(game) => game,
        Err(error) => return refusal(400, error.code, &error.message),
    };
    match source::install(backend, game.id).await {
        Ok(Some(job)) => answer(
            200,
            json!({
                "ok": true,
                "gameId": game.id.to_string(),
                "title": game.title,
                "jobId": job.id.to_string(),
                "state": format!("{:?}", job.state),
            }),
        ),
        Ok(None) => refusal(400, "cli.noSource", source::NO_SERVER),
        Err(error) => refusal(500, error.code, &error.message),
    }
}

#[cfg(test)]
#[path = "api_host_tests.rs"]
mod tests;
