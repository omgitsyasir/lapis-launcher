//! Version info and the manual update check and install. Nothing here runs unless the
//! window calls it: there is no startup or background check.

use lapis_engine::EngineError;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

use crate::library_edit::error;
use crate::update_config::{updater_state, UpdaterState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: String,
    updater_enabled: bool,
    updater_note: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: String,
    current_version: String,
    /// RFC 3339.
    date: Option<String>,
    notes: Option<String>,
}

fn state(app: &AppHandle) -> UpdaterState {
    updater_state(app.config().plugins.0.get("updater"))
}

fn require_enabled(app: &AppHandle) -> Result<(), EngineError> {
    let state = state(app);
    if state.enabled {
        return Ok(());
    }
    Err(error(
        "update.notConfigured",
        state
            .reason
            .unwrap_or("Updates are not set up in this build."),
    ))
}

fn check_failed(cause: impl std::fmt::Display) -> EngineError {
    let text = cause.to_string();
    let lower = text.to_lowercase();
    if lower.contains("404") || lower.contains("not found") {
        return error("update.checkFailed", "No published release was found.");
    }
    error(
        "update.checkFailed",
        &format!("The update check failed: {text}"),
    )
}

async fn find(app: &AppHandle) -> Result<Option<tauri_plugin_updater::Update>, EngineError> {
    let updater = app.updater().map_err(check_failed)?;
    updater.check().await.map_err(check_failed)
}

#[tauri::command]
pub async fn app_info(app: AppHandle) -> Result<AppInfo, EngineError> {
    let state = state(&app);
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        updater_enabled: state.enabled,
        updater_note: state.reason.map(str::to_owned),
    })
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<UpdateInfo>, EngineError> {
    require_enabled(&app)?;
    Ok(find(&app).await?.map(|update| UpdateInfo {
        version: update.version.clone(),
        current_version: update.current_version.clone(),
        date: update.date.map(|date| {
            let offset = date.offset().whole_seconds();
            let (sign, offset) = if offset < 0 {
                ('-', -offset)
            } else {
                ('+', offset)
            };
            format!(
                "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
                date.year(),
                u8::from(date.month()),
                date.day(),
                date.hour(),
                date.minute(),
                date.second(),
                offset / 3600,
                offset % 3600 / 60
            )
        }),
        notes: update.body.clone(),
    }))
}

#[tauri::command]
pub async fn install_update(app: AppHandle, version: String) -> Result<(), EngineError> {
    require_enabled(&app)?;
    let update = match find(&app).await? {
        Some(update) if update.version == version => update,
        _ => {
            return Err(error(
                "update.changed",
                "The available version changed. Check for updates again.",
            ))
        }
    };
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|cause| {
            error(
                "update.installFailed",
                &format!("The update could not be installed: {cause}"),
            )
        })?;
    app.restart()
}
