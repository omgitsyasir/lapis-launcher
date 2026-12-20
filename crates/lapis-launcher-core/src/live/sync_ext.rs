//! Live sync, remote and extension operations.

use lapis_domain::Dataset;
use lapis_engine::{
    ConflictChoice, EngineError, ExtensionConfigDto, ExtensionProcessDto, ExtensionUpdate,
    ExtensionsOverview, InstalledExtension, PendingActionDto, RegistryDto, RemoteDto,
    ResolveResult, SyncConflictDto, SyncPassReport, SyncStatusDto, UpdateOptions,
};
use serde_json::Value;
use uuid::Uuid;

use super::LiveBackend;
use crate::error::engine_error;
use crate::extension_install::{
    InstallSourceDto, check_folder_path, check_zip_path, ensure_enableable,
};
use crate::remote_schema::{self, RemoteSchemaDto};
use crate::sync_remotes::{check_remote_method, check_remote_owner, with_remote_id};

impl LiveBackend {
    pub async fn sync_status(&self) -> Result<SyncStatusDto, EngineError> {
        self.engine()?.sync_status().await
    }

    pub async fn sync_now(&self, remote_id: Option<String>) -> Result<SyncPassReport, EngineError> {
        self.engine()?.sync_now(remote_id.as_deref()).await
    }

    pub async fn list_conflicts(
        &self,
        game_id: Option<Uuid>,
    ) -> Result<Vec<SyncConflictDto>, EngineError> {
        self.engine()?.list_conflicts(game_id).await
    }

    pub async fn resolve_conflict(
        &self,
        conflict_id: String,
        choice: ConflictChoice,
    ) -> Result<ResolveResult, EngineError> {
        self.engine()?.resolve_conflict(&conflict_id, choice).await
    }

    pub async fn pending_actions(
        &self,
        game_id: Uuid,
    ) -> Result<Vec<PendingActionDto>, EngineError> {
        self.engine()?.pending_actions(game_id).await
    }

    pub async fn accept_actions(&self, game_id: Uuid, ids: Vec<String>) -> Result<(), EngineError> {
        self.engine()?.accept_actions(game_id, ids).await
    }

    pub async fn reject_actions(&self, game_id: Uuid, ids: Vec<String>) -> Result<(), EngineError> {
        self.engine()?.reject_actions(game_id, ids).await
    }

    pub async fn remotes(&self) -> Result<Vec<RemoteDto>, EngineError> {
        self.engine()?.remotes().await
    }

    pub async fn add_remote(
        &self,
        extension_id: String,
        config: Value,
        name: Option<String>,
    ) -> Result<RemoteDto, EngineError> {
        self.engine()?.add_remote(&extension_id, config, name).await
    }

    pub async fn update_remote(
        &self,
        remote_id: String,
        config: Value,
    ) -> Result<RemoteDto, EngineError> {
        self.engine()?.update_remote(&remote_id, config).await
    }

    pub async fn rename_remote(
        &self,
        remote_id: String,
        name: String,
    ) -> Result<RemoteDto, EngineError> {
        self.engine()?.rename_remote(&remote_id, &name).await
    }

    pub async fn set_remote_datasets(
        &self,
        remote_id: String,
        datasets: Vec<Dataset>,
    ) -> Result<RemoteDto, EngineError> {
        self.engine()?
            .set_remote_datasets(&remote_id, datasets)
            .await
    }

    pub async fn remove_remote(&self, remote_id: String) -> Result<(), EngineError> {
        self.engine()?.remove_remote(&remote_id).await
    }

    pub async fn extension_processes(&self) -> Result<Vec<ExtensionProcessDto>, EngineError> {
        self.engine()?.extension_processes().await
    }

    /// Calls `authorize`, `test`, `unlock`, `lock` or `status` of one instance. Params and
    /// results carry secrets, so they are never logged here.
    pub async fn remote_call(
        &self,
        extension_id: String,
        remote_id: String,
        method: String,
        params: Value,
    ) -> Result<Value, EngineError> {
        check_remote_method(&method)?;
        let params = with_remote_id(params, &remote_id)?;
        let engine = self.engine()?;
        let remotes = engine.remotes().await?;
        let pairs = remotes
            .iter()
            .map(|r| (r.remote_id.as_str(), r.extension_id.as_str()));
        check_remote_owner(pairs, &extension_id, &remote_id)?;
        engine.extension_call(&extension_id, &method, params).await
    }

    pub async fn remote_schema(
        &self,
        extension_id: String,
    ) -> Result<RemoteSchemaDto, EngineError> {
        let overview = self.engine()?.extensions().await?;
        let extension = overview
            .extensions
            .iter()
            .find(|e| e.id == extension_id)
            .ok_or_else(|| engine_error("extension.notFound", "that extension is not installed"))?;
        remote_schema::read(extension)
    }

    pub async fn list_extensions(&self) -> Result<ExtensionsOverview, EngineError> {
        self.engine()?.extensions().await
    }

    pub async fn extension_registry(&self) -> Result<RegistryDto, EngineError> {
        self.engine()?.registry().await
    }

    pub async fn reload_extensions(&self) -> Result<(), EngineError> {
        self.engine()?.reload().await
    }

    pub async fn set_extension_enabled(
        &self,
        id: String,
        enabled: bool,
    ) -> Result<(), EngineError> {
        let engine = self.engine()?;
        if enabled {
            ensure_enableable(&engine.extensions().await?, &id, true)?;
        }
        engine.set_enabled(&id, enabled).await
    }

    pub async fn install_extension(
        &self,
        source: InstallSourceDto,
    ) -> Result<InstalledExtension, EngineError> {
        self.engine()?
            .install_extension(&source.repo(), source.options())
            .await
    }

    pub async fn install_extension_file(
        &self,
        path: String,
    ) -> Result<InstalledExtension, EngineError> {
        let path = check_zip_path(&path)?;
        self.engine()?.install_extension_file(&path).await
    }

    pub async fn install_extension_folder(
        &self,
        path: String,
    ) -> Result<InstalledExtension, EngineError> {
        let path = check_folder_path(&path)?;
        self.engine()?.install_extension_folder(&path).await
    }

    pub async fn uninstall_extension(&self, id: String) -> Result<(), EngineError> {
        self.engine()?.uninstall_extension(&id).await
    }

    pub async fn check_extension_updates(&self) -> Result<Vec<ExtensionUpdate>, EngineError> {
        self.engine()?
            .check_extension_updates(UpdateOptions::default())
            .await
    }

    pub async fn update_extension(
        &self,
        id: String,
    ) -> Result<Option<InstalledExtension>, EngineError> {
        self.engine()?
            .update_extension(&id, UpdateOptions::default())
            .await
    }

    pub async fn extension_config(&self, id: String) -> Result<ExtensionConfigDto, EngineError> {
        self.engine()?.extension_config(&id).await
    }

    pub async fn set_extension_config(
        &self,
        id: String,
        value: Value,
    ) -> Result<ExtensionConfigDto, EngineError> {
        let engine = self.engine()?;
        engine.set_extension_config(&id, value).await?;
        engine.extension_config(&id).await
    }
}
