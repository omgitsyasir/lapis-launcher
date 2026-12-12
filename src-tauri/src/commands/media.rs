//! Store data the engine cannot hold yet, read from a per-game sidecar at
//! `<data_dir>/media/<namespace>_<key>/media.json`, assets beside it.
//! The shape mirrors `src/lib/media-types.ts`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use lapis_engine::EngineError;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::engine::EngineState;

/// A sidecar is text about one game; anything larger is not one.
const MAX_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetails {
    canonical_id: String,
    art: Art,
    short_description: Option<String>,
    about: Option<String>,
    developers: Vec<String>,
    publishers: Vec<String>,
    release_date: Option<String>,
    genres: Vec<String>,
    features: Vec<String>,
    controller_support: Option<String>,
    deck: Option<String>,
    build_id: Option<String>,
    review: Option<Review>,
    metacritic: Option<f64>,
    screenshots: Vec<Screenshot>,
    trailers: Vec<Trailer>,
    dlc: Vec<Dlc>,
    achievements: Vec<Achievement>,
    progress: String,
    launch_profiles: Vec<LaunchProfile>,
    save_rules: Vec<SaveRule>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Art {
    cover: Option<String>,
    header: Option<String>,
    hero: Option<String>,
    logo: Option<String>,
    icon: Option<String>,
    logo_position: Option<LogoPosition>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogoPosition {
    pinned: String,
    width_pct: f64,
    height_pct: f64,
}

#[derive(Debug, Serialize, Deserialize)]
struct Review {
    score: f64,
    percent: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Screenshot {
    thumb: String,
    full: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Trailer {
    name: String,
    thumbnail: Option<String>,
    video: Option<String>,
    hls_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Dlc {
    app_id: u64,
    name: String,
    description: Option<String>,
    release_date: Option<String>,
    header: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Achievement {
    id: String,
    name: String,
    description: Option<String>,
    hidden: bool,
    percent: Option<f64>,
    tier: Option<String>,
    icon: Option<String>,
    icon_gray: Option<String>,
    unlocked: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LaunchProfile {
    name: String,
    executable: String,
    arguments: Option<String>,
    requires_dlc: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct SaveRule {
    location: String,
    pattern: String,
    recursive: bool,
    platforms: Option<String>,
    overrides: Vec<SaveOverride>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SaveOverride {
    os: String,
    location: String,
}

/// `<namespace>_<key>`, or `None` if either part could name anything but a folder.
fn folder_name(canonical_id: &str) -> Option<String> {
    let (namespace, key) = canonical_id.split_once(':')?;
    let namespace_ok = !namespace.is_empty()
        && namespace
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let key_ok = !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    (namespace_ok && key_ok).then(|| format!("{namespace}_{key}"))
}

/// The absolute path of a sidecar asset; absolute and climbing paths are dropped.
fn asset(folder: &Path, path: &str) -> Option<String> {
    let mut full = folder.to_path_buf();
    for part in path.split(['/', '\\']) {
        // An empty first part is a leading slash; `:` is a drive or a stream.
        if part.is_empty() || part == "." || part == ".." || part.contains(':') {
            return None;
        }
        full.push(part);
    }
    full.into_os_string().into_string().ok()
}

fn resolve(details: &mut GameDetails, folder: &Path) {
    let fix = |path: &mut Option<String>| {
        *path = path.as_deref().and_then(|path| asset(folder, path));
    };
    let art = &mut details.art;
    for path in [
        &mut art.cover,
        &mut art.header,
        &mut art.hero,
        &mut art.logo,
        &mut art.icon,
    ] {
        fix(path);
    }
    details.screenshots.retain_mut(|shot| {
        match (asset(folder, &shot.thumb), asset(folder, &shot.full)) {
            (Some(thumb), Some(full)) => {
                *shot = Screenshot { thumb, full };
                true
            }
            _ => false,
        }
    });
    for trailer in &mut details.trailers {
        fix(&mut trailer.thumbnail);
        fix(&mut trailer.video);
        trailer.hls_url = trailer
            .hls_url
            .take()
            .filter(|url| url.starts_with("https://"));
    }
    for item in &mut details.dlc {
        fix(&mut item.header);
    }
    for item in &mut details.achievements {
        fix(&mut item.icon);
        fix(&mut item.icon_gray);
    }
}

/// `None` for an id, a file or a shape that is no good: the game just has no extras.
fn read(media_dir: &Path, canonical_id: &str) -> Option<GameDetails> {
    let folder: PathBuf = media_dir.join(folder_name(canonical_id)?);
    let file = folder.join("media.json");
    if std::fs::metadata(&file).ok()?.len() > MAX_BYTES {
        return None;
    }
    let mut details: GameDetails = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    details.canonical_id = canonical_id.to_owned();
    resolve(&mut details, &folder);
    Some(details)
}

fn read_all(media_dir: &Path, canonical_ids: Vec<String>) -> HashMap<String, GameDetails> {
    canonical_ids
        .into_iter()
        .filter_map(|id| read(media_dir, &id).map(|details| (id, details)))
        .collect()
}

#[tauri::command]
pub async fn game_media(
    state: State<'_, EngineState>,
    canonical_ids: Vec<String>,
) -> Result<HashMap<String, GameDetails>, EngineError> {
    let Some(media_dir) = state.media_dir() else {
        return Ok(HashMap::new());
    };
    tauri::async_runtime::spawn_blocking(move || read_all(&media_dir, canonical_ids))
        .await
        .map_err(|error| EngineError {
            code: "internal",
            message: format!("could not read media: {error}"),
            notices: Vec::new(),
        })
}

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
