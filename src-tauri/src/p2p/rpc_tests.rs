use std::error::Error;

use super::*;
use tokio::io::{duplex, split, AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};

type Test = Result<(), Box<dyn Error>>;

/// A client over one half of a pipe and the fake daemon's other half.
fn pair() -> (RpcClient, mpsc::Receiver<Value>, DuplexStream) {
    let (ours, theirs) = duplex(4 * 1024 * 1024);
    let (reader, writer) = split(ours);
    let (client, events) = RpcClient::new(reader, writer);
    (client, events, theirs)
}

async fn next_request(daemon: &mut BufReader<DuplexStream>) -> Result<Value, Box<dyn Error>> {
    let mut line = String::new();
    daemon.read_line(&mut line).await?;
    Ok(serde_json::from_str(&line)?)
}

async fn send(daemon: &mut BufReader<DuplexStream>, value: Value) -> Test {
    let mut text = value.to_string();
    text.push('\n');
    daemon.get_mut().write_all(text.as_bytes()).await?;
    Ok(())
}

#[tokio::test]
async fn replies_may_come_out_of_order() -> Test {
    let (client, _events, theirs) = pair();
    let mut daemon = BufReader::new(theirs);
    let a = tokio::spawn({
        let client = client.clone();
        async move { client.call("v1.a", json!({}), CALL_TIMEOUT).await }
    });
    let first = next_request(&mut daemon).await?;
    let b = tokio::spawn({
        let client = client.clone();
        async move { client.call("v1.b", json!({"x": 1}), CALL_TIMEOUT).await }
    });
    let second = next_request(&mut daemon).await?;
    assert_eq!(second["method"], "v1.b");
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","id":second["id"],"result":"second"}),
    )
    .await?;
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","id":first["id"],"result":"first"}),
    )
    .await?;
    assert_eq!(a.await??, json!("first"));
    assert_eq!(b.await??, json!("second"));
    Ok(())
}

#[tokio::test]
async fn a_notification_before_the_reply_is_an_event() -> Test {
    let (client, mut events, theirs) = pair();
    let mut daemon = BufReader::new(theirs);
    let call = tokio::spawn(async move { client.call("v1.status", json!({}), CALL_TIMEOUT).await });
    let request = next_request(&mut daemon).await?;
    let event = json!({"seq": 1, "type": "peer.connected", "data": {"deviceId": "X"}});
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","method":"v1.event","params":event}),
    )
    .await?;
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","id":request["id"],"result":{"ok":true}}),
    )
    .await?;
    assert_eq!(call.await??, json!({"ok": true}));
    assert_eq!(events.recv().await, Some(event));
    Ok(())
}

#[tokio::test]
async fn an_error_object_keeps_its_numeric_code() -> Test {
    let (client, _events, theirs) = pair();
    let mut daemon = BufReader::new(theirs);
    let call =
        tokio::spawn(async move { client.call("v1.pair.accept", json!({}), CALL_TIMEOUT).await });
    let request = next_request(&mut daemon).await?;
    let error = json!({"code": -32004, "message": "wrong code"});
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","id":request["id"],"error":error}),
    )
    .await?;
    let failed = call.await?.err().ok_or("expected an error")?;
    assert_eq!(failed.code, "p2p.rpc-error");
    assert_eq!(failed.rpc_code, Some(-32004));
    assert!(failed.message.contains("-32004") && failed.message.contains("wrong code"));
    Ok(())
}

#[tokio::test]
async fn a_timeout_removes_the_pending_call() -> Test {
    let (client, _events, theirs) = pair();
    let mut daemon = BufReader::new(theirs);
    let timed_out = client
        .call("v1.slow", json!({}), Duration::from_millis(50))
        .await
        .err()
        .ok_or("expected a timeout")?;
    assert_eq!(timed_out.code, "p2p.timeout");
    assert!(client.shared.table().pending.is_empty());
    // A late reply for the removed call is ignored and the client still works.
    let late = next_request(&mut daemon).await?;
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","id":late["id"],"result":1}),
    )
    .await?;
    let again = tokio::spawn({
        let client = client.clone();
        async move { client.call("v1.next", json!({}), CALL_TIMEOUT).await }
    });
    let request = next_request(&mut daemon).await?;
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","id":request["id"],"result":2}),
    )
    .await?;
    assert_eq!(again.await??, json!(2));
    Ok(())
}

#[tokio::test]
async fn an_oversized_line_closes_the_client() -> Test {
    let (client, _events, theirs) = pair();
    let mut daemon = BufReader::new(theirs);
    let call = tokio::spawn({
        let client = client.clone();
        async move { client.call("v1.big", json!({}), CALL_TIMEOUT).await }
    });
    next_request(&mut daemon).await?;
    let mut huge = vec![b'a'; MAX_LINE + 10];
    huge.push(b'\n');
    daemon.get_mut().write_all(&huge).await?;
    let failed = call.await?.err().ok_or("expected an error")?;
    assert_eq!(failed.code, "p2p.rpc-error");
    assert_eq!(failed.message, "reply too large");
    let after = client.call("v1.x", json!({}), CALL_TIMEOUT).await;
    assert_eq!(after.err().map(|e| e.code), Some("p2p.rpc-error"));
    Ok(())
}

#[tokio::test]
async fn eof_fails_every_pending_call() -> Test {
    let (client, mut events, theirs) = pair();
    let mut daemon = BufReader::new(theirs);
    let calls: Vec<_> = (0..3)
        .map(|n| {
            let client = client.clone();
            tokio::spawn(async move {
                client
                    .call(&format!("v1.m{n}"), json!({}), CALL_TIMEOUT)
                    .await
            })
        })
        .collect();
    for _ in 0..3 {
        next_request(&mut daemon).await?;
    }
    drop(daemon);
    for call in calls {
        let failed = call.await?.err().ok_or("expected an error")?;
        assert_eq!(failed.code, "p2p.daemon-unavailable");
    }
    assert!(events.recv().await.is_none());
    assert!(client.is_closed());
    Ok(())
}

#[tokio::test]
async fn a_full_event_queue_sets_the_dropped_flag() -> Test {
    let (client, mut events, theirs) = pair();
    let mut daemon = BufReader::new(theirs);
    for n in 0..(EVENT_QUEUE + 5) {
        let event = json!({"seq": n, "type": "transfer.progress"});
        send(
            &mut daemon,
            json!({"jsonrpc":"2.0","method":"v1.event","params":event}),
        )
        .await?;
    }
    // A reply sent after the events shows the reader has handled all of them.
    let call = tokio::spawn({
        let client = client.clone();
        async move { client.call("v1.sync", json!({}), CALL_TIMEOUT).await }
    });
    let request = next_request(&mut daemon).await?;
    send(
        &mut daemon,
        json!({"jsonrpc":"2.0","id":request["id"],"result":0}),
    )
    .await?;
    call.await??;
    assert!(client.take_dropped());
    assert!(!client.take_dropped());
    let mut seen = 0;
    while events.try_recv().is_ok() {
        seen += 1;
    }
    assert_eq!(seen, EVENT_QUEUE);
    Ok(())
}
