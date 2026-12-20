//! Downloads and configures the Steamless CLI (atom0s/Steamless) as an executable processor.
//!
//! The archive is fetched from the GitHub release, extracted under `<data_dir>/tools/steamless`
//! and returned as a ready-to-use [`ProcessorTool`] using Steamless CLI's own output naming:
//! `Steamless.CLI.exe --quiet <input>` writes `<input>.unpacked.exe`.

use std::path::Path;
use std::time::Duration;

use lapis_domain::ProcessorTool;
use serde_json::Value;

use crate::error::engine_error;
use lapis_engine::EngineError;

const LATEST_URL: &str = "https://api.github.com/repos/atom0s/Steamless/releases/latest";
const MAX_JSON_BYTES: u64 = 1024 * 1024;
const MAX_ZIP_BYTES: u64 = 64 * 1024 * 1024;

/// Downloads the latest Steamless release zip, extracts it and configures the CLI tool.
pub async fn download_steamless(data_dir: &Path) -> Result<ProcessorTool, EngineError> {
    let dir = data_dir.to_path_buf();
    tokio::task::spawn_blocking(move || download_blocking(&dir))
        .await
        .map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Download task failed: {err}"),
            )
        })?
}

fn download_blocking(data_dir: &Path) -> Result<ProcessorTool, EngineError> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let ua = format!("lapis-launcher/{}", env!("CARGO_PKG_VERSION"));

    let json_text = agent
        .get(LATEST_URL)
        .header("User-Agent", &ua)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Steamless release lookup failed: {err}"),
            )
        })?
        .into_body()
        .with_config()
        .limit(MAX_JSON_BYTES)
        .read_to_string()
        .map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Steamless release read failed: {err}"),
            )
        })?;
    let release: Value = serde_json::from_str(&json_text).map_err(|err| {
        engine_error(
            "processor.downloadFailed",
            format!("Steamless release JSON failed: {err}"),
        )
    })?;
    let tag = release
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or("latest");
    let zip_url = release
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| {
            assets.iter().find_map(|asset| {
                let name = asset.get("name").and_then(Value::as_str)?;
                name.to_ascii_lowercase()
                    .ends_with(".zip")
                    .then(|| asset.get("browser_download_url").and_then(Value::as_str))
                    .flatten()
            })
        })
        .ok_or_else(|| {
            engine_error(
                "processor.downloadFailed",
                "The Steamless release has no zip asset.",
            )
        })?;

    let bytes = agent
        .get(zip_url)
        .header("User-Agent", &ua)
        .call()
        .map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Steamless download failed: {err}"),
            )
        })?
        .into_body()
        .with_config()
        .limit(MAX_ZIP_BYTES)
        .read_to_vec()
        .map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Steamless zip read failed: {err}"),
            )
        })?;

    let safe_tag: String = tag
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let root = data_dir
        .join("tools")
        .join("steamless")
        .join(if safe_tag.is_empty() {
            "latest".to_owned()
        } else {
            safe_tag
        });
    std::fs::create_dir_all(&root).map_err(|err| {
        engine_error(
            "processor.downloadFailed",
            format!("Could not create the Steamless folder: {err}"),
        )
    })?;

    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes.as_slice())).map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Steamless zip is invalid: {err}"),
            )
        })?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Steamless zip entry failed: {err}"),
            )
        })?;
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let dest = root.join(&rel);
        if entry.is_dir() {
            let _ = std::fs::create_dir_all(&dest);
            continue;
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|err| {
                engine_error(
                    "processor.downloadFailed",
                    format!("Could not create folder: {err}"),
                )
            })?;
        }
        let mut out = std::fs::File::create(&dest).map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Could not write {}: {err}", dest.display()),
            )
        })?;
        std::io::copy(&mut entry, &mut out).map_err(|err| {
            engine_error(
                "processor.downloadFailed",
                format!("Could not extract {}: {err}", dest.display()),
            )
        })?;
    }

    let cli = find_cli(&root).ok_or_else(|| {
        engine_error(
            "processor.downloadFailed",
            "Steamless.CLI.exe was not found in the downloaded archive.",
        )
    })?;
    Ok(ProcessorTool {
        id: "steamless".to_owned(),
        name: "Steamless CLI".to_owned(),
        path: cli.to_string_lossy().into_owned(),
        args: "--quiet {input}".to_owned(),
        output_pattern: "{exeName}.unpacked.exe".to_owned(),
        timeout_sec: 120,
    })
}

fn find_cli(root: &Path) -> Option<std::path::PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("Steamless.CLI.exe"))
        {
            return Some(path);
        }
    }
    None
}
