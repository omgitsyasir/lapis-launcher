//! The client against a stand-in engine on a real named pipe.

#![allow(clippy::unwrap_used)] // its helpers are test code outside a test function

use std::sync::Mutex;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

use super::client::{Stopped, Timing, run};
use super::{Config, Event};

const QUICK: Timing = Timing {
    hello: Duration::from_secs(2),
    give_up: Duration::from_millis(1500),
    reconnect: Duration::from_millis(300),
    ask_every: Duration::from_millis(50),
};

fn config(name: &str) -> Config {
    Config {
        endpoint: format!(r"\\.\pipe\lapis-hudtest-{}-{name}", std::process::id()),
        token: "secret".into(),
    }
}

fn open(config: &Config) -> NamedPipeServer {
    ServerOptions::new().create(&config.endpoint).unwrap()
}

async fn ask(pipe: &mut BufReader<NamedPipeServer>) -> Value {
    let mut line = String::new();
    pipe.read_line(&mut line).await.unwrap();
    serde_json::from_str(&line).unwrap()
}

async fn say(pipe: &mut BufReader<NamedPipeServer>, message: Value) {
    let line = format!("{message}\n");
    pipe.write_all(line.as_bytes()).await.unwrap();
}

#[tokio::test]
async fn a_run_from_hello_to_its_end() {
    let config = config("run");
    let server = open(&config);
    let engine = async move {
        server.connect().await.unwrap();
        let mut pipe = BufReader::new(server);
        let hello = ask(&mut pipe).await;
        assert_eq!(hello["method"], "hello");
        assert_eq!(hello["params"]["token"], "secret");
        let answer = json!({ "protocolVersion": 1, "protocolMinor": 4, "gameId": "id" });
        say(
            &mut pipe,
            json!({ "jsonrpc": "2.0", "id": hello["id"], "result": answer }),
        )
        .await;
        for played in [10, 20] {
            let asked = ask(&mut pipe).await;
            assert_eq!(asked["method"], "sessionInfo");
            let answer = json!({ "playtimeSeconds": played, "gameName": "Celeste" });
            say(
                &mut pipe,
                json!({ "jsonrpc": "2.0", "id": asked["id"], "result": answer }),
            )
            .await;
        }
        say(
            &mut pipe,
            json!({ "jsonrpc": "2.0", "method": "suspended", "params": {} }),
        )
        .await;
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    let told = Mutex::new(Vec::new());
    let client = run(config, QUICK, |event| told.lock().unwrap().push(event));
    let (stopped, ()) = tokio::join!(client, engine);

    assert_eq!(stopped, Stopped::RunOver);
    let told = told.into_inner().unwrap();
    assert_eq!(
        told[0],
        Event::Connected {
            game_id: "id".into()
        }
    );
    let played: Vec<u64> = told
        .iter()
        .filter_map(|event| match event {
            Event::Session(info) => Some(info.played.as_secs()),
            _ => None,
        })
        .collect();
    assert_eq!(played, [10, 20]);
    assert_eq!(told.last(), Some(&Event::Suspended(true)));
}

#[tokio::test]
async fn a_token_refused_three_times_is_no_good() {
    let config = config("refused");
    let mut server = open(&config);
    let endpoint = config.endpoint.clone();
    let engine = async move {
        for _ in 0..3 {
            server.connect().await.unwrap();
            let mut pipe = BufReader::new(server);
            ask(&mut pipe).await;
            // The next instance first, so that the client never finds no pipe at all.
            server = ServerOptions::new()
                .first_pipe_instance(false)
                .create(&endpoint)
                .unwrap();
        }
    };
    let (stopped, ()) = tokio::join!(run(config, QUICK, |_| {}), engine);
    assert_eq!(stopped, Stopped::Rejected);
}

#[tokio::test]
async fn an_engine_that_is_not_there_is_given_up() {
    let stopped = run(config("nobody"), QUICK, |_| panic!("nobody spoke")).await;
    assert_eq!(stopped, Stopped::Unreachable);
}

#[tokio::test]
async fn a_run_that_is_over_ends_it_at_once() {
    let config = config("over");
    let server = open(&config);
    let engine = async move {
        server.connect().await.unwrap();
        let mut pipe = BufReader::new(server);
        let hello = ask(&mut pipe).await;
        let error = json!({ "code": -32000, "message": "x", "data": { "code": "ipc.runOver" } });
        say(
            &mut pipe,
            json!({ "jsonrpc": "2.0", "id": hello["id"], "error": error }),
        )
        .await;
        ask_end(&mut pipe).await;
    };
    let (stopped, ()) = tokio::join!(run(config, QUICK, |_| {}), engine);
    assert_eq!(stopped, Stopped::RunOver);
}

/// Waits for the client to hang up, so that it has read everything.
async fn ask_end(pipe: &mut BufReader<NamedPipeServer>) {
    let mut line = String::new();
    pipe.read_line(&mut line).await.ok();
}
