//! Puts one game into an engine data folder, for trying the launcher by hand.
//!
//! `cargo run --example seed_demo -- <data_dir> <source_dir>`
//!
//! `source_dir` holds an executable. Its top-level files are installed into
//! `<data_dir>/games/demo`, with `save/` there declared as the game's save folder.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lapis_engine::{
    AcquisitionContext, AcquisitionProvider, CanonicalId, DeliveredContent, Delivery, EngineConfig,
    EngineEvent, GameMetadata, GameSource, GameSourceKind, LapisEngine, LaunchAction,
    ProviderError, ProviderFuture, TransferKind, TransferRequestDto, TransferState,
};
use tokio::sync::broadcast::error::RecvError;

/// Copies the files of one folder. Serves the driver key `local`.
#[derive(Debug)]
struct LocalFolder {
    source: PathBuf,
    executable: String,
}

impl AcquisitionProvider for LocalFolder {
    fn key(&self) -> &str {
        "local"
    }

    fn acquire(&self, context: AcquisitionContext) -> ProviderFuture<'_> {
        let source = self.source.clone();
        let executable = self.executable.clone();
        Box::pin(async move {
            let (staging, cancel) = (context.staging_dir, context.cancel);
            let copy = tokio::task::spawn_blocking(move || -> std::io::Result<()> {
                for entry in std::fs::read_dir(source)? {
                    let entry = entry?;
                    if cancel.is_cancelled() {
                        break;
                    }
                    if entry.file_type()?.is_file() {
                        std::fs::copy(entry.path(), staging.join(entry.file_name()))?;
                    }
                }
                Ok(())
            });
            let failed = |message: String| ProviderError {
                code: "local.copy".to_owned(),
                message,
                retryable: true,
                action: None,
            };
            copy.await
                .map_err(|e| failed(e.to_string()))?
                .map_err(|e| failed(e.to_string()))?;
            let save_paths = serde_json::from_value(serde_json::json!([
                { "path": "{InstallDir}/save", "kind": "File" }
            ]))
            .map_err(|e| failed(e.to_string()))?;
            Ok(Delivery {
                expected_tree_hash: None,
                content: DeliveredContent {
                    actions: vec![LaunchAction::primary("Play", executable)],
                    save_paths,
                    ..Default::default()
                },
            })
        })
    }
}

/// The first `.exe` of the folder, or else the first script Windows can start.
fn find_executable(source: &Path) -> Result<String, Box<dyn Error>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(source)? {
        if let Ok(name) = entry?.file_name().into_string() {
            names.push(name);
        }
    }
    names.sort();
    ["exe", "cmd", "bat", "sh"]
        .iter()
        .find_map(|wanted| {
            names.iter().find(|name| {
                Path::new(name)
                    .extension()
                    .is_some_and(|found| found.eq_ignore_ascii_case(wanted))
            })
        })
        .cloned()
        .ok_or_else(|| "the source folder holds no executable".into())
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(data_dir), Some(source_dir)) = (args.next(), args.next()) else {
        return Err("usage: seed_demo <data_dir> <source_dir>".into());
    };
    let data_dir = std::path::absolute(data_dir)?;
    let source = std::path::absolute(source_dir)?;
    let executable = find_executable(&source)?;

    let mut config = EngineConfig::new(data_dir.clone());
    config.providers = vec![Arc::new(LocalFolder { source, executable })];
    let (engine, _) = LapisEngine::open(config).await?;
    let outcome = install(&engine, data_dir.join("games").join("demo")).await;
    engine.shutdown().await;
    outcome
}

async fn install(engine: &LapisEngine, destination: PathBuf) -> Result<(), Box<dyn Error>> {
    let mut events = engine.subscribe();
    let queued = engine
        .enqueue(TransferRequestDto {
            canonical_id: CanonicalId::parse("local:seed-demo")?,
            title: "Seed Demo".to_owned(),
            source: GameSource::new(GameSourceKind::Local, "local", "seed-demo"),
            driver_key: "local".to_owned(),
            kind: TransferKind::Depot,
            destination,
            expected_tree_hash: None,
            driver_state: None,
            metadata: GameMetadata {
                description: Some("A game installed by the seed_demo example.".to_owned()),
                developers: vec!["Lapis".to_owned()],
                genres: vec!["Demo".to_owned()],
                ..Default::default()
            },
        })
        .await?;

    let mut job = queued.job;
    while !matches!(
        job.state,
        TransferState::Completed | TransferState::Failed | TransferState::Cancelled
    ) {
        match events.recv().await {
            Ok(EngineEvent::TransferChanged { job: changed }) if changed.id == job.id => {
                job = changed;
            }
            // Events were missed: read the job again.
            Ok(EngineEvent::Resync) | Err(RecvError::Lagged(_)) => {
                job = engine.job(job.id).await?.ok_or("the job is gone")?;
            }
            Ok(_) => {}
            Err(RecvError::Closed) => break,
        }
    }
    match (job.state, job.error) {
        (TransferState::Completed, _) => {
            println!("installed Seed Demo");
            Ok(())
        }
        (_, Some(error)) => Err(format!("{}: {}", error.code, error.message).into()),
        (state, None) => Err(format!("the transfer ended as {state:?}").into()),
    }
}
