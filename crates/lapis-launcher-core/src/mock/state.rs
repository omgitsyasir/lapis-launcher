//! In-memory state for [`super::MockBackend`].

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use lapis_domain::{
    Achievement, CapabilityContext, ConnectivityMode, ConnectivityState, Dataset, EmulatorSaves,
    GameEntity, GameSyncKind, InstalledExtension, OverlayBinding, PlayInterval, ProcessorSettings,
    SaveLineageEntry, ScriptsSettings, SnapshotCategory, TransferJob, TransferState,
    assign_action_ids,
};
use lapis_engine::{
    CapabilityDto, DeviceDto, EngineError, ExtensionConfigDto, ExtensionProcessDto,
    ExtensionUpdate, PendingActionDto, RegistryDto, RemoteDto, SaveNodeDto, SearchCandidate,
    StorageUsage, SyncConflictDto, SyncStatusDto, SyncStatusState, TagCatalog,
};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::error::engine_error;
use crate::identity::Identity;
use crate::remote_schema::RemoteSchemaDto;

/// Per-extension schema, config, daemon process, and update info in mock state.
#[derive(Debug, Clone)]
pub struct MockExtConfig {
    pub dto: ExtensionConfigDto,
    pub remote_schema: Option<RemoteSchemaDto>,
    pub process: Option<ExtensionProcessDto>,
    pub update: Option<ExtensionUpdate>,
}

impl MockExtConfig {
    pub fn empty() -> Self {
        Self {
            dto: ExtensionConfigDto {
                schema: None,
                value: json!({}),
                secrets_set: Vec::new(),
                secret_store_available: true,
            },
            remote_schema: None,
            process: None,
            update: None,
        }
    }
}

/// Complete mutable state held by [`super::MockBackend`].
#[derive(Debug, Clone)]
pub struct MockState {
    pub data_dir: PathBuf,
    pub media_root: PathBuf,
    pub device_id: String,
    pub run_id: Uuid,
    pub games: Vec<GameEntity>,
    pub achievements: HashMap<Uuid, Vec<Achievement>>,
    pub transfers: Vec<TransferJob>,
    pub saves: HashMap<Uuid, Vec<SaveLineageEntry>>,
    pub save_nodes: HashMap<Uuid, Vec<SaveNodeDto>>,
    pub conflicts: Vec<SyncConflictDto>,
    pub devices: Vec<DeviceDto>,
    pub remotes: Vec<RemoteDto>,
    pub extensions: Vec<InstalledExtension>,
    pub ext_configs: HashMap<String, MockExtConfig>,
    pub game_ext_settings: HashMap<(Uuid, String), Map<String, Value>>,
    pub overlays: HashMap<Uuid, Vec<OverlayBinding>>,
    pub pending_actions: HashMap<Uuid, Vec<PendingActionDto>>,
    pub run_attributes: HashMap<Uuid, BTreeMap<String, String>>,
    pub active_runs: HashMap<Uuid, (Uuid, DateTime<Utc>)>,
    pub play_intervals: Vec<PlayInterval>,
    pub identity: Identity,
    pub host_settings: Map<String, Value>,
    pub discord_app_id: Option<String>,
    pub launcher_visible: bool,
    pub scripts_settings: ScriptsSettings,
    pub processor_settings: ProcessorSettings,
    pub emulator_saves_mode: EmulatorSaves,
    pub storage_usage: StorageUsage,
    pub last_sync_at: Option<DateTime<Utc>>,
    pub search_catalog: Vec<SearchCandidate>,
    pub tag_catalog: TagCatalog,
    pub tag_members: HashMap<String, Vec<String>>,
    pub next_seq: u64,
}

impl MockState {
    pub fn empty() -> Self {
        let now = Utc::now();
        Self {
            data_dir: PathBuf::from("/mock/lapis-data"),
            media_root: PathBuf::from("/mock/lapis-data/media"),
            device_id: "dev-mock-local".to_owned(),
            run_id: Uuid::new_v4(),
            games: Vec::new(),
            achievements: HashMap::new(),
            transfers: Vec::new(),
            saves: HashMap::new(),
            save_nodes: HashMap::new(),
            conflicts: Vec::new(),
            devices: vec![DeviceDto {
                device_id: "dev-mock-local".to_owned(),
                name: "Mock Device".to_owned(),
                os: current_os_name().to_owned(),
                is_this_device: true,
                last_seen_at: Some(now),
                last_sync_at: None,
                via: Vec::new(),
            }],
            remotes: Vec::new(),
            extensions: Vec::new(),
            ext_configs: HashMap::new(),
            game_ext_settings: HashMap::new(),
            overlays: HashMap::new(),
            pending_actions: HashMap::new(),
            run_attributes: HashMap::new(),
            active_runs: HashMap::new(),
            play_intervals: Vec::new(),
            identity: crate::identity::fresh(),
            host_settings: Map::new(),
            discord_app_id: None,
            launcher_visible: true,
            scripts_settings: ScriptsSettings::default(),
            processor_settings: ProcessorSettings::default(),
            emulator_saves_mode: EmulatorSaves::PerGame,
            storage_usage: StorageUsage {
                measured_at: now,
                categories: Default::default(),
            },
            last_sync_at: None,
            search_catalog: Vec::new(),
            tag_catalog: TagCatalog {
                provider: "lapis-meta-steam".to_owned(),
                groups: Vec::new(),
            },
            tag_members: HashMap::new(),
            next_seq: 1,
        }
    }

    pub fn next_id(&mut self, prefix: &str) -> String {
        let seq = self.next_seq;
        self.next_seq += 1;
        format!("{prefix}-{seq}")
    }

    pub fn capability_context(&self) -> CapabilityContext {
        let sync_remote = !self.remotes.is_empty();
        let server_key = self
            .remotes
            .iter()
            .find(|r| r.extension_id == "lapis-remote-server")
            .map(|r| r.remote_id.clone());
        let server_remote = server_key.is_some();
        let mode = if server_remote {
            ConnectivityMode::ServerConnected
        } else {
            ConnectivityMode::Local
        };
        CapabilityContext {
            connectivity: ConnectivityState {
                mode,
                server_key,
                peer_count: 0,
            },
            sync_remote,
            server_remote,
        }
    }

    pub fn refresh_game(&self, game: &mut GameEntity) {
        game.refresh_capabilities(&self.capability_context());
    }

    pub fn game(&self, id: Uuid) -> Result<&GameEntity, EngineError> {
        self.games
            .iter()
            .find(|g| g.id == id)
            .ok_or_else(|| engine_error("game.notFound", "No such game."))
    }

    pub fn game_mut(&mut self, id: Uuid) -> Result<&mut GameEntity, EngineError> {
        self.games
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| engine_error("game.notFound", "No such game."))
    }

    pub fn registry(&self) -> RegistryDto {
        let mut dto = RegistryDto::default();
        for ext in self
            .extensions
            .iter()
            .filter(|e| e.enabled && e.problem.is_none())
        {
            for key in &ext.provides {
                let is_overlay = key.starts_with("overlay:");
                let is_emu = ext.id.contains("emu");
                let cap = CapabilityDto {
                    extension_id: ext.id.clone(),
                    version: ext.version.clone(),
                    folder: PathBuf::from(&ext.folder),
                    key: key.clone(),
                    permissions: ext.permissions.clone(),
                    entry_points: vec!["main.js".to_owned()],
                    role: is_overlay.then_some(if is_emu {
                        lapis_domain::OverlayRole::Emulator
                    } else {
                        lapis_domain::OverlayRole::Patch
                    }),
                    emulates: (is_overlay && is_emu).then(|| "steam".to_owned()),
                    prepare: is_overlay.then_some(true),
                    prepare_optional: is_overlay.then_some(false),
                };
                if key.starts_with("acquisition:") {
                    dto.acquisition.push(cap);
                } else if is_overlay {
                    dto.overlay.push(cap);
                } else if key.starts_with("metadata:") {
                    dto.metadata.push(cap);
                } else if key.starts_with("companion:") {
                    dto.companion.push(cap);
                } else if key.starts_with("remote:") {
                    dto.remote.push(cap);
                } else if key.starts_with("service:") {
                    dto.service.push(cap);
                }
            }
        }
        dto
    }

    pub fn sync_status(&self) -> SyncStatusDto {
        let initial_pull_done = Dataset::SELECTABLE
            .into_iter()
            .map(|d| (d, !self.remotes.is_empty()))
            .collect();
        SyncStatusDto {
            state: if self.remotes.is_empty() {
                SyncStatusState::Disabled
            } else {
                SyncStatusState::Idle
            },
            device_id: self.device_id.clone(),
            clock: format!("0000019b-0000-{}", self.next_seq),
            pending_ops: u32::from(!self.conflicts.is_empty()),
            last_sync_at: self.last_sync_at,
            conflicts: u32::try_from(self.conflicts.len()).unwrap_or(u32::MAX),
            missing_blobs: u32::try_from(
                self.save_nodes
                    .values()
                    .flatten()
                    .filter(|n| !n.blobs_local)
                    .count(),
            )
            .unwrap_or(u32::MAX),
            initial_pull_done,
            remotes: self.remotes.clone(),
        }
    }

    pub fn remove_finished_transfers(&mut self) -> Vec<Uuid> {
        let mut removed = Vec::new();
        self.transfers.retain(|job| {
            let done = matches!(
                job.state,
                TransferState::Completed | TransferState::Failed | TransferState::Cancelled
            );
            if done {
                removed.push(job.id);
            }
            !done
        });
        removed
    }

    pub fn resolve_conflict_state(
        &mut self,
        conflict_id: &str,
    ) -> Result<(Uuid, String, String), EngineError> {
        let pos = self
            .conflicts
            .iter()
            .position(|c| c.id == conflict_id)
            .ok_or_else(|| engine_error("sync.conflictNotFound", "No such conflict."))?;
        let conflict = self.conflicts.remove(pos);
        let (game_id, save_id, now, dev) = (
            conflict.game_id,
            self.next_id("merge"),
            Utc::now(),
            self.device_id.clone(),
        );
        let parents: Vec<String> = conflict.sides.iter().map(|s| s.save_id.clone()).collect();
        if let Some(nodes) = self.save_nodes.get_mut(&game_id) {
            nodes.iter_mut().for_each(|n| n.conflict = false);
            nodes.insert(
                0,
                SaveNodeDto {
                    save_id: save_id.clone(),
                    parents,
                    device_id: dev.clone(),
                    device_name: Some("Mock Device".into()),
                    saved_at: now,
                    label: Some("Resolved merge".into()),
                    reason: None,
                    size_bytes: 65_536,
                    playtime_seconds: None,
                    conflict: false,
                    is_head: true,
                    head_of: vec![dev.clone()],
                    blobs_local: true,
                },
            );
        }
        self.saves.entry(game_id).or_default().insert(
            0,
            SaveLineageEntry {
                game_id,
                provider: "local".into(),
                save_id: save_id.clone(),
                parent_save_id: None,
                device_id: Some(dev.clone()),
                saved_at: now,
                recorded_at: now,
                note: None,
                label: Some("Resolved merge".into()),
                size_bytes: Some(65_536),
                conflict: false,
                reason: None,
                categories: vec![SnapshotCategory::Save],
            },
        );
        if let Ok(g) = self.game_mut(game_id) {
            g.sync.state = GameSyncKind::Synced;
            g.sync.pending_ops = 0;
        }
        Ok((game_id, save_id, dev))
    }

    pub fn accept_actions_state(
        &mut self,
        game_id: Uuid,
        ids: &[String],
    ) -> Result<(), EngineError> {
        let _ = self.game(game_id)?;
        let mut accepted = Vec::new();
        if let Some(list) = self.pending_actions.get_mut(&game_id) {
            list.retain(|p| {
                if ids.contains(&p.action_id) {
                    accepted.push(p.action.clone());
                    false
                } else {
                    true
                }
            });
        }
        if !accepted.is_empty() {
            let ctx = self.capability_context();
            let g = self.game_mut(game_id)?;
            g.actions.extend(accepted);
            assign_action_ids(&mut g.actions);
            g.refresh_capabilities(&ctx);
        }
        Ok(())
    }
}

fn current_os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}
