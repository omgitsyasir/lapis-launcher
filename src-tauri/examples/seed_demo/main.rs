//! Puts one game into an engine data folder, for trying the launcher by hand.
//!
//! `cargo run --example seed_demo -- <data_dir> <source_dir> [<canonical_id> [<title>]]
//!   [--details <folder>]`
//!
//! `source_dir` holds an executable. Its top-level files are installed into
//! `<data_dir>/games/demo`, with `save/` there declared as the game's save folder.
//! With a canonical id such as `steam:620` they go into `games/steam_620` instead,
//! and the game carries no metadata of its own.
//!
//! `--details <folder>` (a folder written by `pnpm dumps:export`, holding `details.json`
//! and its assets) then fills artwork, metadata, DLC and achievements through engine calls.

mod details;
mod details_file;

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
    const USAGE: &str = "usage: seed_demo <data_dir> <source_dir> [<canonical_id> [<title>]] \
                         [--details <folder>]";
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut details = None;
    if let Some(at) = args.iter().position(|arg| arg == "--details") {
        let mut flag = args.drain(at..);
        details = flag.nth(1).map(PathBuf::from);
        if details.is_none() || flag.next().is_some() {
            return Err(USAGE.into());
        }
    }
    let mut args = args.into_iter();
    let (Some(data_dir), Some(source_dir)) = (args.next(), args.next()) else {
        return Err(USAGE.into());
    };
    let mut text = || args.next().and_then(|arg| arg.into_string().ok());
    let game = Game::new(text(), text())?;
    let data_dir = std::path::absolute(data_dir)?;
    let source = std::path::absolute(source_dir)?;
    let executable = find_executable(&source)?;

    let mut config = EngineConfig::new(data_dir.clone());
    config.providers = vec![Arc::new(LocalFolder { source, executable })];
    let (engine, _) = LapisEngine::open(config).await?;
    let canonical_id = game.canonical_id.clone();
    let mut outcome = install(&engine, data_dir.join("games"), game).await;
    if let (Ok(()), Some(folder)) = (&outcome, details) {
        outcome = match std::path::absolute(folder) {
            Ok(folder) => seed_details(&engine, &canonical_id, &folder).await,
            Err(error) => Err(error.into()),
        };
    }
    engine.shutdown().await;
    outcome
}

/// The game to put in, the demo one unless another is named.
struct Game {
    canonical_id: CanonicalId,
    title: String,
    folder: String,
    source_key: String,
    metadata: GameMetadata,
}

impl Game {
    fn new(canonical_id: Option<String>, title: Option<String>) -> Result<Self, Box<dyn Error>> {
        let Some(id) = canonical_id else {
            return Ok(Self {
                canonical_id: CanonicalId::parse("local:seed-demo")?,
                title: "Seed Demo".to_owned(),
                folder: "demo".to_owned(),
                source_key: "seed-demo".to_owned(),
                metadata: GameMetadata {
                    description: Some("A game installed by the seed_demo example.".to_owned()),
                    developers: vec!["Lapis".to_owned()],
                    genres: vec!["Demo".to_owned()],
                    ..Default::default()
                },
            });
        };
        let canonical_id_parsed = CanonicalId::parse(&id)?;
        let folder: String = id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        Ok(Self {
            canonical_id: canonical_id_parsed,
            title: title.unwrap_or_else(|| id.clone()),
            source_key: folder.clone(),
            folder,
            metadata: GameMetadata::default(),
        })
    }
}

async fn seed_details(
    engine: &LapisEngine,
    canonical_id: &CanonicalId,
    folder: &Path,
) -> Result<(), Box<dyn Error>> {
    let games = engine.games().await?;
    let game = games
        .iter()
        .find(|game| &game.canonical_id == canonical_id)
        .ok_or("the installed game is not in the library")?;
    details::seed(engine, game.id, folder).await
}

async fn install(engine: &LapisEngine, games: PathBuf, game: Game) -> Result<(), Box<dyn Error>> {
    let title = game.title.clone();
    let mut events = engine.subscribe();
    let queued = engine
        .enqueue(TransferRequestDto {
            canonical_id: game.canonical_id,
            title: game.title,
            source: GameSource::new(GameSourceKind::Local, "local", &game.source_key),
            driver_key: "local".to_owned(),
            kind: TransferKind::Depot,
            destination: games.join(&game.folder),
            expected_tree_hash: None,
            driver_state: None,
            metadata: game.metadata,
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
            println!("installed {title}");
            Ok(())
        }
        (_, Some(error)) => Err(format!("{}: {}", error.code, error.message).into()),
        (state, None) => Err(format!("the transfer ended as {state:?}").into()),
    }
}
