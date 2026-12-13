//! Two real lapis-p2p daemons on loopback, each under its own engine in a temp folder.
#![allow(dead_code)]

use std::error::Error;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use lapis_engine::{
    AcquisitionContext, AcquisitionProvider, DeliveredContent, Delivery, EngineConfig, LapisEngine,
    LaunchAction, ProviderError, ProviderFuture, TreeHash,
};
use lapis_extpack::args::PackRequest;
use lapis_extpack::{pack, Platform};
use lapis_launcher_lib::p2p::{Options, P2pEvent, P2pHost};
use serde_json::{json, Value};

use super::{test_key, FakeReleases, Scratch};

pub type Test = Result<(), Box<dyn Error>>;

pub const P2P_ID: &str = "lapis-p2p";

/// The two binaries the test needs, or `None` (after saying so) to skip.
pub fn binaries() -> Option<(PathBuf, PathBuf)> {
    let get = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_file())
    };
    match (get("LAPIS_P2P_BIN"), get("LAPIS_P2P_ACQUIRE_BIN")) {
        (Some(daemon), Some(acquire)) => Some((daemon, acquire)),
        _ => {
            eprintln!(
                "skipped: set LAPIS_P2P_BIN and LAPIS_P2P_ACQUIRE_BIN to the daemon and sidecar"
            );
            None
        }
    }
}

fn platform() -> Platform {
    if cfg!(windows) {
        Platform::Windows
    } else {
        Platform::Linux
    }
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    }
}

/// A signed lapis-p2p package for this platform around the two real binaries.
pub fn pack_p2p(work: &Path, daemon: &Path, acquire: &Path) -> Result<PathBuf, Box<dyn Error>> {
    test_key()?;
    let staging = work.join("staging");
    std::fs::create_dir_all(staging.join("bin"))?;
    let (sidecar, daemon_name) = (exe("lapis-p2p-acquire"), exe("lapis-p2p"));
    std::fs::copy(acquire, staging.join("bin").join(&sidecar))?;
    std::fs::copy(daemon, staging.join("bin").join(&daemon_name))?;
    let template = json!({
        "schemaVersion": 1, "id": P2P_ID, "version": "0.1.0", "kind": "Acquisition",
        "displayName": "Peer-to-peer (lapis-p2p)", "provides": ["acquisition:p2p"],
        "permissions": ["network"], "platforms": [platform().name()],
        "entryPoints": [format!("bin/{sidecar}"), format!("bin/{daemon_name}")],
    });
    std::fs::write(work.join("template.json"), template.to_string())?;
    let packed = pack::pack(&PackRequest {
        manifest: work.join("template.json"),
        platform: platform(),
        root: staging,
        out: work.join("out"),
        version: None,
    })?;
    Ok(packed.zip)
}

/// Delivers a whole fixture folder, so a game is installed with a known tree hash.
#[derive(Debug)]
pub struct LocalCopy(pub PathBuf);

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

impl AcquisitionProvider for LocalCopy {
    fn key(&self) -> &str {
        "local"
    }

    fn acquire(&self, context: AcquisitionContext) -> ProviderFuture<'_> {
        Box::pin(async move {
            let fail = |e: String| ProviderError {
                code: "test.copy".to_owned(),
                message: e,
                retryable: false,
                action: None,
            };
            copy_dir(&self.0, &context.staging_dir).map_err(|e| fail(e.to_string()))?;
            let tree = lapis_fs::hash_tree(&self.0).map_err(|e| fail(e.to_string()))?;
            Ok(Delivery {
                expected_tree_hash: Some(
                    TreeHash::from_hex(tree.root.hex()).ok_or_else(|| fail("hash".to_owned()))?,
                ),
                content: DeliveredContent {
                    actions: vec![LaunchAction::primary("Play", "game.exe")],
                    ..Default::default()
                },
            })
        })
    }
}

pub struct Node {
    pub scratch: Scratch,
    pub engine: LapisEngine,
    pub host: P2pHost,
    pub events: Arc<Mutex<Vec<P2pEvent>>>,
    pub data_dir: PathBuf,
}

fn free_port() -> Result<u16, Box<dyn Error>> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

/// An engine with the p2p extension installed, trusted, approved and enabled, and a host that
/// starts its daemon on loopback ports.
pub async fn node(zip: &Path, provider: Option<LocalCopy>) -> Result<Node, Box<dyn Error>> {
    let scratch = Scratch::new()?;
    let mut config = EngineConfig::new(scratch.data());
    config.ipc = false;
    config.release_source = Arc::new(FakeReleases::default());
    if let Some(provider) = provider {
        config.providers = vec![Arc::new(provider)];
    }
    let (engine, _) = LapisEngine::open(config).await?;
    let installed = engine.install_extension_file(zip).await?;
    let key = installed.publisher_key.clone().ok_or("no publisher key")?;
    engine.trust_publisher(&key, "Test publisher").await?;
    engine.approve(P2P_ID, &installed.version).await?;
    engine.set_enabled(P2P_ID, true).await?;
    let listen = json!([
        format!("quic://127.0.0.1:{}", free_port()?),
        format!("tcp://127.0.0.1:{}", free_port()?)
    ]);
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&events);
    let emit = Arc::new(move |event: P2pEvent| {
        if let Ok(mut all) = sink.lock() {
            all.push(event);
        }
    });
    let options = Options {
        extra_config: vec![("listen.addresses".to_owned(), listen)],
    };
    let data_dir = scratch.data();
    let host = P2pHost::start(engine.clone(), data_dir.clone(), options, emit);
    Ok(Node {
        scratch,
        engine,
        host,
        events,
        data_dir,
    })
}

/// Polls `check` until it gives `Some`, or fails after `limit`.
pub async fn until<T, F, Fut>(
    what: &str,
    limit: Duration,
    mut check: F,
) -> Result<T, Box<dyn Error>>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Option<T>>,
{
    let end = Instant::now() + limit;
    loop {
        if let Some(found) = check().await {
            return Ok(found);
        }
        if Instant::now() > end {
            return Err(format!("timed out waiting for {what}").into());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Whether a process with this id is alive.
pub fn alive(pid: u64) -> bool {
    if cfg!(windows) {
        std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&format!(" {pid} ")))
            .unwrap_or(false)
    } else {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

pub fn daemon_json(node: &Node) -> Option<Value> {
    let path = node
        .data_dir
        .join("extension-data")
        .join(P2P_ID)
        .join("daemon.json");
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}
