use super::*;

fn req(method: &str, path: &str, query: Option<&str>, auth: Option<&str>) -> ApiRequest {
    ApiRequest {
        method: method.to_owned(),
        path: path.to_owned(),
        query: query.map(str::to_owned),
        authorization: auth.map(str::to_owned),
    }
}

#[test]
fn token_matching_and_query_decoding() {
    assert!(token_matches(Some("Bearer abc123"), "abc123"));
    assert!(!token_matches(Some("Bearer abc124"), "abc123"));
    assert!(!token_matches(Some("Basic abc123"), "abc123"));
    assert!(!token_matches(None, "abc123"));
    assert!(!token_matches(Some("Bearer "), ""));
    assert_eq!(
        query_param("id=steam%3A123&x=a+b", "id").as_deref(),
        Some("steam:123")
    );
    assert_eq!(query_param("id=1&x=a+b", "x").as_deref(), Some("a b"));
    assert_eq!(query_param("id=1", "missing"), None);
}

#[tokio::test]
async fn auth_is_enforced_before_any_data() {
    let backend = Backend::mock();
    let unauthorized = handle_api_request(
        &backend,
        "secret-token-123456",
        &req("GET", "/games", None, None),
    )
    .await;
    assert_eq!(unauthorized.status, 401);
    assert!(unauthorized.body.contains("api.unauthorized"));
    assert!(!unauthorized.body.contains("Celeste"));
    let wrong = handle_api_request(
        &backend,
        "secret-token-123456",
        &req("GET", "/status", None, Some("Bearer nope-token-123456")),
    )
    .await;
    assert_eq!(wrong.status, 401);
}

#[tokio::test]
async fn status_games_launch_install_and_refresh_work_with_mock() {
    let backend = Backend::mock();
    let token = "secret-token-123456";
    let auth = Some("Bearer secret-token-123456");
    let status = handle_api_request(&backend, token, &req("GET", "/status", None, auth)).await;
    assert_eq!(status.status, 200);
    assert!(status.body.contains("\"mock\":true"));
    assert!(status.body.contains("\"games\":5"));

    let games = handle_api_request(&backend, token, &req("GET", "/games", None, auth)).await;
    assert_eq!(games.status, 200);
    assert!(games.body.contains("canonicalId"));

    let all = backend.list_games().await.unwrap_or_default();
    let installed = all
        .iter()
        .find(|g| g.state.has_files() && !g.state.is_running())
        .cloned();
    let Some(game) = installed else {
        assert!(false, "expected an installed idle fixture");
        return;
    };
    let selector = game.id.to_string();
    let launch = handle_api_request(
        &backend,
        token,
        &req("POST", "/launch", Some(&format!("id={selector}")), auth),
    )
    .await;
    assert_eq!(launch.status, 200, "launch body: {}", launch.body);
    assert!(launch.body.contains("\"ok\":true"));

    let deliverable = all
        .iter()
        .find(|g| {
            g.sources.iter().any(|s| {
                matches!(
                    s.kind,
                    lapis_domain::GameSourceKind::Depot | lapis_domain::GameSourceKind::Server
                )
            })
        })
        .cloned();
    if let Some(target) = deliverable {
        let install = handle_api_request(
            &backend,
            token,
            &req("POST", "/install", Some(&format!("id={}", target.id)), auth),
        )
        .await;
        assert_eq!(install.status, 200, "install body: {}", install.body);
        assert!(install.body.contains("jobId"));
    }

    let refresh = handle_api_request(&backend, token, &req("POST", "/refresh", None, auth)).await;
    assert_eq!(refresh.status, 200);
    assert!(refresh.body.contains("\"ok\":true"));

    let unknown = handle_api_request(&backend, token, &req("GET", "/nope", None, auth)).await;
    assert_eq!(unknown.status, 404);
    let wrong_method =
        handle_api_request(&backend, token, &req("GET", "/refresh", None, auth)).await;
    assert_eq!(wrong_method.status, 405);
    let missing_id = handle_api_request(&backend, token, &req("POST", "/launch", None, auth)).await;
    assert_eq!(missing_id.status, 400);
}

#[tokio::test]
async fn real_listener_serves_status_with_bearer_token_and_stops() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let backend = Backend::mock();
    let token = "loopback-token-1234567890".to_owned();
    let server = start_http_api(backend, 0, token.clone()).await;
    assert!(server.is_ok(), "server failed to bind localhost");
    let Ok(server) = server else {
        return;
    };
    assert!(server.port >= 1024);
    let addr = format!("127.0.0.1:{}", server.port);
    let stream = tokio::net::TcpStream::connect(&addr).await;
    assert!(stream.is_ok());
    if let Ok(mut stream) = stream {
        let req = format!(
            "GET /status HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\n\r\n"
        );
        let _ = stream.write_all(req.as_bytes()).await;
        let mut buf = String::new();
        let _ = stream.read_to_string(&mut buf).await;
        assert!(buf.starts_with("HTTP/1.1 200 OK"));
        assert!(buf.contains("\"ok\":true"));
        assert!(!buf.contains(&token));
    }
    let mut unauth = tokio::net::TcpStream::connect(&addr).await;
    if let Ok(stream) = unauth.as_mut() {
        let req = "GET /status HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let _ = stream.write_all(req.as_bytes()).await;
        let mut buf = String::new();
        let _ = stream.read_to_string(&mut buf).await;
        assert!(buf.starts_with("HTTP/1.1 401 Unauthorized"));
    }
    server.stop();
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    assert!(tokio::net::TcpStream::connect(&addr).await.is_err());
}

#[test]
fn parses_http_request_line_and_auth_header() {
    let raw = "POST /launch?id=abc HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer tok";
    let parsed = parse_request(raw);
    assert!(parsed.is_some());
    if let Some(p) = parsed {
        assert_eq!(p.method, "POST");
        assert_eq!(p.path, "/launch");
        assert_eq!(p.query.as_deref(), Some("id=abc"));
        assert_eq!(p.authorization.as_deref(), Some("Bearer tok"));
    }
}
