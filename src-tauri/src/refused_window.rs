//! The window of a release build that refuses `LAPIS_DATA_DIR`.
//!
//! The window still opens so it can say why, but Tauri creates the WebView2 profile under the
//! app's local data folder for the windows in its config. A refused start takes those windows
//! over and gives them a profile in the temp folder, so nothing appears in the real folders.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use tauri::utils::config::{Config, WindowConfig};
use tauri::{AppHandle, Runtime, WebviewWindowBuilder};

use crate::data_dir::{pick_data_dir, OVERRIDE_VAR};

/// The profile folder's name inside the temp folder.
const PROFILE_DIR: &str = "lapis-launcher-refused";

/// The windows Tauri was told not to create itself; empty on a normal start.
pub struct RefusedWindows {
    windows: Vec<WindowConfig>,
    profile: PathBuf,
}

impl RefusedWindows {
    /// Call before the app is built.
    pub fn take(config: &mut Config) -> Self {
        let requested = std::env::var_os(OVERRIDE_VAR);
        Self::from(
            config,
            requested,
            cfg!(debug_assertions),
            &std::env::temp_dir(),
        )
    }

    fn from(config: &mut Config, requested: Option<OsString>, honour: bool, temp: &Path) -> Self {
        // Refused exactly when the data folder is: the fallback here is never used.
        let refused = pick_data_dir(requested, honour, || Ok(PathBuf::new())).is_err();
        let mut windows = Vec::new();
        if refused {
            for window in config.app.windows.iter_mut().filter(|w| w.create) {
                windows.push(window.clone());
                window.create = false;
            }
        }
        Self {
            windows,
            profile: temp.join(PROFILE_DIR),
        }
    }

    /// Call from Tauri's setup.
    pub fn open<R: Runtime>(&self, app: &AppHandle<R>) -> tauri::Result<()> {
        for window in &self.windows {
            WebviewWindowBuilder::from_config(app, window)?
                .data_directory(self.profile.clone())
                .build()?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "refused_window_tests.rs"]
mod tests;
