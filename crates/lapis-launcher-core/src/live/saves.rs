//! Live saves, transfers, emulator binding and device operations.

use lapis_domain::{EmulatorSaves, SaveLineageEntry};
use lapis_engine::{
    DeviceDto, EmulatorSaveDir, EngineError, EnqueueResult, GameEntity, LaunchRequestDto,
    RestoreResult, SaveNodeDto, SnapshotResult, TransferJob, TransferRequestDto,
};
use uuid::Uuid;

use super::LiveBackend;
use crate::emulator_binding;
use crate::emulator_status::{status, EmulatorStatus};
use crate::error::engine_error;
use crate::open_path;

impl LiveBackend {
    pub async fn list_transfers(&self, limit: u32) -> Result<Vec<TransferJob>, EngineError> {
        self.engine()?.jobs(limit).await
    }

    pub async fn enqueue_transfer(
        &self,
        request: TransferRequestDto,
    ) -> Result<EnqueueResult, EngineError> {
        self.engine()?.enqueue(request).await
    }

    pub async fn pause_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError> {
        self.engine()?.pause(id).await
    }

    pub async fn resume_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError> {
        self.engine()?.resume(id).await
    }

    pub async fn cancel_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError> {
        self.engine()?.cancel(id).await
    }

    pub async fn discard_transfer(&self, id: Uuid) -> Result<(), EngineError> {
        self.engine()?.discard(id).await
    }

    /// The newest entries of every game, most recently recorded first.
    pub async fn list_saves(
        &self,
        limit_per_game: u32,
    ) -> Result<Vec<SaveLineageEntry>, EngineError> {
        let engine = self.engine()?;
        let mut entries = Vec::new();
        for game in engine.games().await? {
            entries.extend(engine.save_history(game.id, limit_per_game).await?);
        }
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.recorded_at));
        Ok(entries)
    }

    pub async fn save_history(
        &self,
        game_id: Uuid,
        limit: u32,
    ) -> Result<Vec<SaveLineageEntry>, EngineError> {
        self.engine()?.save_history(game_id, limit).await
    }

    pub async fn snapshot_saves(
        &self,
        request: LaunchRequestDto,
    ) -> Result<SnapshotResult, EngineError> {
        self.engine()?.snapshot_saves(request).await
    }

    pub async fn restore_saves(
        &self,
        request: LaunchRequestDto,
        save_id: String,
    ) -> Result<RestoreResult, EngineError> {
        self.engine()?.restore_saves(request, &save_id).await
    }

    pub async fn save_nodes(&self, game_id: Uuid) -> Result<Vec<SaveNodeDto>, EngineError> {
        self.engine()?.save_nodes(game_id).await
    }

    pub async fn fetch_save(&self, game_id: Uuid, save_id: String) -> Result<(), EngineError> {
        self.engine()?.fetch_save(game_id, &save_id).await
    }

    pub async fn emulator_status(&self, game_id: Uuid) -> Result<EmulatorStatus, EngineError> {
        status(self.engine()?, game_id).await
    }

    pub async fn bind_emulator(
        &self,
        game_id: Uuid,
        extension_id: String,
        app_id: String,
        confirmed: bool,
        relink: Option<bool>,
    ) -> Result<EmulatorStatus, EngineError> {
        let engine = self.engine()?;
        let relink = relink.unwrap_or(false);
        emulator_binding::bind(engine, game_id, &extension_id, &app_id, confirmed, relink).await?;
        status(engine, game_id).await
    }

    pub async fn clear_emulator(&self, game_id: Uuid) -> Result<EmulatorStatus, EngineError> {
        let engine = self.engine()?;
        emulator_binding::clear(engine, game_id).await?;
        status(engine, game_id).await
    }

    pub async fn emulator_save_dir(&self, game_id: Uuid) -> Result<EmulatorSaveDir, EngineError> {
        self.engine()?.emulator_save_dir(game_id).await
    }

    pub async fn emulator_saves_mode(&self) -> Result<EmulatorSaves, EngineError> {
        self.engine()?.emulator_saves_mode().await
    }

    pub async fn set_emulator_saves_mode(&self, mode: EmulatorSaves) -> Result<(), EngineError> {
        self.engine()?.set_emulator_saves_mode(mode).await
    }

    pub async fn open_emulator_save_dir(&self, game_id: Uuid) -> Result<(), EngineError> {
        let dir = self.engine()?.emulator_save_dir(game_id).await?;
        if !dir.exists {
            return Err(engine_error(
                "path.notFolder",
                "The saves folder is made at the first launch with the emulator.",
            ));
        }
        open_path::open_dir(&dir.path)
    }

    pub async fn devices(&self) -> Result<Vec<DeviceDto>, EngineError> {
        self.engine()?.devices().await
    }

    pub async fn set_device_name(&self, name: String) -> Result<(), EngineError> {
        self.engine()?.set_device_name(&name).await
    }

    pub async fn forget_device(&self, device_id: String) -> Result<(), EngineError> {
        self.engine()?.forget_device(&device_id).await
    }

    pub async fn split_alias(&self, alias_id: Uuid) -> Result<GameEntity, EngineError> {
        let game = self.engine()?.split_alias(alias_id).await?;
        Ok(self.shown(game))
    }
}
