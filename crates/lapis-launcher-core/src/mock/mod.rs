//! In-memory mock backend implementing the full launcher surface without filesystem or network I/O.

mod edit_ops;
mod fixtures;
mod library_ops;
mod saves_transfers_ops;
mod state;
mod sync_ext_ops;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use chrono::Utc;
use lapis_domain::{
    ProcessorSettings, ProcessorTool, ScriptHook, ScriptsSettings, overlay_settings,
};
use lapis_engine::{
    BundledReport, EngineError, EngineEvent, GameEntity, Hook, LaunchRecovery, ScriptReport,
    StartupReport, StorageUsage, TransferRecovery,
};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::discord::{DiscordProblem, DiscordStatus};
use crate::events::EventHub;
use crate::host_params::{
    DISCORD_APP_ID_KEY, HOST_ID, OauthProviders, build_env, providers_from, validate_discord_app_id,
};
use crate::identity::{Identity, regenerated, validate};
use crate::open_url::check_url;
use crate::types::{EngineFeatures, EngineStatus};
use crate::updates::{AppInfo, UpdateInfo, app_info};
use state::MockState;

/// In-memory stateful mock backend for testing, previews, and headless UI development.
pub struct MockBackend {
    pub(super) state: Mutex<MockState>,
    pub(super) events: EventHub,
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MockBackend {
    /// Creates a mock backend pre-populated with realistic library, sync, and extension fixtures.
    pub fn new() -> Self {
        Self {
            state: Mutex::new(MockState::seeded()),
            events: EventHub::new(),
        }
    }

    /// Creates an empty mock backend with default settings and identity.
    pub fn empty() -> Self {
        Self {
            state: Mutex::new(MockState::empty()),
            events: EventHub::new(),
        }
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, MockState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn mutate_game<F>(&self, game_id: Uuid, f: F) -> Result<GameEntity, EngineError>
    where
        F: FnOnce(&mut GameEntity) -> Result<(), EngineError>,
    {
        let mut s = self.lock();
        let ctx = s.capability_context();
        let game = s.game_mut(game_id)?;
        f(game)?;
        game.refresh_capabilities(&ctx);
        Ok(game.clone())
    }

    // ---- Lifecycle & Events ----

    pub fn subscribe_events(&self) -> async_channel::Receiver<EngineEvent> {
        self.events.subscribe()
    }
    pub async fn shutdown(&self) {
        self.events.publish(EngineEvent::ShutDown);
    }

    pub async fn get_engine_status(&self) -> Result<EngineStatus, EngineError> {
        let s = self.lock();
        Ok(EngineStatus {
            connected: true,
            error: None,
            report: Some(StartupReport {
                device_id: s.device_id.clone(),
                run_id: s.run_id,
                transfers: TransferRecovery::default(),
                launches: LaunchRecovery::default(),
                extension_errors: Vec::new(),
                bundled: BundledReport::default(),
            }),
            notices: Vec::new(),
        })
    }

    pub async fn engine_features(&self) -> EngineFeatures {
        EngineFeatures::default()
    }
    pub fn data_dir(&self) -> Option<PathBuf> {
        Some(self.lock().data_dir.clone())
    }
    pub fn media_root(&self) -> Option<PathBuf> {
        Some(self.lock().media_root.clone())
    }

    // ---- Host Helpers, Identity, Discord, Host Settings, Storage & Updates ----

    pub async fn open_media_folder(&self, game_id: Uuid) -> Result<(), EngineError> {
        let _ = self.lock().game(game_id)?;
        Ok(())
    }

    pub async fn open_dir(&self, _path: PathBuf) -> Result<(), EngineError> {
        Ok(())
    }
    pub async fn oauth_providers(&self) -> OauthProviders {
        providers_from(build_env)
    }
    pub async fn open_external_url(&self, url: String) -> Result<(), EngineError> {
        check_url(&url)
    }

    pub async fn get_identity(&self) -> Result<Identity, EngineError> {
        Ok(self.lock().identity.clone())
    }

    pub async fn set_identity(&self, identity: Identity) -> Result<Identity, EngineError> {
        let checked = validate(&identity)?;
        self.lock().identity = checked.clone();
        Ok(checked)
    }

    pub async fn regenerate_steam_id(&self) -> Result<Identity, EngineError> {
        let mut s = self.lock();
        let next = regenerated(&s.identity);
        s.identity = next.clone();
        Ok(next)
    }

    pub async fn discord_status(&self) -> Result<DiscordStatus, EngineError> {
        let s = self.lock();
        let ext = s.extensions.iter().find(|e| e.id == "lapis-discord");
        let app_ok = s.discord_app_id.is_some();
        let showing = s.games.iter().any(|g| g.state.is_running());
        let (discord, showing, problem, extension) = match ext {
            None => ("disconnected", false, None, "notInstalled"),
            Some(e) if !e.enabled || e.problem.is_some() => {
                ("disconnected", false, None, "notRunning")
            }
            Some(_) => (
                "connected",
                showing,
                (!app_ok).then(|| DiscordProblem {
                    code: "discord.application-id-missing".into(),
                    message: "No Discord application id is set.".into(),
                }),
                "running",
            ),
        };
        Ok(DiscordStatus {
            detected: true,
            discord: discord.into(),
            showing,
            problem,
            extension: extension.into(),
            application_id_configured: app_ok,
        })
    }

    pub async fn set_launcher_visible(&self, visible: bool) -> Result<(), EngineError> {
        self.lock().launcher_visible = visible;
        Ok(())
    }

    pub async fn get_discord_app_id(&self) -> Result<Option<String>, EngineError> {
        Ok(self.lock().discord_app_id.clone())
    }

    pub async fn set_discord_app_id(
        &self,
        app_id: Option<String>,
    ) -> Result<Option<String>, EngineError> {
        let validated = validate_discord_app_id(app_id.as_deref())?;
        let mut s = self.lock();
        s.discord_app_id = validated.clone();
        match &validated {
            Some(id) => {
                s.host_settings
                    .insert(DISCORD_APP_ID_KEY.to_owned(), Value::String(id.clone()));
            }
            None => {
                s.host_settings.remove(DISCORD_APP_ID_KEY);
            }
        }
        drop(s);
        self.events.publish(EngineEvent::HostSettingsChanged {
            host: HOST_ID.to_owned(),
        });
        Ok(validated)
    }

    pub async fn host_settings(&self) -> Result<Map<String, Value>, EngineError> {
        Ok(self.lock().host_settings.clone())
    }

    pub async fn set_host_settings(
        &self,
        changes: BTreeMap<String, Option<Value>>,
    ) -> Result<Map<String, Value>, EngineError> {
        let mut s = self.lock();
        for (key, value) in changes {
            match value {
                Some(v) => {
                    if key == DISCORD_APP_ID_KEY {
                        s.discord_app_id = v.as_str().map(str::to_owned);
                    }
                    s.host_settings.insert(key, v);
                }
                None => {
                    if key == DISCORD_APP_ID_KEY {
                        s.discord_app_id = None;
                    }
                    s.host_settings.remove(&key);
                }
            }
        }
        let result = s.host_settings.clone();
        drop(s);
        self.events.publish(EngineEvent::HostSettingsChanged {
            host: HOST_ID.to_owned(),
        });
        Ok(result)
    }

    pub async fn storage_usage(&self, refresh: bool) -> Result<StorageUsage, EngineError> {
        let mut s = self.lock();
        if refresh {
            s.storage_usage.measured_at = Utc::now();
        }
        Ok(s.storage_usage)
    }

    pub async fn clear_media_cache(&self) -> Result<u64, EngineError> {
        let mut s = self.lock();
        let freed = s.storage_usage.categories.media.bytes;
        s.storage_usage.categories.media.bytes = 0;
        s.storage_usage.categories.media.items = 0;
        let usage = s.storage_usage;
        drop(s);
        self.events
            .publish(EngineEvent::StorageUsageChanged { usage });
        Ok(freed)
    }

    pub async fn prune_snapshots(&self) -> Result<u64, EngineError> {
        let mut s = self.lock();
        let freed = s.storage_usage.categories.snapshots.bytes / 2;
        s.storage_usage.categories.snapshots.bytes -= freed;
        let usage = s.storage_usage;
        drop(s);
        self.events
            .publish(EngineEvent::StorageUsageChanged { usage });
        Ok(freed)
    }

    pub async fn remove_finished_transfers(&self) -> Result<u32, EngineError> {
        let mut s = self.lock();
        let removed = s.remove_finished_transfers();
        let count = u32::try_from(removed.len()).unwrap_or(u32::MAX);
        drop(s);
        for id in removed {
            self.events.publish(EngineEvent::TransferRemoved { id });
        }
        Ok(count)
    }

    pub async fn app_info(&self) -> Result<AppInfo, EngineError> {
        Ok(app_info())
    }
    pub async fn check_update(&self) -> Result<Option<UpdateInfo>, EngineError> {
        Ok(None)
    }

    pub async fn scripts_settings(&self) -> Result<ScriptsSettings, EngineError> {
        Ok(self.lock().scripts_settings.clone())
    }
    pub async fn set_scripts_settings(&self, settings: ScriptsSettings) -> Result<(), EngineError> {
        self.lock().scripts_settings = settings;
        Ok(())
    }
    pub async fn processor_settings(&self) -> Result<ProcessorSettings, EngineError> {
        Ok(self.lock().processor_settings.clone())
    }
    pub async fn set_processor_settings(
        &self,
        settings: ProcessorSettings,
    ) -> Result<(), EngineError> {
        self.lock().processor_settings = settings;
        Ok(())
    }

    pub async fn download_steamless_tool(&self) -> Result<ProcessorTool, EngineError> {
        Ok(ProcessorTool {
            id: "steamless".to_owned(),
            name: "Steamless CLI".to_owned(),
            path: "/mock/tools/steamless/Steamless.CLI.exe".to_owned(),
            args: "--quiet {input}".to_owned(),
            output_pattern: "{exeName}.unpacked.exe".to_owned(),
            timeout_sec: 120,
        })
    }

    pub async fn test_script(
        &self,
        game_id: Option<Uuid>,
        hook: Hook,
        _script: ScriptHook,
    ) -> Result<ScriptReport, EngineError> {
        if let Some(id) = game_id {
            let _ = self.lock().game(id)?;
        }
        Ok(ScriptReport {
            hook,
            exit_code: Some(0),
            timed_out: false,
            duration_ms: 12,
            stdout_tail: "mock script ok\n".into(),
            stderr_tail: String::new(),
        })
    }

    pub async fn recalculate_install_size(&self, game_id: Uuid) -> Result<u64, EngineError> {
        Ok(self.lock().game(game_id)?.install_size_bytes.unwrap_or(0))
    }

    pub async fn cancel_metadata_refresh(&self, game_id: Uuid) -> Result<bool, EngineError> {
        let _ = self.lock().game(game_id)?;
        Ok(false)
    }

    pub async fn game_extension_settings(
        &self,
        game_id: Uuid,
        extension_id: String,
    ) -> Result<Map<String, Value>, EngineError> {
        let s = self.lock();
        let _ = s.game(game_id)?;
        Ok(s.game_ext_settings
            .get(&(game_id, extension_id))
            .cloned()
            .unwrap_or_default())
    }

    pub async fn set_game_extension_settings(
        &self,
        game_id: Uuid,
        extension_id: String,
        values: Map<String, Value>,
    ) -> Result<Map<String, Value>, EngineError> {
        let mut s = self.lock();
        let _ = s.game(game_id)?;
        s.game_ext_settings
            .insert((game_id, extension_id.clone()), values.clone());
        drop(s);
        self.events
            .publish(EngineEvent::GameExtensionSettingsChanged {
                game_id,
                extension_id,
            });
        Ok(values)
    }

    pub async fn effective_game_extension_settings(
        &self,
        game_id: Uuid,
        extension_id: String,
    ) -> Result<Map<String, Value>, EngineError> {
        let s = self.lock();
        let _ = s.game(game_id)?;
        let base = s
            .ext_configs
            .get(&extension_id)
            .and_then(|c| c.dto.value.as_object())
            .cloned()
            .unwrap_or_default();
        let over = s
            .game_ext_settings
            .get(&(game_id, extension_id))
            .cloned()
            .unwrap_or_default();
        Ok(overlay_settings(base, &over))
    }
}
