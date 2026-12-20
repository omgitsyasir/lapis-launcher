//! Shared backend types for engine status, feature flags, and live backend configuration.

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use lapis_engine::{EngineError, SecretStore, StartupReport};
use serde::{Deserialize, Serialize};

/// Startup outcome and current connection state of the engine backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub connected: bool,
    pub error: Option<EngineError>,
    pub report: Option<StartupReport>,
    pub notices: Vec<String>,
}

/// Optional engine capabilities exposed to UI frontends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineFeatures {
    pub achievement_sources: bool,
    pub config_paths: bool,
}

impl Default for EngineFeatures {
    fn default() -> Self {
        Self {
            achievement_sources: true,
            config_paths: true,
        }
    }
}

/// Configuration for opening a live [`lapis_engine::LapisEngine`] backend.
#[derive(Clone)]
pub struct LiveBackendOptions {
    pub data_dir_override: Option<PathBuf>,
    pub bundled_extensions_dir: Option<PathBuf>,
    pub launcher_visible: bool,
    pub secret_store: Option<Arc<dyn SecretStore>>,
}

impl Default for LiveBackendOptions {
    fn default() -> Self {
        Self {
            data_dir_override: None,
            bundled_extensions_dir: None,
            launcher_visible: true,
            secret_store: None,
        }
    }
}

impl fmt::Debug for LiveBackendOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LiveBackendOptions")
            .field("data_dir_override", &self.data_dir_override)
            .field("bundled_extensions_dir", &self.bundled_extensions_dir)
            .field("launcher_visible", &self.launcher_visible)
            .field(
                "secret_store",
                &self.secret_store.as_ref().map(|_| "<SecretStore>"),
            )
            .finish()
    }
}
