use super::*;

async fn call(port: u16, request: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).await.unwrap();
    reply
}

#[test]
fn generated_tokens_are_long_and_unique() {
    let (a, b) = (generate_api_token(), generate_api_token());
    assert_eq!(a.len(), 64);
    assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a, b);
}

#[tokio::test]
async fn only_the_token_opens_it_and_dropping_closes_it() {
    let token = generate_api_token();
    let host = ApiHost::start(Backend::mock(), 0, token.clone())
        .await
        .unwrap();
    let port = host.port;
    let get = |auth: &str| format!("GET /status HTTP/1.1\r\n{auth}\r\n");
    assert!(call(port, &get("")).await.starts_with("HTTP/1.1 401"));
    let auth = format!("Authorization: Bearer {token}\r\n");
    let reply = call(port, &get(&auth)).await;
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert!(reply.contains(lapis_launcher_core::updates::CURRENT_VERSION));
    let install = format!("POST /install?id=no-such-game HTTP/1.1\r\n{auth}\r\n");
    assert!(call(port, &install).await.contains("cli.gameNotFound"));
    let install = "POST /install?id=x HTTP/1.1\r\n\r\n";
    assert!(call(port, install).await.starts_with("HTTP/1.1 401"));
    drop(host);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(TcpStream::connect(("127.0.0.1", port)).await.is_err());
}

#[tokio::test]
async fn weak_tokens_and_system_ports_are_refused() {
    assert!(
        ApiHost::start(Backend::mock(), 0, "short".into())
            .await
            .is_err()
    );
    let token = generate_api_token();
    assert!(ApiHost::start(Backend::mock(), 80, token).await.is_err());
}
