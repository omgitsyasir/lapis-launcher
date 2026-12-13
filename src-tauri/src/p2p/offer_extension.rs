//! Offering an installed extension: the package is rebuilt from its installed folder, proved
//! with the engine's own archive check, and described by a card.

use std::fs::File;
use std::path::{Path, PathBuf};

use lapis_engine::{ApprovalState, EngineError, InstalledExtension, Os};
use lapis_p2p::share::extension_share;
use serde_json::{json, Value};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::checks::platform;
use super::daemon_file::rfc3339;
use super::offer_game::{finish, OfferFile};
use crate::library_edit::error;

const MANIFEST: &str = "lapis-extension.json";

/// The rebuilt package and what the card says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub zip: PathBuf,
    pub share: String,
    pub size: u64,
    pub blake3: String,
}

fn not_shareable(message: &str) -> EngineError {
    error("p2p.not-shareable", message)
}

/// Only builds that are approved (or carry only data) and have no problem may be passed on.
pub fn check_record(record: &InstalledExtension) -> Result<(), EngineError> {
    let sound = matches!(
        record.approval,
        ApprovalState::Approved | ApprovalState::NotRequired
    );
    if sound && record.problem.is_none() {
        Ok(())
    } else {
        Err(not_shareable(
            "Only an approved, working extension can be sent.",
        ))
    }
}

fn os() -> Os {
    match platform() {
        "windows" => Os::Windows,
        "macos" => Os::Macos,
        _ => Os::Linux,
    }
}

/// The manifest's `files[]` paths, each checked.
fn listed_files(manifest: &Value) -> Result<Vec<String>, EngineError> {
    let files = manifest.get("files").and_then(Value::as_array);
    let mut paths = Vec::new();
    for file in files.map(Vec::as_slice).unwrap_or_default() {
        let path = file.get("path").and_then(Value::as_str).unwrap_or_default();
        let safe = lapis_fs::safe_relative_path(path)
            .map_err(|_| not_shareable("The package lists a path that is not safe."))?;
        paths.push(safe);
    }
    Ok(paths)
}

/// Writes `lapis-extension.json` and the listed files at the root of a zip. The same package
/// always gives the same bytes, so a share can be offered again without changing under a pull.
fn write_zip(folder: &Path, files: &[String], out: &Path) -> Result<(), EngineError> {
    let io =
        |e: &dyn std::fmt::Display| not_shareable(&format!("Could not build the package: {e}"));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    let mut writer = ZipWriter::new(File::create(out).map_err(|e| io(&e))?);
    let names = std::iter::once(MANIFEST.to_owned()).chain(files.iter().cloned());
    for name in names {
        let source = folder.join(&name);
        let meta = std::fs::symlink_metadata(&source).map_err(|e| io(&e))?;
        if !meta.file_type().is_file() {
            return Err(not_shareable(
                "The package has a file that is not a regular file.",
            ));
        }
        writer.start_file(name, options).map_err(|e| io(&e))?;
        let mut input = File::open(&source).map_err(|e| io(&e))?;
        std::io::copy(&mut input, &mut writer).map_err(|e| io(&e))?;
    }
    writer.finish().map_err(|e| io(&e))?;
    Ok(())
}

/// Rebuilds the package under `outbox_ext/<share>/lapis-extension-<platform>.zip` and checks
/// it as an install would. `scratch` is where the check unpacks. Blocking.
pub fn build_package(
    record: &InstalledExtension,
    outbox_ext: &Path,
    scratch: &Path,
) -> Result<Package, EngineError> {
    check_record(record)?;
    let folder = PathBuf::from(&record.folder);
    let bytes = std::fs::read(folder.join(MANIFEST))
        .map_err(|e| not_shareable(&format!("The installed manifest is missing: {e}")))?;
    let manifest: Value = serde_json::from_slice(&bytes)
        .map_err(|e| not_shareable(&format!("The installed manifest is not valid: {e}")))?;
    let files = listed_files(&manifest)?;
    std::fs::create_dir_all(outbox_ext).map_err(|e| not_shareable(&e.to_string()))?;
    let building = outbox_ext.join(format!("building-{}.zip", uuid::Uuid::new_v4()));
    let built = write_zip(&folder, &files, &building).and_then(|()| {
        let (size, blake3) =
            lapis_fs::hash_file(&building).map_err(|e| not_shareable(&e.to_string()))?;
        let archive = File::open(&building).map_err(|e| not_shareable(&e.to_string()))?;
        let checked = lapis_extensions::check_archive(archive, scratch, os())
            .map_err(|e| not_shareable(&format!("The package does not pass its own check: {e}")))?;
        if checked.id != record.id || checked.version != record.version {
            return Err(not_shareable(
                "The rebuilt package is not the installed one.",
            ));
        }
        Ok((size, blake3))
    });
    let (size, blake3) = match built {
        Ok(done) => done,
        Err(e) => {
            let _ = std::fs::remove_file(&building);
            return Err(e);
        }
    };
    let share = extension_share(&record.id, &record.version, &blake3);
    let dir = outbox_ext.join(&share);
    let zip = dir.join(format!("lapis-extension-{}.zip", platform()));
    let placed = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::remove_file(&zip).or(Ok(())))
        .and_then(|()| std::fs::rename(&building, &zip));
    if let Err(e) = placed {
        let _ = std::fs::remove_file(&building);
        return Err(not_shareable(&format!("Could not place the package: {e}")));
    }
    Ok(Package {
        zip,
        share,
        size,
        blake3,
    })
}

/// DESIGN 5(c), extension card.
pub fn extension_card(
    record: &InstalledExtension,
    package: &Package,
    offered_at: u64,
) -> Result<OfferFile, EngineError> {
    let card = json!({
        "lapisOffer": 1, "kind": "extension", "share": package.share, "id": record.id,
        "version": record.version, "displayName": record.display_name, "platform": platform(),
        "publisherKey": record.publisher_key, "sizeBytes": package.size, "blake3": package.blake3,
        "offeredAt": rfc3339(offered_at),
    });
    finish(&package.share, &card)
}
