//! Where the fake Steam identity lives. The engine's `StoreIdentity` for `steam` holds the
//! name and SteamID64; nothing else keeps a copy. `StoreIdentity` has no language field and
//! free-form settings keys are not allowed, so the language is the launcher's own, in
//! `<data>/launcher/emulator-prefs.json` (`{"language": "english"}`; `english` when the file
//! is missing or says something unknown).
//!
//! Before the engine kept it, the launcher wrote `<data>/launcher/identity.json`. That file
//! is read once more by [`load_or_create`]: its name and id move into the engine only when the
//! engine has no `steam` identity (the engine wins), its language moves into the prefs file
//! (unless one is already there), and it is deleted. A file that cannot be understood is renamed
//! to `identity.json.bad` and not read again.

use std::path::{Path, PathBuf};

use lapis_engine::{EngineError, LapisEngine};
use serde::{Deserialize, Serialize};

use crate::identity::{
    fresh, from_store_identity, to_store_identity, validate, Identity, DEFAULT_LANGUAGE,
    STEAM_LANGUAGES,
};
use crate::library_edit::error;

const PLATFORM: &str = "steam";

#[derive(Debug, Serialize, Deserialize)]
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
    error(
        "identity.unreadable",
        &format!("The identity files: {error_}"),
    )
}

/// The language, `english` when there is no usable prefs file.
fn read_language(data_dir: &Path) -> Option<String> {
    let bytes = std::fs::read(prefs_file(data_dir)).ok()?;
    let prefs: Prefs = serde_json::from_slice(&bytes).ok()?;
    STEAM_LANGUAGES
        .contains(&prefs.language.as_str())
        .then_some(prefs.language)
}

/// Writes through a temp file so a crash never leaves half a file.
fn write_language(data_dir: &Path, language: &str) -> Result<(), EngineError> {
    let path = prefs_file(data_dir);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    let prefs = Prefs {
        language: language.to_owned(),
    };
    let text = serde_json::to_vec_pretty(&prefs)
        .map_err(|e| error("identity.unreadable", &e.to_string()))?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, text).map_err(io)?;
    std::fs::rename(&temp, &path).map_err(io)
}

/// Moves a pre-engine `identity.json` into the engine and the prefs file, once.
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
    if read_language(data_dir).is_none() {
        write_language(data_dir, &found.language)?;
    }
    std::fs::remove_file(&path).map_err(io)
}

/// What the engine keeps, or a default made and stored once, so the id is stable per install.
pub async fn load_or_create(
    engine: &LapisEngine,
    data_dir: &Path,
) -> Result<Identity, EngineError> {
    migrate(engine, data_dir).await?;
    let language = read_language(data_dir).unwrap_or_else(|| DEFAULT_LANGUAGE.to_owned());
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
pub async fn save(
    engine: &LapisEngine,
    data_dir: &Path,
    identity: &Identity,
) -> Result<(), EngineError> {
    engine
        .set_store_identity(to_store_identity(identity))
        .await?;
    write_language(data_dir, &identity.language)
}

#[cfg(test)]
#[path = "identity_store_tests.rs"]
mod tests;
