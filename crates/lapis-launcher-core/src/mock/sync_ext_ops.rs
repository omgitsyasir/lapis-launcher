//! Sync, conflicts, pending actions, remotes, and extensions methods for [`MockBackend`].

use chrono::Utc;
use lapis_domain::{
    Dataset, ExtensionKind, ExtensionSource, InstalledExtension, Permission, RemoteEncryption,
    RemoteState, RemoteStatus,
};
use lapis_engine::{
    ConflictChoice, EngineError, EngineEvent, ExtensionConfigDto, ExtensionProcessDto,
    ExtensionUpdate, ExtensionsOverview, PendingActionDto, RegistryDto, RemoteDto,
    RemotePassReport, ResolveResult, SyncConflictDto, SyncEventState, SyncPassReport,
    SyncStatusDto,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{MockBackend, state::MockExtConfig};
use crate::error::engine_error;
use crate::extension_install::{
    InstallSourceDto, check_folder_path, check_zip_path, ensure_enableable,
};
use crate::remote_schema::RemoteSchemaDto;
use crate::sync_remotes::{check_remote_method, check_remote_owner, with_remote_id};

fn sync_changed(state: SyncEventState, remote_id: String) -> EngineEvent {
    EngineEvent::SyncStateChanged {
        state,
        remote_id: Some(remote_id),
        game_ids: None,
        datasets: None,
        error: None,
    }
}

impl MockBackend {
    pub async fn sync_status(&self) -> Result<SyncStatusDto, EngineError> {
        Ok(self.lock().sync_status())
    }

    pub async fn sync_now(&self, remote_id: Option<String>) -> Result<SyncPassReport, EngineError> {
        let ids: Vec<String> = {
            let s = self.lock();
            match &remote_id {
                Some(id) if !s.remotes.iter().any(|r| r.remote_id == *id) => {
                    return Err(engine_error("sync.remoteNotFound", "No such remote."));
                }
                Some(id) => vec![id.clone()],
                None => s.remotes.iter().map(|r| r.remote_id.clone()).collect(),
            }
        };
        for id in &ids {
            self.events
                .publish(sync_changed(SyncEventState::Syncing, id.clone()));
        }
        let now = Utc::now();
        {
            let mut s = self.lock();
            s.last_sync_at = Some(now);
            for r in &mut s.remotes {
                if ids.contains(&r.remote_id) {
                    r.last_sync_at = Some(now);
                }
            }
        }
        let mut reports = Vec::with_capacity(ids.len());
        for id in ids {
            self.events
                .publish(sync_changed(SyncEventState::Synced, id.clone()));
            reports.push(RemotePassReport {
                remote_id: id,
                state: SyncEventState::Synced,
                pulled: 0,
                pushed: 0,
                applied: 0,
                conflicts: Vec::new(),
                missing_blobs: 0,
                error: None,
            });
        }
        Ok(SyncPassReport { remotes: reports })
    }

    pub async fn list_conflicts(
        &self,
        game_id: Option<Uuid>,
    ) -> Result<Vec<SyncConflictDto>, EngineError> {
        let s = self.lock();
        Ok(s.conflicts
            .iter()
            .filter(|c| game_id.is_none_or(|id| c.game_id == id))
            .cloned()
            .collect())
    }

    pub async fn resolve_conflict(
        &self,
        conflict_id: String,
        _choice: ConflictChoice,
    ) -> Result<ResolveResult, EngineError> {
        let (game_id, save_id, by_device_id) = self.lock().resolve_conflict_state(&conflict_id)?;
        self.events.publish(EngineEvent::ConflictResolved {
            conflict_id,
            game_id,
            save_id: save_id.clone(),
            by_device_id,
        });
        Ok(ResolveResult { save_id })
    }

    pub async fn pending_actions(
        &self,
        game_id: Uuid,
    ) -> Result<Vec<PendingActionDto>, EngineError> {
        let s = self.lock();
        let _ = s.game(game_id)?;
        Ok(s.pending_actions.get(&game_id).cloned().unwrap_or_default())
    }

    pub async fn accept_actions(&self, game_id: Uuid, ids: Vec<String>) -> Result<(), EngineError> {
        self.lock().accept_actions_state(game_id, &ids)?;
        self.events.publish(EngineEvent::GameChanged { game_id });
        Ok(())
    }

    pub async fn reject_actions(&self, game_id: Uuid, ids: Vec<String>) -> Result<(), EngineError> {
        let mut s = self.lock();
        let _ = s.game(game_id)?;
        if let Some(list) = s.pending_actions.get_mut(&game_id) {
            list.retain(|p| !ids.contains(&p.action_id));
        }
        Ok(())
    }

    pub async fn remotes(&self) -> Result<Vec<RemoteDto>, EngineError> {
        Ok(self.lock().remotes.clone())
    }

    pub async fn add_remote(
        &self,
        extension_id: String,
        config: Value,
        name: Option<String>,
    ) -> Result<RemoteDto, EngineError> {
        let mut s = self.lock();
        let display_name = {
            let ext = s
                .extensions
                .iter()
                .find(|e| e.id == extension_id)
                .ok_or_else(|| engine_error("extension.notFound", "No such extension."))?;
            if ext.kind != ExtensionKind::Remote {
                return Err(engine_error(
                    "extension.notRemote",
                    "That extension is not a remote.",
                ));
            }
            ext.display_name.clone()
        };
        let remote_id = s.next_id("remote");
        let dto = RemoteDto {
            remote_id,
            extension_id,
            name: name.unwrap_or(display_name),
            datasets: Dataset::SELECTABLE.to_vec(),
            encryption: RemoteEncryption::None,
            sync_private_datasets: false,
            config,
            secrets_set: Vec::new(),
            secret_store_available: true,
            status: RemoteStatus {
                state: RemoteState::Ok,
                code: None,
                action: None,
                message: None,
                used_bytes: Some(0),
                quota_bytes: None,
                detail: None,
                encryption: None,
            },
            last_sync_at: None,
        };
        s.remotes.push(dto.clone());
        drop(s);
        self.events.publish(EngineEvent::RemotesChanged);
        Ok(dto)
    }

    fn edit_remote(
        &self,
        remote_id: &str,
        f: impl FnOnce(&mut RemoteDto),
    ) -> Result<RemoteDto, EngineError> {
        let mut s = self.lock();
        let r = s
            .remotes
            .iter_mut()
            .find(|r| r.remote_id == remote_id)
            .ok_or_else(|| engine_error("sync.remoteNotFound", "No such remote."))?;
        f(r);
        let dto = r.clone();
        drop(s);
        self.events.publish(EngineEvent::RemotesChanged);
        Ok(dto)
    }

    pub async fn update_remote(
        &self,
        remote_id: String,
        config: Value,
    ) -> Result<RemoteDto, EngineError> {
        self.edit_remote(&remote_id, |r| r.config = config)
    }
    pub async fn rename_remote(
        &self,
        remote_id: String,
        name: String,
    ) -> Result<RemoteDto, EngineError> {
        self.edit_remote(&remote_id, |r| r.name = name)
    }
    pub async fn set_remote_datasets(
        &self,
        remote_id: String,
        datasets: Vec<Dataset>,
    ) -> Result<RemoteDto, EngineError> {
        self.edit_remote(&remote_id, |r| r.datasets = datasets)
    }

    pub async fn remove_remote(&self, remote_id: String) -> Result<(), EngineError> {
        let mut s = self.lock();
        let pos = s
            .remotes
            .iter()
            .position(|r| r.remote_id == remote_id)
            .ok_or_else(|| engine_error("sync.remoteNotFound", "No such remote."))?;
        s.remotes.remove(pos);
        drop(s);
        self.events.publish(EngineEvent::RemotesChanged);
        Ok(())
    }

    pub async fn extension_processes(&self) -> Result<Vec<ExtensionProcessDto>, EngineError> {
        Ok(self
            .lock()
            .ext_configs
            .values()
            .filter_map(|c| c.process.clone())
            .collect())
    }

    pub async fn remote_call(
        &self,
        extension_id: String,
        remote_id: String,
        method: String,
        params: Value,
    ) -> Result<Value, EngineError> {
        check_remote_method(&method)?;
        let params = with_remote_id(params, &remote_id)?;
        let s = self.lock();
        let pairs = s
            .remotes
            .iter()
            .map(|r| (r.remote_id.as_str(), r.extension_id.as_str()));
        check_remote_owner(pairs, &extension_id, &remote_id)?;
        Ok(json!({ "ok": true, "method": method, "params": params }))
    }

    pub async fn remote_schema(
        &self,
        extension_id: String,
    ) -> Result<RemoteSchemaDto, EngineError> {
        let s = self.lock();
        let ext = s
            .extensions
            .iter()
            .find(|e| e.id == extension_id)
            .ok_or_else(|| {
                engine_error("extension.notFound", "That extension is not installed.")
            })?;
        if ext.kind != ExtensionKind::Remote {
            return Err(engine_error(
                "extension.notRemote",
                "That extension is not a remote.",
            ));
        }
        Ok(s.ext_configs
            .get(&extension_id)
            .and_then(|c| c.remote_schema.clone())
            .unwrap_or(RemoteSchemaDto {
                instance_schema: json!({"type":"object"}),
                datasets: None,
                max_instances: None,
            }))
    }

    pub async fn list_extensions(&self) -> Result<ExtensionsOverview, EngineError> {
        Ok(ExtensionsOverview {
            extensions: self.lock().extensions.clone(),
            errors: Vec::new(),
        })
    }

    pub async fn extension_registry(&self) -> Result<RegistryDto, EngineError> {
        Ok(self.lock().registry())
    }

    pub async fn reload_extensions(&self) -> Result<(), EngineError> {
        self.events.publish(EngineEvent::ExtensionsChanged);
        Ok(())
    }

    pub async fn set_extension_enabled(
        &self,
        id: String,
        enabled: bool,
    ) -> Result<(), EngineError> {
        let mut s = self.lock();
        if enabled {
            let overview = ExtensionsOverview {
                extensions: s.extensions.clone(),
                errors: Vec::new(),
            };
            ensure_enableable(&overview, &id, true)?;
        }
        let ext = s
            .extensions
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(|| engine_error("extension.notFound", "No such extension."))?;
        ext.enabled = enabled;
        drop(s);
        self.events.publish(EngineEvent::ExtensionsChanged);
        Ok(())
    }

    fn add_mock_extension(
        &self,
        id: String,
        source: ExtensionSource,
        source_key: String,
    ) -> InstalledExtension {
        let mut s = self.lock();
        let ext = InstalledExtension {
            id: id.clone(),
            version: "1.0.0".into(),
            kind: ExtensionKind::MetadataProvider,
            display_name: id.clone(),
            enabled: false,
            is_executable: true,
            folder: format!("/mock/extensions/{id}/1.0.0"),
            source_key,
            source,
            installed_at: Utc::now(),
            provides: Vec::new(),
            permissions: vec![Permission::Network],
            problem: None,
        };
        s.extensions.retain(|e| e.id != id);
        s.extensions.push(ext.clone());
        s.ext_configs.entry(id).or_insert_with(MockExtConfig::empty);
        drop(s);
        self.events.publish(EngineEvent::ExtensionsChanged);
        ext
    }

    pub async fn install_extension(
        &self,
        source: InstallSourceDto,
    ) -> Result<InstalledExtension, EngineError> {
        let repo = source.repo();
        let id = repo.rsplit('/').next().unwrap_or("mock-ext").to_owned();
        Ok(self.add_mock_extension(id, ExtensionSource::Github, repo))
    }

    pub async fn install_extension_file(
        &self,
        path: String,
    ) -> Result<InstalledExtension, EngineError> {
        let p = check_zip_path(&path)?;
        let id = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("mock-zip-ext")
            .to_owned();
        Ok(self.add_mock_extension(id, ExtensionSource::File, "file".into()))
    }

    pub async fn install_extension_folder(
        &self,
        path: String,
    ) -> Result<InstalledExtension, EngineError> {
        let p = check_folder_path(&path)?;
        let id = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("mock-folder-ext")
            .to_owned();
        Ok(self.add_mock_extension(id, ExtensionSource::Folder, "folder".into()))
    }

    pub async fn uninstall_extension(&self, id: String) -> Result<(), EngineError> {
        let mut s = self.lock();
        let pos = s
            .extensions
            .iter()
            .position(|e| e.id == id)
            .ok_or_else(|| engine_error("extension.notFound", "No such extension."))?;
        if s.extensions[pos].source == ExtensionSource::Bundled {
            return Err(engine_error(
                "extension.bundled",
                "Bundled extensions cannot be uninstalled.",
            ));
        }
        s.extensions.remove(pos);
        s.ext_configs.remove(&id);
        drop(s);
        self.events.publish(EngineEvent::ExtensionsChanged);
        Ok(())
    }

    pub async fn check_extension_updates(&self) -> Result<Vec<ExtensionUpdate>, EngineError> {
        Ok(self
            .lock()
            .ext_configs
            .values()
            .filter_map(|c| c.update.clone())
            .collect())
    }

    pub async fn update_extension(
        &self,
        id: String,
    ) -> Result<Option<InstalledExtension>, EngineError> {
        if !self.lock().extensions.iter().any(|e| e.id == id) {
            return Err(engine_error("extension.notFound", "No such extension."));
        }
        Ok(None)
    }

    pub async fn extension_config(&self, id: String) -> Result<ExtensionConfigDto, EngineError> {
        let s = self.lock();
        if !s.extensions.iter().any(|e| e.id == id) {
            return Err(engine_error("extension.notFound", "No such extension."));
        }
        Ok(s.ext_configs
            .get(&id)
            .map_or_else(|| MockExtConfig::empty().dto, |c| c.dto.clone()))
    }

    pub async fn set_extension_config(
        &self,
        id: String,
        value: Value,
    ) -> Result<ExtensionConfigDto, EngineError> {
        let dto = {
            let mut s = self.lock();
            if !s.extensions.iter().any(|e| e.id == id) {
                return Err(engine_error("extension.notFound", "No such extension."));
            }
            let entry = s
                .ext_configs
                .entry(id.clone())
                .or_insert_with(MockExtConfig::empty);
            entry.dto.value = value;
            entry.dto.clone()
        };
        self.events
            .publish(EngineEvent::ExtensionConfigChanged { id });
        Ok(dto)
    }
}
