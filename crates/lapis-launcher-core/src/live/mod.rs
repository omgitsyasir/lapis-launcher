//! The live backend: a local [`LapisEngine`] opened for this app, or the reason it did not open.

mod edit;
mod library;
mod saves;
mod sync_ext;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use lapis_domain::{ProcessorSettings, ProcessorTool, ScriptsSettings};
use lapis_engine::{
    EngineConfig, EngineError, EngineEvent, KeyringSecretStore, LapisEngine, SecretStore,
    StartupReport, StorageUsage,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

use crate::artwork_paths::absolutize;
use crate::bundled_dir::default_bundled_dir;
use crate::data_dir::{OVERRIDE_VAR, default_app_data_dir, pick_data_dir};
use crate::discord::{DiscordStatus, detect_local_discord, status_from};
use crate::error::engine_error;
use crate::events::{EventHub, forward};
use crate::host_params::{
    DISCORD_APP_ID_KEY, DISCORD_ID, HOST_ID, OauthProviders, build_discord_with_override,
    build_with_discord_override, env_or_build, extract_discord_override, providers_from,
    resolve_discord_app_id, send, validate_discord_app_id,
};
use crate::identity::{Identity, regenerated, validate};
use crate::identity_store::{load_or_create, save};
use crate::legacy_provider_key::{migrate, read_legacy};
use crate::open_path;
use crate::open_url;
use crate::secret_scope::{ScopedSecretStore, same_folder};
use crate::types::{EngineFeatures, EngineStatus, LiveBackendOptions};
use crate::updates::{AppInfo, UpdateInfo, app_info, check_update};

/// What the operations work on. A failed open is kept so the UI can show it.
pub struct LiveBackend {
    engine: Result<LapisEngine, EngineError>,
    report: Option<StartupReport>,
    media_root: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    notices: Vec<String>,
    events: Arc<EventHub>,
    launcher_visible: Mutex<bool>,
}

/// The data folder whose keychain entries are kept apart: one redirected away from the default.
fn sandbox<'a>(dir: &'a Path, default: Option<&Path>, redirected: bool) -> Option<&'a Path> {
    let own = default.is_some_and(|folder| same_folder(dir, folder));
    (redirected && !own).then_some(dir)
}

/// The engine's config for this app. Secrets go to `keychain`, scoped to `sandbox` if named.
pub(crate) fn engine_config(
    dir: PathBuf,
    bundled: Option<PathBuf>,
    keychain: Arc<dyn SecretStore>,
    sandbox: Option<&Path>,
) -> EngineConfig {
    let mut config = EngineConfig::new(dir);
    config.secret_store = match sandbox {
        Some(folder) => Arc::new(ScopedSecretStore::new(keychain, folder)),
        None => keychain,
    };
    config.bundled_extensions_dir = bundled;
    config.save_manifest.id_namespaces = vec!["steam".into()];
    config
}

fn pick_dir(options: &LiveBackendOptions) -> Result<(PathBuf, bool), EngineError> {
    if let Some(dir) = options.data_dir_override.clone() {
        return Ok((dir, true));
    }
    let requested = std::env::var_os(OVERRIDE_VAR);
    let redirected = requested.as_deref().is_some_and(|v: &OsStr| !v.is_empty());
    let dir = pick_data_dir(requested, cfg!(debug_assertions), default_app_data_dir)?;
    Ok((dir, redirected && cfg!(debug_assertions)))
}

impl LiveBackend {
    /// Opens the engine. A failure is kept as state and reported by [`Self::get_engine_status`].
    pub async fn open(options: LiveBackendOptions) -> Self {
        let events = Arc::new(EventHub::new());
        let visible = options.launcher_visible;
        let failed = |error: EngineError| {
            eprintln!("the engine did not open: {error}");
            Self {
                engine: Err(error),
                report: None,
                media_root: None,
                data_dir: None,
                notices: Vec::new(),
                events: Arc::clone(&events),
                launcher_visible: Mutex::new(visible),
            }
        };
        let (dir, redirected) = match pick_dir(&options) {
            Ok(picked) => picked,
            Err(error) => return failed(error),
        };
        let legacy_key = read_legacy(&dir);
        let default = default_app_data_dir().ok();
        let scoped = sandbox(&dir, default.as_deref(), redirected);
        let keychain = options
            .secret_store
            .clone()
            .unwrap_or_else(|| Arc::new(KeyringSecretStore));
        let bundled = options
            .bundled_extensions_dir
            .clone()
            .or_else(default_bundled_dir);
        let config = engine_config(dir.clone(), bundled, keychain, scoped);
        let (engine, report) = match LapisEngine::open(config).await {
            Ok(opened) => opened,
            Err(error) => return failed(error),
        };
        let media_root = engine.media_root();
        if let Err(error) = std::fs::create_dir_all(&media_root) {
            eprintln!("could not create the media folder: {error}");
        }
        let mut notices = Vec::new();
        if let Some(key) = legacy_key {
            notices.extend(migrate(&engine, &dir, key).await);
        }
        let hub = Arc::clone(&events);
        tokio::spawn(forward(engine.subscribe(), move |event| {
            hub.publish(event.clone())
        }));
        let backend = Self {
            engine: Ok(engine),
            report: Some(report),
            media_root: Some(media_root),
            data_dir: Some(dir),
            notices,
            events,
            launcher_visible: Mutex::new(visible),
        };
        backend.send_all_host_params().await;
        backend
    }

    pub(crate) fn engine(&self) -> Result<&LapisEngine, EngineError> {
        self.engine.as_ref().map_err(Clone::clone)
    }

    fn visible(&self) -> MutexGuard<'_, bool> {
        self.launcher_visible
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// A game with its artwork paths made absolute under the media folder.
    pub(crate) fn shown(&self, mut game: lapis_engine::GameEntity) -> lapis_engine::GameEntity {
        if let Some(root) = &self.media_root {
            absolutize(&mut game, root);
        }
        game
    }

    async fn discord_override(&self) -> Option<String> {
        let settings = self.engine().ok()?.host_settings(HOST_ID).await.ok()?;
        extract_discord_override(&settings)
    }

    /// Sends all extension host params (`lapis-remote-store` OAuth clients + `lapis-discord`).
    async fn send_all_host_params(&self) {
        let Ok(engine) = self.engine() else { return };
        let visible = *self.visible();
        let override_id = self.discord_override().await;
        let all = build_with_discord_override(env_or_build, override_id.as_deref(), visible);
        send(engine, all).await;
    }

    /// Sends the `lapis-discord` host params: override > runtime env > build-time value.
    async fn send_discord_params(&self) {
        let Ok(engine) = self.engine() else { return };
        let visible = *self.visible();
        let override_id = self.discord_override().await;
        let all = build_discord_with_override(env_or_build, override_id.as_deref(), visible);
        send(engine, all).await;
    }

    /// A fresh receiver of throttled engine events.
    pub fn subscribe_events(&self) -> async_channel::Receiver<EngineEvent> {
        self.events.subscribe()
    }

    /// Closes the engine.
    pub async fn shutdown(&self) {
        if let Ok(engine) = &self.engine {
            engine.shutdown().await;
        }
    }

    pub async fn get_engine_status(&self) -> Result<EngineStatus, EngineError> {
        Ok(EngineStatus {
            connected: self.engine.is_ok(),
            error: self.engine.as_ref().err().cloned(),
            report: self.report.clone(),
            notices: self.notices.clone(),
        })
    }

    pub async fn engine_features(&self) -> EngineFeatures {
        EngineFeatures::default()
    }

    pub fn data_dir(&self) -> Option<PathBuf> {
        self.data_dir.clone()
    }

    pub fn media_root(&self) -> Option<PathBuf> {
        self.media_root.clone()
    }

    pub async fn open_media_folder(&self, game_id: uuid::Uuid) -> Result<(), EngineError> {
        self.engine()?;
        let root = self
            .media_root
            .as_ref()
            .ok_or_else(|| engine_error("internal", "The engine's media folder is not known."))?;
        let folder = root.join(game_id.to_string());
        std::fs::create_dir_all(&folder)
            .map_err(|_| engine_error("path.openFailed", "The folder could not be made."))?;
        open_path::open_dir(&folder)
    }

    pub async fn open_dir(&self, path: PathBuf) -> Result<(), EngineError> {
        open_path::open_dir(&path)
    }

    pub async fn oauth_providers(&self) -> OauthProviders {
        providers_from(env_or_build)
    }

    pub async fn open_external_url(&self, url: String) -> Result<(), EngineError> {
        open_url::open_url(&url)
    }

    fn dir(&self) -> Result<&Path, EngineError> {
        self.data_dir
            .as_deref()
            .ok_or_else(|| engine_error("internal", "The engine's data folder is not known."))
    }

    pub async fn get_identity(&self) -> Result<Identity, EngineError> {
        load_or_create(self.engine()?, self.dir()?).await
    }

    pub async fn set_identity(&self, identity: Identity) -> Result<Identity, EngineError> {
        let checked = validate(&identity)?;
        save(self.engine()?, self.dir()?, &checked).await?;
        Ok(checked)
    }

    pub async fn regenerate_steam_id(&self) -> Result<Identity, EngineError> {
        let current = self.get_identity().await?;
        let next = regenerated(&current);
        save(self.engine()?, self.dir()?, &next).await?;
        Ok(next)
    }

    pub async fn discord_status(&self) -> Result<DiscordStatus, EngineError> {
        let engine = self.engine()?;
        let configured =
            resolve_discord_app_id(self.discord_override().await.as_deref(), env_or_build)
                .is_some();
        let answer = engine.extension_call(DISCORD_ID, "status", json!({})).await;
        status_from(answer, detect_local_discord(), configured)
    }

    pub async fn set_launcher_visible(&self, visible: bool) -> Result<(), EngineError> {
        *self.visible() = visible;
        self.send_discord_params().await;
        Ok(())
    }

    pub async fn get_discord_app_id(&self) -> Result<Option<String>, EngineError> {
        let settings = self.engine()?.host_settings(HOST_ID).await?;
        Ok(extract_discord_override(&settings))
    }

    pub async fn set_discord_app_id(
        &self,
        app_id: Option<String>,
    ) -> Result<Option<String>, EngineError> {
        let validated = validate_discord_app_id(app_id.as_deref())?;
        let value = validated.clone().map(Value::String);
        let changes = BTreeMap::from([(DISCORD_APP_ID_KEY.to_owned(), value)]);
        self.engine()?.set_host_settings(HOST_ID, changes).await?;
        self.send_discord_params().await;
        Ok(validated)
    }

    pub async fn host_settings(&self) -> Result<Map<String, Value>, EngineError> {
        self.engine()?.host_settings(HOST_ID).await
    }

    pub async fn set_host_settings(
        &self,
        changes: BTreeMap<String, Option<Value>>,
    ) -> Result<Map<String, Value>, EngineError> {
        let touches_discord = changes.contains_key(DISCORD_APP_ID_KEY);
        let stored = self.engine()?.set_host_settings(HOST_ID, changes).await?;
        if touches_discord {
            self.send_discord_params().await;
        }
        Ok(stored)
    }

    pub async fn storage_usage(&self, refresh: bool) -> Result<StorageUsage, EngineError> {
        self.engine()?.storage_usage(refresh).await
    }

    pub async fn clear_media_cache(&self) -> Result<u64, EngineError> {
        self.engine()?.clear_media_cache().await
    }

    pub async fn prune_snapshots(&self) -> Result<u64, EngineError> {
        self.engine()?.prune_snapshots().await
    }

    pub async fn remove_finished_transfers(&self) -> Result<u32, EngineError> {
        self.engine()?.remove_finished_transfers().await
    }

    pub async fn app_info(&self) -> Result<AppInfo, EngineError> {
        Ok(app_info())
    }

    pub async fn check_update(&self) -> Result<Option<UpdateInfo>, EngineError> {
        check_update().await
    }

    pub async fn scripts_settings(&self) -> Result<ScriptsSettings, EngineError> {
        self.engine()?.scripts_settings().await
    }

    pub async fn set_scripts_settings(&self, settings: ScriptsSettings) -> Result<(), EngineError> {
        self.engine()?.set_scripts_settings(settings).await
    }

    pub async fn processor_settings(&self) -> Result<ProcessorSettings, EngineError> {
        self.engine()?.processor_settings().await
    }

    pub async fn set_processor_settings(
        &self,
        settings: ProcessorSettings,
    ) -> Result<(), EngineError> {
        self.engine()?.set_processor_settings(settings).await
    }

    pub async fn download_steamless_tool(&self) -> Result<ProcessorTool, EngineError> {
        let dir = self
            .data_dir
            .clone()
            .ok_or_else(|| engine_error("internal", "The engine's data folder is not known."))?;
        crate::processor_bootstrap::download_steamless(&dir).await
    }
}
