//! Opening the engine for this app and closing it on exit.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lapis_engine::{
    EngineConfig, EngineError, KeyringSecretStore, LapisEngine, SecretStore, StartupReport,
};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::bundled_dir::pick_bundled_dir;
use crate::data_dir::{pick_data_dir, OVERRIDE_VAR};
use crate::events::{forward, EVENT_NAME};
use crate::legacy_provider_key::{migrate, read_legacy};
use crate::secret_scope::{same_folder, ScopedSecretStore};

/// What the commands work on. A failed open is kept so the window can show it.
pub struct EngineState {
    engine: Result<LapisEngine, EngineError>,
    report: Option<StartupReport>,
    media_root: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    notices: Vec<String>,
}

impl EngineState {
    /// Startup notices for the window's activity list.
    pub fn notices(&self) -> Vec<String> {
        self.notices.clone()
    }

    pub fn engine(&self) -> Result<&LapisEngine, EngineError> {
        self.engine.as_ref().map_err(Clone::clone)
    }

    pub fn error(&self) -> Option<EngineError> {
        self.engine.as_ref().err().cloned()
    }

    /// The engine's artwork folder; `None` if the engine did not open.
    pub fn media_root(&self) -> Option<PathBuf> {
        self.media_root.clone()
    }

    /// The folder the engine opened; `None` if it did not open.
    pub fn data_dir(&self) -> Option<PathBuf> {
        self.data_dir.clone()
    }

    pub fn report(&self) -> Option<StartupReport> {
        self.report.clone()
    }
}

/// A release build refuses a set `LAPIS_DATA_DIR` instead of opening the real data.
fn data_dir<R: Runtime>(
    app: &AppHandle<R>,
    requested: Option<OsString>,
    honour: bool,
) -> Result<PathBuf, EngineError> {
    pick_data_dir(requested, honour, || {
        app.path().app_data_dir().map_err(|error| EngineError {
            code: "internal",
            message: format!("no app data folder: {error}"),
            notices: Vec::new(),
            data: None,
        })
    })
}

/// The data folder whose keychain entries are kept apart (see `secret_scope`): the one a
/// debug build opens because `LAPIS_DATA_DIR` is set. Release builds and the `default` folder,
/// also when the variable names it, use the plain names.
fn sandbox<'a>(
    dir: &'a Path,
    default: Option<&Path>,
    requested: Option<&OsStr>,
    debug: bool,
) -> Option<&'a Path> {
    let redirected = requested.is_some_and(|value| !value.is_empty());
    let own = default.is_some_and(|folder| same_folder(dir, folder));
    (debug && redirected && !own).then_some(dir)
}

/// Lets the window load files under the engine's media folder, and nothing else.
fn allow_media<R: Runtime>(app: &AppHandle<R>, media: &Path) {
    if let Err(error) = std::fs::create_dir_all(media) {
        eprintln!("could not create the media folder: {error}");
    }
    if let Err(error) = app.asset_protocol_scope().allow_directory(media, true) {
        eprintln!("could not open the media folder to the window: {error}");
    }
}

/// The folder of extension zips the installer ships; the source tree's copy in debug builds.
fn bundled_dir<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    let dev_dir = Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/extensions"));
    #[cfg(not(debug_assertions))]
    let dev_dir: Option<PathBuf> = None;
    let resource_dir = app.path().resource_dir().ok();
    pick_bundled_dir(resource_dir.as_deref(), dev_dir.as_deref(), |path| {
        path.is_dir()
    })
}

/// The engine's config for this app. The Ludusavi manifest is matched against canonical
/// `steam:` ids (core never interprets a namespace, the app opts in); only lapis-meta-steam
/// is a bundled metadata provider, so no other namespace is listed. URL and max age stay
/// at the defaults. `keychain` keeps the secrets, scoped to the `sandbox` folder if one is
/// named.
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

async fn open<R: Runtime>(app: AppHandle<R>) -> EngineState {
    let mut media_root = None;
    let mut opened_dir = None;
    let mut legacy_key = None;
    let requested = std::env::var_os(OVERRIDE_VAR);
    let opened = match data_dir(&app, requested, cfg!(debug_assertions)) {
        Ok(dir) => {
            // The key an older launcher left in extension-data/<id>/config.json; moved into
            // the engine's config (or keychain) once it is open.
            legacy_key = read_legacy(&dir);
            let requested = std::env::var_os(OVERRIDE_VAR);
            let default = app.path().app_data_dir().ok();
            let scoped = sandbox(
                &dir,
                default.as_deref(),
                requested.as_deref(),
                cfg!(debug_assertions),
            );
            let config = engine_config(
                dir.clone(),
                bundled_dir(&app),
                Arc::new(KeyringSecretStore),
                scoped,
            );
            let opened = LapisEngine::open(config).await;
            if let Ok((engine, _)) = &opened {
                let root = engine.media_root();
                allow_media(&app, &root);
                media_root = Some(root);
                opened_dir = Some(dir);
            }
            opened
        }
        Err(error) => Err(error),
    };
    match opened {
        Ok((engine, report)) => {
            let mut notices = Vec::new();
            if let (Some(dir), Some(key)) = (opened_dir.as_deref(), legacy_key) {
                notices.extend(migrate(&engine, dir, key).await);
            }
            if let Some(dir) = opened_dir.clone() {
                crate::p2p::start(&app, engine.clone(), dir);
            }
            // Subscribe before anything can happen, then pass events to the window.
            let events = engine.subscribe();
            tauri::async_runtime::spawn(forward(events, move |event| {
                if let Err(error) = app.emit(EVENT_NAME, event) {
                    eprintln!("could not emit an engine event: {error}");
                }
            }));
            EngineState {
                engine: Ok(engine),
                report: Some(report),
                media_root,
                data_dir: opened_dir,
                notices,
            }
        }
        Err(error) => {
            eprintln!("the engine did not open: {error}");
            EngineState {
                engine: Err(error),
                report: None,
                media_root: None,
                data_dir: None,
                notices: Vec::new(),
            }
        }
    }
}

/// Call from Tauri's setup.
pub fn start<R: Runtime>(app: &AppHandle<R>) {
    let state = tauri::async_runtime::block_on(open(app.clone()));
    app.manage(state);
}

/// Call once, before the process exits.
pub fn stop<R: Runtime>(app: &AppHandle<R>) {
    if let Some(state) = app.try_state::<EngineState>() {
        if let Ok(engine) = state.engine() {
            tauri::async_runtime::block_on(engine.shutdown());
        }
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
