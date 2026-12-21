//! Live library operations: listing, details, launching, search and adding games.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use lapis_domain::PlaytimeDay;
use lapis_engine::{
    EngineError, GameEntity, GameProbe, LaunchRequestDto, LaunchResult, PresenceTextDto,
    ProbeTarget, SearchResult, TagCatalog,
};
use uuid::Uuid;

use super::LiveBackend;
use crate::details_dto::GameDetails;
use crate::details_map::to_details;
use crate::emulator_build;
use crate::error::engine_error;
use crate::library_edit::{self, AddGameInput};
use crate::metadata_provider::resolve;
use crate::play_info::{PlayInfo, play_info};
use crate::run_attributes::launch_attributes;

impl LiveBackend {
    /// Active acquisition drivers offered by enabled extensions (e.g. `depot` from
    /// `lapis-acquire-depot`), labeled with each extension's display name. Registry lookup
    /// failures degrade to no synthetic sources instead of breaking the library listing.
    async fn acquisition_drivers(&self) -> Vec<crate::acquisition_sources::AcquisitionDriver> {
        let Ok(engine) = self.engine() else {
            return Vec::new();
        };
        let Ok(registry) = engine.registry().await else {
            return Vec::new();
        };
        if registry.acquisition.is_empty() {
            return Vec::new();
        }
        let labels: Vec<(String, String)> = engine
            .extensions()
            .await
            .map(|overview| {
                overview
                    .extensions
                    .iter()
                    .map(|ext| (ext.id.clone(), ext.display_name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let capabilities: Vec<(&str, &str)> = registry
            .acquisition
            .iter()
            .map(|cap| (cap.extension_id.as_str(), cap.key.as_str()))
            .collect();
        crate::acquisition_sources::acquisition_drivers(&capabilities, &labels)
    }

    pub async fn list_games(&self) -> Result<Vec<GameEntity>, EngineError> {
        let games = self.engine()?.games().await?;
        let drivers = self.acquisition_drivers().await;
        Ok(games
            .into_iter()
            .map(|game| {
                let game = crate::acquisition_sources::with_acquisition_sources(game, &drivers);
                self.shown(game)
            })
            .collect())
    }

    pub async fn get_game(&self, id: Uuid) -> Result<Option<GameEntity>, EngineError> {
        let drivers = self.acquisition_drivers().await;
        Ok(self.engine()?.game(id).await?.map(|game| {
            let game = crate::acquisition_sources::with_acquisition_sources(game, &drivers);
            self.shown(game)
        }))
    }

    pub async fn game_details(
        &self,
        canonical_id: String,
    ) -> Result<Option<GameDetails>, EngineError> {
        let engine = self.engine()?;
        let Some(root) = self.media_root.as_deref() else {
            return Ok(None);
        };
        let games = engine.games().await?;
        let Some(game) = games
            .iter()
            .find(|game| game.canonical_id.to_string() == canonical_id)
        else {
            return Ok(None);
        };
        let achievements = engine.achievements(game.id).await?;
        Ok(Some(to_details(game, &achievements, root)))
    }

    pub async fn launch_game(
        &self,
        mut request: LaunchRequestDto,
    ) -> Result<LaunchResult, EngineError> {
        request.attributes = launch_attributes(request.attributes);
        let engine = self.engine()?;
        emulator_build::refresh(engine, request.game_id).await?;
        engine.launch(request).await
    }

    pub async fn stop_game(&self, game_id: Uuid) -> Result<(), EngineError> {
        self.engine()?.stop(game_id).await
    }

    pub async fn suspend_game(&self, game_id: Uuid) -> Result<(), EngineError> {
        self.engine()?.suspend_game(game_id).await
    }

    pub async fn resume_game(&self, game_id: Uuid) -> Result<(), EngineError> {
        self.engine()?.resume_game(game_id).await
    }

    pub async fn play_info(&self, game_id: Uuid) -> Result<PlayInfo, EngineError> {
        let game = self
            .engine()?
            .game(game_id)
            .await?
            .ok_or_else(|| engine_error("game.notFound", "No such game."))?;
        Ok(play_info(&game))
    }

    pub async fn playtime_days(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        utc_offset_minutes: i32,
        device_id: Option<String>,
    ) -> Result<Vec<PlaytimeDay>, EngineError> {
        self.engine()?
            .playtime_days(from, to, utc_offset_minutes, device_id.as_deref())
            .await
    }

    pub async fn run_attributes(
        &self,
        game_id: Uuid,
    ) -> Result<BTreeMap<String, String>, EngineError> {
        self.engine()?.run_attributes(game_id).await
    }

    pub async fn set_run_attributes(
        &self,
        game_id: Uuid,
        changes: BTreeMap<String, Option<String>>,
    ) -> Result<BTreeMap<String, String>, EngineError> {
        self.engine()?.set_run_attributes(game_id, changes).await
    }

    pub async fn presence_text(
        &self,
        game_id: Uuid,
        language: String,
    ) -> Result<Option<PresenceTextDto>, EngineError> {
        self.engine()?.presence_text(game_id, &language).await
    }

    pub async fn search_games(
        &self,
        query: String,
        limit: u32,
        provider: Option<String>,
    ) -> Result<SearchResult, EngineError> {
        let engine = self.engine()?;
        let namespace = resolve(&engine.registry().await?, provider.as_deref())?;
        engine.search_games(&namespace, &query, limit).await
    }

    pub async fn discover_tags(&self, provider: Option<String>) -> Result<TagCatalog, EngineError> {
        let engine = self.engine()?;
        let namespace = resolve(&engine.registry().await?, provider.as_deref())?;
        engine.discover_tags(&namespace).await
    }

    pub async fn list_by_tag(
        &self,
        tag_id: String,
        limit: u32,
        provider: Option<String>,
    ) -> Result<SearchResult, EngineError> {
        let engine = self.engine()?;
        let namespace = resolve(&engine.registry().await?, provider.as_deref())?;
        engine.list_by_tag(&namespace, &tag_id, limit).await
    }

    pub async fn add_catalog_game(
        &self,
        canonical_id: String,
        title: String,
    ) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.add_catalog_game(canonical_id, title).await?;
        Ok(self.shown(game))
    }

    pub async fn add_local_game(&self, input: AddGameInput) -> Result<GameEntity, EngineError> {
        let game = library_edit::add_local(self.engine()?, input).await?;
        Ok(self.shown(game))
    }

    pub async fn probe_game_folder(&self, target: ProbeTarget) -> Result<GameProbe, EngineError> {
        self.engine()?.probe_game_folder(target).await
    }

    pub async fn game_probe(&self, game_id: Uuid) -> Result<Option<GameProbe>, EngineError> {
        Ok(self
            .engine()?
            .game(game_id)
            .await?
            .and_then(|game| game.probe))
    }
}
