//! Opening the engine for this app and closing it on exit.

use std::path::{Path, PathBuf};

use lapis_engine::{EngineConfig, EngineError, LapisEngine, StartupReport};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::events::{forward, EVENT_NAME};

/// What the commands work on. A failed open is kept so the window can show it.
pub struct EngineState {
    engine: Result<LapisEngine, EngineError>,
    report: Option<StartupReport>,
    media_dir: Option<PathBuf>,
}

impl EngineState {
    pub fn engine(&self) -> Result<&LapisEngine, EngineError> {
        self.engine.as_ref().map_err(Clone::clone)
    }

    pub fn error(&self) -> Option<EngineError> {
        self.engine.as_ref().err().cloned()
    }

    /// Where sidecars live; `None` if the engine did not open.
    pub fn media_dir(&self) -> Option<PathBuf> {
        self.media_dir.clone()
    }

    pub fn report(&self) -> Option<StartupReport> {
        self.report.clone()
    }
}

fn data_dir<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, EngineError> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("LAPIS_DATA_DIR").filter(|dir| !dir.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    app.path().app_data_dir().map_err(|error| EngineError {
        code: "internal",
        message: format!("no app data folder: {error}"),
        notices: Vec::new(),
    })
}

/// Lets the window load files under `<data_dir>/media`, and nothing else.
fn allow_media<R: Runtime>(app: &AppHandle<R>, data_dir: &Path) -> PathBuf {
    let media = data_dir.join("media");
    if let Err(error) = std::fs::create_dir_all(&media) {
        eprintln!("could not create the media folder: {error}");
    }
    if let Err(error) = app.asset_protocol_scope().allow_directory(&media, true) {
        eprintln!("could not open the media folder to the window: {error}");
    }
    media
}

async fn open<R: Runtime>(app: AppHandle<R>) -> EngineState {
    let mut media_dir = None;
    let opened = match data_dir(&app) {
        Ok(dir) => {
            let opened = LapisEngine::open(EngineConfig::new(dir.clone())).await;
            if opened.is_ok() {
                media_dir = Some(allow_media(&app, &dir));
            }
            opened
        }
        Err(error) => Err(error),
    };
    match opened {
        Ok((engine, report)) => {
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
                media_dir,
            }
        }
        Err(error) => {
            eprintln!("the engine did not open: {error}");
            EngineState {
                engine: Err(error),
                report: None,
                media_dir: None,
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
