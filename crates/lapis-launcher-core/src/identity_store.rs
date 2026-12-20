//! Where the fake Steam identity lives. The engine's `StoreIdentity` for `steam` holds the
//! name and SteamID64; the language is the engine's `host.language`, a BCP 47 tag (the window
//! keeps speaking Steam names, see `steam_language`). Nothing else keeps a copy.
//!
//! Two older files are read once more by [`load_or_create`] and then deleted:
//! - `<data>/launcher/identity.json` (before the engine kept the identity): its name and id
//!   move into the engine only when the engine has no `steam` identity (the engine wins), its
//!   language into `host.language` when that is unset. A file that cannot be understood is
//!   renamed to `identity.json.bad` and not read again.
//! - `<data>/launcher/emulator-prefs.json` (`{"language": "french"}`, the language before core
//!   had `host.language`): a known language moves into `host.language` when that is unset.
//!   The file is deleted whatever it held (left alone if it cannot be). Nothing writes it any
//!   more.

use std::path::{Path, PathBuf};

use lapis_engine::{EngineError, LapisEngine};
use serde::Deserialize;

use crate::error::engine_error;
use crate::identity::{
    DEFAULT_LANGUAGE, Identity, fresh, from_store_identity, to_store_identity, validate,
};
use crate::steam_language::{from_bcp47, is_steam_language, to_bcp47};

const PLATFORM: &str = "steam";

#[derive(Debug, Deserialize)]
struct Prefs {
    language: String,
}

fn launcher_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("launcher")
}

fn legacy_file(data_dir: &Path) -> PathBuf {
    launcher_dir(data_dir).join("identity.json")
}

fn prefs_file(data_dir: &Path) -> PathBuf {
    launcher_dir(data_dir).join("emulator-prefs.json")
}

fn io(error_: std::io::Error) -> EngineError {
    engine_error(
        "identity.unreadable",
        format!("The identity files: {error_}"),
    )
}

/// Sets `host.language` from a Steam name, unless the engine already has one.
async fn adopt_language(engine: &LapisEngine, steam: &str) -> Result<(), EngineError> {
    if engine.host_language().await?.is_some() {
        return Ok(());
    }
    match to_bcp47(steam) {
        Some(tag) => engine.set_host_language(tag).await,
        None => Ok(()),
    }
}

/// Moves a pre-engine `identity.json` into the engine, once.
async fn migrate(engine: &LapisEngine, data_dir: &Path) -> Result<(), EngineError> {
    let path = legacy_file(data_dir);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io(e)),
    };
    let valid = serde_json::from_slice::<Identity>(&bytes)
        .ok()
        .and_then(|found| {
            let checked = validate(&found).ok()?;
            Some(Identity {
                generated: found.generated,
                ..checked
            })
        });
    let Some(found) = valid else {
        // Keep what was there for the player, and start over.
        let _ = std::fs::rename(&path, path.with_extension("json.bad"));
        return Ok(());
    };
    if engine.store_identity(PLATFORM).await?.is_none() {
        engine.set_store_identity(to_store_identity(&found)).await?;
    }
    adopt_language(engine, &found.language).await?;
    std::fs::remove_file(&path).map_err(io)
}

/// Moves the old `emulator-prefs.json` language into `host.language`, then deletes the file;
/// a file that cannot be deleted is left alone.
async fn migrate_prefs(engine: &LapisEngine, data_dir: &Path) -> Result<(), EngineError> {
    let path = prefs_file(data_dir);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        // Unreadable (a folder, no access): there is nothing to move; try to clear it anyway.
        Err(_) => Vec::new(),
    };
    let known = serde_json::from_slice::<Prefs>(&bytes)
        .ok()
        .filter(|prefs| is_steam_language(&prefs.language));
    if let Some(prefs) = known {
        adopt_language(engine, &prefs.language).await?;
    }
    // A leftover that cannot be removed (a folder, no access) must not stop the identity.
    let _ = std::fs::remove_file(&path);
    Ok(())
}

/// The engine's language as a Steam name; `english` when unset or not one Steam has.
async fn language(engine: &LapisEngine) -> Result<String, EngineError> {
    let tag = engine.host_language().await?;
    let steam = tag.as_deref().and_then(from_bcp47);
    Ok(steam.unwrap_or(DEFAULT_LANGUAGE).to_owned())
}

/// What the engine keeps, or a default made and stored once, so the id is stable per install.
pub async fn load_or_create(
    engine: &LapisEngine,
    data_dir: &Path,
) -> Result<Identity, EngineError> {
    migrate(engine, data_dir).await?;
    migrate_prefs(engine, data_dir).await?;
    let language = language(engine).await?;
    let stored = engine.store_identity(PLATFORM).await?;
    if let Some(identity) = stored
        .as_ref()
        .and_then(|store| from_store_identity(store, &language))
    {
        return Ok(identity);
    }
    let made = Identity {
        language,
        ..fresh()
    };
    // So `{StoreUserId}` save paths resolve before anyone opens Settings.
    engine.set_store_identity(to_store_identity(&made)).await?;
    Ok(made)
}

/// Stores `identity` only after the engine has accepted it.
/// `_data_dir` stays so callers need not change; nothing is written beside the engine.
pub async fn save(
    engine: &LapisEngine,
    _data_dir: &Path,
    identity: &Identity,
) -> Result<(), EngineError> {
    let tag = to_bcp47(&identity.language)
        .ok_or_else(|| engine_error("identity.invalid", "That language is not one Steam knows."))?;
    engine
        .set_store_identity(to_store_identity(identity))
        .await?;
    engine.set_host_language(tag).await
}

#[cfg(test)]
#[path = "identity_store_tests.rs"]
mod tests;
