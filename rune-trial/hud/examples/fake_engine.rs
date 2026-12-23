//! A stand-in for the engine: starts the HUD as a companion of a made-up run, answers it over
//! the real pipe, suspends and resumes the game, and ends the run.
//!
//! `cargo run --example fake_engine -- <hud.exe> [seconds] [icon file] [HUD arguments..]`

#[cfg(not(windows))]
fn main() {
    eprintln!("only on Windows");
}

#[cfg(windows)]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::windows::named_pipe::ServerOptions;

    let mut args = std::env::args().skip(1);
    let hud = args.next().ok_or("which HUD?")?;
    let seconds = args.next().map_or(Ok(8), |text| text.parse())?;
    let icon = args.next().filter(|path| !path.is_empty());

    let endpoint = format!(r"\\.\pipe\lapis-fake-{}", std::process::id());
    let server = ServerOptions::new().create(&endpoint)?;
    let mut child = std::process::Command::new(hud)
        .args(args)
        .env("LAPIS_IPC_ENDPOINT", &endpoint)
        .env("LAPIS_IPC_TOKEN", "0123456789abcdef".repeat(4))
        .spawn()?;
    println!("HUD is process {}", child.id());

    server.connect().await?;
    let mut pipe = BufReader::new(server);
    let start = Instant::now();
    let end = start + Duration::from_secs(seconds);
    let mut notices = [(2, "suspended"), (4, "resumed")].into_iter().peekable();
    let mut line = String::new();
    while Instant::now() < end {
        if let Some((_, method)) = notices.next_if(|(at, _)| start.elapsed().as_secs() >= *at) {
            println!("< {method}");
            let notice = json!({ "jsonrpc": "2.0", "method": method, "params": {} });
            pipe.write_all(format!("{notice}\n").as_bytes()).await?;
        }
        let wait = Duration::from_millis(200);
        match tokio::time::timeout(wait, pipe.read_line(&mut line)).await {
            // Half a line stays in `line` for the next round.
            Err(_) => continue,
            Ok(Ok(0)) => break,
            Ok(read) => read?,
        };
        let request: Value = serde_json::from_str(&line)?;
        line.clear();
        println!("> {}", request["method"]);
        let result = match request["method"].as_str() {
            Some("hello") => json!({
                "protocolVersion": 1,
                "protocolMinor": 4,
                "gameId": "6f1c2f0e-8a57-4a1c-9b55-0d8f4a2b7c11",
            }),
            _ => json!({
                "startedAt": "2026-01-02T03:04:05Z",
                "playtimeSeconds": 3840 + start.elapsed().as_secs(),
                "totalPlaytimeSeconds": 36754,
                "gameName": "Half-Life",
                "gameIconPath": icon,
                "attributes": {},
            }),
        };
        let answer = json!({ "jsonrpc": "2.0", "id": request["id"], "result": result });
        pipe.write_all(format!("{answer}\n").as_bytes()).await?;
    }
    drop(pipe);

    println!("the run is over");
    let closed = Instant::now();
    while closed.elapsed() < Duration::from_secs(5) {
        if let Some(status) = child.try_wait()? {
            println!("HUD left after {:?} with {status}", closed.elapsed());
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    child.kill()?;
    Err("the HUD outlived its run by 5 s and was killed".into())
}
