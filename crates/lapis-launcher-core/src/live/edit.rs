//! Live editing operations: rules, details, versions, scripts, processor, extension settings.

use std::path::PathBuf;

use lapis_domain::{AchievementSource, ConfigPathRule, GameScripts, LaunchAction, SavePathRule};
use lapis_engine::{
    AchievementFormatDto, AchievementSourceTest, ConfigPathTest, EngineError, GameEntity,
    GameProcessorConfig, Hook, InstalledVersionInput, PreUpdateSnapshot, ProcessorRecord,
    ProcessorStatus, RefreshResult, RuleSuggestions, SaveSuggestions, ScriptHook, ScriptReport,
    UninstallPlan, UninstallReport, UserDetailsInput, VersionCheck,
};
use serde_json::{Map, Value};
use uuid::Uuid;

use super::LiveBackend;
use crate::artwork_paths::absolutize;
use crate::library_edit;
use crate::uninstall_options::{UninstallChoice, to_options};

impl LiveBackend {
    pub async fn suggest_save_paths(&self, game_id: Uuid) -> Result<SaveSuggestions, EngineError> {
        self.engine()?.suggest_save_paths(game_id).await
    }

    pub async fn suggest_rules(&self, game_id: Uuid) -> Result<RuleSuggestions, EngineError> {
        self.engine()?.suggestions(game_id).await
    }

    pub async fn set_game_actions(
        &self,
        game_id: Uuid,
        actions: Vec<LaunchAction>,
    ) -> Result<GameEntity, EngineError> {
        let game = library_edit::set_actions(self.engine()?, game_id, actions).await?;
        Ok(self.shown(game))
    }

    pub async fn set_game_save_paths(
        &self,
        game_id: Uuid,
        rules: Vec<SavePathRule>,
    ) -> Result<GameEntity, EngineError> {
        let game = library_edit::set_save_paths(self.engine()?, game_id, rules).await?;
        Ok(self.shown(game))
    }

    pub async fn set_achievement_sources(
        &self,
        game_id: Uuid,
        rules: Vec<AchievementSource>,
    ) -> Result<GameEntity, EngineError> {
        let game = self
            .engine()?
            .set_achievement_sources(game_id, rules)
            .await?;
        Ok(self.shown(game))
    }

    pub async fn achievement_formats(&self) -> Result<Vec<AchievementFormatDto>, EngineError> {
        Ok(self.engine()?.achievement_formats())
    }

    pub async fn test_achievement_source(
        &self,
        game_id: Uuid,
        rule: AchievementSource,
    ) -> Result<AchievementSourceTest, EngineError> {
        self.engine()?.test_achievement_source(game_id, rule).await
    }

    pub async fn set_config_paths(
        &self,
        game_id: Uuid,
        rules: Vec<ConfigPathRule>,
    ) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.set_config_paths(game_id, rules).await?;
        Ok(self.shown(game))
    }

    pub async fn test_config_path(
        &self,
        game_id: Uuid,
        rule: ConfigPathRule,
    ) -> Result<ConfigPathTest, EngineError> {
        self.engine()?.test_config_path(game_id, rule).await
    }

    pub async fn set_user_details(
        &self,
        game_id: Uuid,
        input: UserDetailsInput,
    ) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.set_user_details(game_id, input).await?;
        Ok(self.shown(game))
    }

    pub async fn set_title(&self, game_id: Uuid, title: String) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.set_title(game_id, title).await?;
        Ok(self.shown(game))
    }

    pub async fn relink_game(
        &self,
        game_id: Uuid,
        canonical_id: String,
    ) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.relink_game(game_id, canonical_id).await?;
        Ok(self.shown(game))
    }

    pub async fn set_install_dir(
        &self,
        game_id: Uuid,
        path: Option<PathBuf>,
    ) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.set_install_dir(game_id, path).await?;
        Ok(self.shown(game))
    }

    pub async fn refresh_metadata(
        &self,
        game_id: Uuid,
        replace: bool,
    ) -> Result<RefreshResult, EngineError> {
        let mut result = library_edit::refresh(self.engine()?, game_id, replace).await?;
        if let Some(root) = &self.media_root {
            absolutize(&mut result.game, root);
        }
        Ok(result)
    }

    pub async fn uninstall_plan(
        &self,
        game_id: Uuid,
        choice: UninstallChoice,
    ) -> Result<UninstallPlan, EngineError> {
        self.engine()?
            .uninstall_plan(game_id, to_options(&choice))
            .await
    }

    pub async fn uninstall_game(
        &self,
        game_id: Uuid,
        choice: UninstallChoice,
    ) -> Result<UninstallReport, EngineError> {
        self.engine()?
            .uninstall_game(game_id, to_options(&choice))
            .await
    }

    pub async fn set_dlc_active(
        &self,
        game_id: Uuid,
        dlc_id: String,
        active: Option<bool>,
    ) -> Result<GameEntity, EngineError> {
        let game = self
            .engine()?
            .set_dlc_active(game_id, &dlc_id, active)
            .await?;
        Ok(self.shown(game))
    }

    pub async fn set_installed_version(
        &self,
        game_id: Uuid,
        version: Option<InstalledVersionInput>,
    ) -> Result<GameEntity, EngineError> {
        let game = self
            .engine()?
            .set_installed_version(game_id, version)
            .await?;
        Ok(self.shown(game))
    }

    pub async fn check_latest_version(&self, game_id: Uuid) -> Result<VersionCheck, EngineError> {
        self.engine()?.check_latest_version(game_id).await
    }

    pub async fn snapshot_before_update(
        &self,
        game_id: Uuid,
        reason: String,
    ) -> Result<PreUpdateSnapshot, EngineError> {
        self.engine()?
            .snapshot_before_update(game_id, &reason)
            .await
    }

    pub async fn set_game_scripts(
        &self,
        game_id: Uuid,
        scripts: GameScripts,
    ) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.set_game_scripts(game_id, scripts).await?;
        Ok(self.shown(game))
    }

    pub async fn set_game_processor(
        &self,
        game_id: Uuid,
        config: GameProcessorConfig,
    ) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.set_game_processor(game_id, config).await?;
        Ok(self.shown(game))
    }

    pub async fn rerun_processor(&self, game_id: Uuid) -> Result<ProcessorRecord, EngineError> {
        self.engine()?.rerun_processor(game_id).await
    }

    pub async fn clear_processor_cache(&self, game_id: Uuid) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.clear_processor_cache(game_id).await?;
        Ok(self.shown(game))
    }

    pub async fn processor_status(
        &self,
        game_id: Uuid,
    ) -> Result<Option<ProcessorStatus>, EngineError> {
        Ok(self
            .engine()?
            .game(game_id)
            .await?
            .map(|game| game.processor.status))
    }

    pub async fn test_script(
        &self,
        game_id: Option<Uuid>,
        hook: Hook,
        script: ScriptHook,
    ) -> Result<ScriptReport, EngineError> {
        self.engine()?.test_script(game_id, hook, script).await
    }

    pub async fn recalculate_install_size(&self, game_id: Uuid) -> Result<u64, EngineError> {
        self.engine()?.recalculate_install_size(game_id).await
    }

    pub async fn cancel_metadata_refresh(&self, game_id: Uuid) -> Result<bool, EngineError> {
        library_edit::cancel_refresh(self.engine()?, game_id).await
    }

    pub async fn game_extension_settings(
        &self,
        game_id: Uuid,
        extension_id: String,
    ) -> Result<Map<String, Value>, EngineError> {
        self.engine()?
            .game_extension_settings(game_id, &extension_id)
            .await
    }

    pub async fn set_game_extension_settings(
        &self,
        game_id: Uuid,
        extension_id: String,
        values: Map<String, Value>,
    ) -> Result<Map<String, Value>, EngineError> {
        self.engine()?
            .set_game_extension_settings(game_id, &extension_id, values)
            .await
    }

    pub async fn effective_game_extension_settings(
        &self,
        game_id: Uuid,
        extension_id: String,
    ) -> Result<Map<String, Value>, EngineError> {
        self.engine()?
            .effective_game_extension_settings(game_id, &extension_id)
            .await
    }
}
