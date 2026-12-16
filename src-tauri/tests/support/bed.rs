//! A real engine in a temp folder, with games adopted into it, for the integration tests.

use std::path::PathBuf;
use std::sync::Arc;

use lapis_engine::{EngineError, GameEntity, GameMetadata, LapisEngine, LaunchAction};
use lapis_launcher_lib::library_edit::{add_local, set_actions, AddGameInput};

use super::{open, FakeReleases, Scratch, Test};

pub struct Bed {
    pub scratch: Scratch,
    pub engine: LapisEngine,
}

impl Bed {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let scratch = Scratch::new()?;
        let engine = open(&scratch, &Arc::new(FakeReleases::default())).await?;
        Ok(Self { scratch, engine })
    }

    pub fn data(&self) -> PathBuf {
        self.scratch.data()
    }

    /// An adopted game in a temp folder, installed through one launch action.
    pub async fn game(
        &self,
        name: &str,
        files: &[&str],
    ) -> Result<GameEntity, Box<dyn std::error::Error>> {
        self.game_with(name, files, None).await
    }

    /// `drm` is recorded as the title's protection, as a metadata provider would.
    pub async fn game_with(
        &self,
        name: &str,
        files: &[&str],
        drm: Option<&str>,
    ) -> Result<GameEntity, Box<dyn std::error::Error>> {
        let dir = self.scratch.0.join("games").join(name);
        for file in files.iter().chain(&["game.exe"]) {
            let path = dir.join(file);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(path, b"x")?;
        }
        let input = AddGameInput {
            title: name.to_owned(),
            install_dir: dir.to_string_lossy().into_owned(),
            canonical_id: Some("steam:480".to_owned()),
        };
        let added = add_local(&self.engine, input).await?;
        if let Some(drm) = drm {
            let mut metadata = GameMetadata::default();
            metadata.protection.drm = vec![drm.to_owned()];
            self.engine.set_metadata(added.id, metadata).await?;
        }
        let action = LaunchAction::primary("Play", "game.exe");
        Ok(set_actions(&self.engine, added.id, vec![action]).await?)
    }

    pub async fn finish(self, outcome: Test) -> Test {
        self.engine.shutdown().await;
        outcome
    }
}

pub fn code<T>(result: Result<T, EngineError>) -> Result<&'static str, Box<dyn std::error::Error>> {
    match result {
        Err(error) => Ok(error.code),
        Ok(_) => Err("expected an error".into()),
    }
}
