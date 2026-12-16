//! What an installed `Remote` extension says about its instances, read from its manifest for
//! the "Add a remote" form. Read-only: the engine checks every config against this schema
//! again when a remote is added or changed.

use std::path::Path;

use lapis_domain::{Dataset, ExtensionKind, ExtensionManifest, InstalledExtension};
use lapis_engine::EngineError;
use lapis_extensions::MANIFEST_NAME;
use serde::Serialize;
use serde_json::Value;

const MAX_BYTES: u64 = 1024 * 1024;

/// The `remote` section of a manifest, as the window needs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSchemaDto {
    /// What one instance is configured with (core's config-schema subset).
    pub instance_schema: Value,
    /// The datasets it can carry; absent for all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datasets: Option<Vec<Dataset>>,
    /// The most instances; absent for no limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_instances: Option<u32>,
}

fn error(code: &'static str, message: &str) -> EngineError {
    EngineError {
        code,
        message: message.to_owned(),
        notices: Vec::new(),
        data: None,
    }
}

/// The schema of a manifest, or why there is none.
pub fn parse(bytes: &[u8]) -> Result<RemoteSchemaDto, EngineError> {
    let manifest = serde_json::from_slice::<ExtensionManifest>(bytes).map_err(|_| {
        error(
            "extension.invalidManifest",
            "The extension's manifest could not be read.",
        )
    })?;
    let remote = manifest
        .remote
        .ok_or_else(|| error("extension.notRemote", "That extension is not a remote."))?;
    Ok(RemoteSchemaDto {
        instance_schema: remote.instance_schema,
        datasets: remote.datasets,
        max_instances: remote.max_instances,
    })
}

/// Reads the manifest in the extension's folder. The folder comes from the engine's own list.
pub fn read(extension: &InstalledExtension) -> Result<RemoteSchemaDto, EngineError> {
    if extension.kind != ExtensionKind::Remote {
        return Err(error(
            "extension.notRemote",
            "That extension is not a remote.",
        ));
    }
    let path = Path::new(&extension.folder).join(MANIFEST_NAME);
    let small = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES);
    if !small {
        return Err(error(
            "extension.invalidManifest",
            "The extension's manifest could not be read.",
        ));
    }
    let bytes = std::fs::read(&path).map_err(|_| {
        error(
            "extension.invalidManifest",
            "The extension's manifest could not be read.",
        )
    })?;
    parse(&bytes)
}

#[cfg(test)]
#[path = "remote_schema_tests.rs"]
mod tests;
