//! Transfers, saves, Steam emulator bindings, and device/alias helpers for [`MockBackend`].

use std::cmp::Reverse;

use chrono::Utc;
use lapis_domain::{
    CanonicalId, EmulatorSaves, ExtensionKind, GameEntity, OverlayBinding, OverlayRole,
    SaveLineageEntry, SnapshotCategory, TransferJob, TransferState,
};
use lapis_engine::{
    DeviceDto, EmulatorSaveDir, EngineError, EngineEvent, EnqueueResult, LaunchRequestDto,
    RestoreResult, SaveChange, SaveNodeDto, SnapshotResult, TransferRequestDto,
};
use uuid::Uuid;

use super::{MockBackend, state::MockState};
use crate::emulator_binding::{
    EmulatorCandidate, app_id_from_canonical, check_app_id, is_emulator_binding, same, targets_of,
};
use crate::emulator_status::{BindingView, EmulatorStatus};
use crate::error::engine_error;
use crate::play_info::play_info;

fn emu_candidates(s: &MockState) -> Vec<EmulatorCandidate> {
    let reg = s.registry();
    s.extensions
        .iter()
        .filter(|e| {
            e.kind == ExtensionKind::Overlay
                && (reg
                    .overlay
                    .iter()
                    .any(|c| same(&c.extension_id, &e.id) && c.role == Some(OverlayRole::Emulator))
                    || e.id.contains("emu"))
        })
        .map(|e| EmulatorCandidate {
            id: e.id.clone(),
            display_name: e.display_name.clone(),
            version: e.version.clone(),
            enabled: e.enabled,
            problem: e.problem.clone(),
            usable: e.enabled && e.problem.is_none(),
            replaces: vec!["steam_api64.dll".into(), "steam_api.dll".into()],
            adds: Vec::new(),
            rules_readable: true,
            emulates: Some("steam".into()),
            prepare: true,
        })
        .collect()
}

fn build_emu_status(s: &MockState, game_id: Uuid) -> Result<EmulatorStatus, EngineError> {
    let game = s.game(game_id)?;
    let candidates = emu_candidates(s);
    let existing = s.overlays.get(&game_id).map(Vec::as_slice).unwrap_or(&[]);
    let ids: Vec<String> = candidates.iter().map(|c| c.id.clone()).collect();
    let found = existing
        .iter()
        .find(|b| is_emulator_binding(&b.extension_id, &ids));
    let binding = found.map(|b| BindingView {
        extension_id: b.extension_id.clone(),
        app_id: candidates
            .iter()
            .find(|c| same(&c.id, &b.extension_id))
            .and_then(|c| c.emulates.as_deref())
            .and_then(|ns| app_id_from_canonical(&game.canonical_id.to_string(), ns)),
        confirmed: b.confirmed,
        files: Vec::new(),
        notes: vec!["Settings are staged at launch.".into()],
    });
    let pick = candidates.iter().find(|c| c.usable).or(candidates.first());
    let (targets, scan_error) = match &game.install_dir {
        Some(dir) if game.state.has_files() => {
            let _ = targets_of(pick);
            (Some(vec![dir.to_string_lossy().into_owned()]), None)
        }
        _ => (
            None,
            Some(engine_error(
                "emulator.notInstalled",
                "Install the game before binding an emulator.",
            )),
        ),
    };
    let suggested_app_id = pick
        .and_then(|c| c.emulates.as_deref())
        .and_then(|ns| app_id_from_canonical(&game.canonical_id.to_string(), ns));
    Ok(EmulatorStatus {
        binding,
        candidates,
        suggested_app_id,
        info: play_info(game),
        targets,
        scan_error,
        conflicts: Vec::new(),
    })
}

impl MockBackend {
    pub async fn list_transfers(&self, limit: u32) -> Result<Vec<TransferJob>, EngineError> {
        let max = usize::try_from(limit).unwrap_or(usize::MAX);
        Ok(self.lock().transfers.iter().take(max).cloned().collect())
    }

    pub async fn enqueue_transfer(
        &self,
        request: TransferRequestDto,
    ) -> Result<EnqueueResult, EngineError> {
        let mut s = self.lock();
        if let Some(existing) = s
            .transfers
            .iter()
            .find(|j| j.state.is_active() && j.canonical_id.as_ref() == Some(&request.canonical_id))
        {
            return Ok(EnqueueResult {
                job: existing.clone(),
                already_active: true,
            });
        }
        let now = Utc::now();
        let game_id = s
            .games
            .iter()
            .find(|g| g.canonical_id == request.canonical_id)
            .map(|g| g.id);
        let mut job = TransferJob::new(request.kind, request.source.kind, request.title, now);
        job.canonical_id = Some(request.canonical_id);
        job.game_id = game_id;
        job.driver_key = request.driver_key;
        job.destination = Some(request.destination.to_string_lossy().into_owned());
        job.expected_tree_hash = request.expected_tree_hash;
        job.driver_state = request.driver_state;
        s.transfers.insert(0, job.clone());
        drop(s);
        self.events
            .publish(EngineEvent::TransferChanged { job: job.clone() });
        Ok(EnqueueResult {
            job,
            already_active: false,
        })
    }

    fn transition_transfer(&self, id: Uuid, to: TransferState) -> Result<TransferJob, EngineError> {
        let mut s = self.lock();
        let job = s
            .transfers
            .iter_mut()
            .find(|j| j.id == id)
            .ok_or_else(|| engine_error("transfer.notFound", "No such transfer."))?;
        job.transition_to(to, Utc::now())?;
        let updated = job.clone();
        drop(s);
        self.events.publish(EngineEvent::TransferChanged {
            job: updated.clone(),
        });
        Ok(updated)
    }

    pub async fn pause_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError> {
        self.transition_transfer(id, TransferState::Paused)
    }

    pub async fn resume_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError> {
        let next = {
            let s = self.lock();
            let job = s
                .transfers
                .iter()
                .find(|j| j.id == id)
                .ok_or_else(|| engine_error("transfer.notFound", "No such transfer."))?;
            if job.state == TransferState::Paused {
                TransferState::Running
            } else {
                TransferState::Queued
            }
        };
        self.transition_transfer(id, next)
    }

    pub async fn cancel_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError> {
        self.transition_transfer(id, TransferState::Cancelled)
    }

    pub async fn discard_transfer(&self, id: Uuid) -> Result<(), EngineError> {
        let mut s = self.lock();
        let pos = s
            .transfers
            .iter()
            .position(|j| j.id == id)
            .ok_or_else(|| engine_error("transfer.notFound", "No such transfer."))?;
        s.transfers.remove(pos);
        drop(s);
        self.events.publish(EngineEvent::TransferRemoved { id });
        Ok(())
    }

    pub async fn list_saves(
        &self,
        limit_per_game: u32,
    ) -> Result<Vec<SaveLineageEntry>, EngineError> {
        let s = self.lock();
        let max = usize::try_from(limit_per_game).unwrap_or(usize::MAX);
        let mut all: Vec<SaveLineageEntry> = s
            .saves
            .values()
            .flat_map(|v| v.iter().take(max).cloned())
            .collect();
        all.sort_by_key(|e| Reverse(e.recorded_at));
        Ok(all)
    }

    pub async fn save_history(
        &self,
        game_id: Uuid,
        limit: u32,
    ) -> Result<Vec<SaveLineageEntry>, EngineError> {
        let s = self.lock();
        let _ = s.game(game_id)?;
        let max = usize::try_from(limit).unwrap_or(usize::MAX);
        let mut list = s.saves.get(&game_id).cloned().unwrap_or_default();
        list.sort_by_key(|e| Reverse(e.recorded_at));
        list.truncate(max);
        Ok(list)
    }

    pub async fn snapshot_saves(
        &self,
        request: LaunchRequestDto,
    ) -> Result<SnapshotResult, EngineError> {
        let game_id = request.game_id;
        let save_id = {
            let mut s = self.lock();
            let _ = s.game(game_id)?;
            let now = Utc::now();
            let save_id = s.next_id("save");
            let dev = s.device_id.clone();
            let parent = s
                .saves
                .get(&game_id)
                .and_then(|v| v.first())
                .map(|e| e.save_id.clone());
            s.saves.entry(game_id).or_default().insert(
                0,
                SaveLineageEntry {
                    game_id,
                    provider: "local".into(),
                    save_id: save_id.clone(),
                    parent_save_id: parent.clone(),
                    device_id: Some(dev.clone()),
                    saved_at: now,
                    recorded_at: now,
                    note: None,
                    label: None,
                    size_bytes: Some(32_768),
                    conflict: false,
                    reason: None,
                    categories: vec![SnapshotCategory::Save],
                },
            );
            s.save_nodes.entry(game_id).or_default().insert(
                0,
                SaveNodeDto {
                    save_id: save_id.clone(),
                    parents: parent.into_iter().collect(),
                    device_id: dev.clone(),
                    device_name: Some("Mock Device".into()),
                    saved_at: now,
                    label: None,
                    reason: None,
                    size_bytes: 32_768,
                    playtime_seconds: None,
                    conflict: false,
                    is_head: true,
                    head_of: vec![dev],
                    blobs_local: true,
                },
            );
            save_id
        };
        self.events.publish(EngineEvent::GameChanged { game_id });
        Ok(SnapshotResult {
            fingerprint: Some(save_id),
            change: SaveChange::FirstSeen,
            skipped_links: Vec::new(),
            conflict_copy: None,
        })
    }

    pub async fn restore_saves(
        &self,
        request: LaunchRequestDto,
        save_id: String,
    ) -> Result<RestoreResult, EngineError> {
        let s = self.lock();
        let _ = s.game(request.game_id)?;
        let found = s
            .saves
            .get(&request.game_id)
            .is_some_and(|v| v.iter().any(|e| e.save_id == save_id))
            || s.save_nodes
                .get(&request.game_id)
                .is_some_and(|v| v.iter().any(|n| n.save_id == save_id));
        if !found {
            return Err(engine_error(
                "saves.snapshotMissing",
                "No such save snapshot.",
            ));
        }
        Ok(RestoreResult {
            diverged: false,
            preserved: None,
        })
    }

    pub async fn save_nodes(&self, game_id: Uuid) -> Result<Vec<SaveNodeDto>, EngineError> {
        let s = self.lock();
        let _ = s.game(game_id)?;
        Ok(s.save_nodes.get(&game_id).cloned().unwrap_or_default())
    }

    pub async fn fetch_save(&self, game_id: Uuid, save_id: String) -> Result<(), EngineError> {
        let bytes_total = {
            let mut s = self.lock();
            let _ = s.game(game_id)?;
            let node = s
                .save_nodes
                .get_mut(&game_id)
                .and_then(|v| v.iter_mut().find(|n| n.save_id == save_id))
                .ok_or_else(|| engine_error("saves.snapshotMissing", "No such save node."))?;
            node.blobs_local = true;
            node.size_bytes
        };
        self.events.publish(EngineEvent::SaveFetchProgress {
            game_id,
            save_id,
            bytes_done: bytes_total,
            bytes_total,
        });
        Ok(())
    }

    pub async fn emulator_status(&self, game_id: Uuid) -> Result<EmulatorStatus, EngineError> {
        build_emu_status(&self.lock(), game_id)
    }

    pub async fn bind_emulator(
        &self,
        game_id: Uuid,
        extension_id: String,
        app_id: String,
        confirmed: bool,
        relink: Option<bool>,
    ) -> Result<EmulatorStatus, EngineError> {
        if !confirmed {
            return Err(engine_error(
                "emulator.notConfirmed",
                "Confirm what the emulator will change first.",
            ));
        }
        let app_id = app_id.trim();
        check_app_id(app_id)?;
        let status = {
            let mut s = self.lock();
            let candidates = emu_candidates(&s);
            let cand = candidates
                .iter()
                .find(|c| same(&c.id, &extension_id))
                .ok_or_else(|| engine_error("extension.notFound", "No such emulator extension."))?;
            if !cand.usable {
                return Err(engine_error(
                    "extension.notUsable",
                    "Enable this emulator in Extensions first.",
                ));
            }
            let ctx = s.capability_context();
            let game = s.game_mut(game_id)?;
            if relink.unwrap_or(false) {
                game.canonical_id = CanonicalId::parse(&format!("steam:{app_id}"))?;
            }
            game.refresh_capabilities(&ctx);
            let ids: Vec<String> = candidates.iter().map(|c| c.id.clone()).collect();
            let mut next: Vec<OverlayBinding> = s
                .overlays
                .remove(&game_id)
                .unwrap_or_default()
                .into_iter()
                .filter(|b| !ids.iter().any(|id| same(id, &b.extension_id)))
                .collect();
            next.push(OverlayBinding {
                extension_id: cand.id.clone(),
                confirmed: true,
                extra_files: Vec::new(),
            });
            s.overlays.insert(game_id, next);
            build_emu_status(&s, game_id)?
        };
        self.events.publish(EngineEvent::GameChanged { game_id });
        Ok(status)
    }

    pub async fn clear_emulator(&self, game_id: Uuid) -> Result<EmulatorStatus, EngineError> {
        let status = {
            let mut s = self.lock();
            let _ = s.game(game_id)?;
            let ids: Vec<String> = emu_candidates(&s).into_iter().map(|c| c.id).collect();
            if let Some(list) = s.overlays.get_mut(&game_id) {
                list.retain(|b| !is_emulator_binding(&b.extension_id, &ids));
            }
            build_emu_status(&s, game_id)?
        };
        self.events.publish(EngineEvent::GameChanged { game_id });
        Ok(status)
    }

    pub async fn emulator_save_dir(&self, game_id: Uuid) -> Result<EmulatorSaveDir, EngineError> {
        let s = self.lock();
        let _ = s.game(game_id)?;
        Ok(EmulatorSaveDir {
            path: s.data_dir.join("emulator-saves").join(game_id.to_string()),
            exists: true,
            mode: s.emulator_saves_mode,
        })
    }

    pub async fn emulator_saves_mode(&self) -> Result<EmulatorSaves, EngineError> {
        Ok(self.lock().emulator_saves_mode)
    }
    pub async fn set_emulator_saves_mode(&self, mode: EmulatorSaves) -> Result<(), EngineError> {
        self.lock().emulator_saves_mode = mode;
        Ok(())
    }
    pub async fn open_emulator_save_dir(&self, game_id: Uuid) -> Result<(), EngineError> {
        let _ = self.lock().game(game_id)?;
        Ok(())
    }

    pub async fn devices(&self) -> Result<Vec<DeviceDto>, EngineError> {
        Ok(self.lock().devices.clone())
    }

    pub async fn set_device_name(&self, name: String) -> Result<(), EngineError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(engine_error(
                "sync.invalidDeviceName",
                "Device name cannot be empty.",
            ));
        }
        let mut s = self.lock();
        if let Some(d) = s.devices.iter_mut().find(|d| d.is_this_device) {
            d.name = trimmed.to_owned();
        }
        drop(s);
        self.events.publish(EngineEvent::DevicesChanged);
        Ok(())
    }

    pub async fn forget_device(&self, device_id: String) -> Result<(), EngineError> {
        let mut s = self.lock();
        let pos = s
            .devices
            .iter()
            .position(|d| d.device_id == device_id)
            .ok_or_else(|| engine_error("sync.deviceNotFound", "No such device."))?;
        if s.devices[pos].is_this_device {
            return Err(engine_error(
                "sync.thisDevice",
                "Cannot forget this device.",
            ));
        }
        s.devices.remove(pos);
        drop(s);
        self.events.publish(EngineEvent::DevicesChanged);
        Ok(())
    }

    pub async fn split_alias(&self, alias_id: Uuid) -> Result<GameEntity, EngineError> {
        let mut s = self.lock();
        let Some(host) = s.games.iter_mut().find(|g| g.aliases.contains(&alias_id)) else {
            return Err(engine_error(
                "sync.notAnAlias",
                "That id is not a merged alias.",
            ));
        };
        host.aliases.retain(|id| *id != alias_id);
        let mut split = GameEntity::new(
            CanonicalId::parse(&format!("local:split-{alias_id}"))?,
            "Split Game",
        );
        split.id = alias_id;
        s.refresh_game(&mut split);
        s.games.push(split.clone());
        drop(s);
        self.events
            .publish(EngineEvent::GameChanged { game_id: alias_id });
        Ok(split)
    }
}
