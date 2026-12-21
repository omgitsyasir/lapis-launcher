//! Phase 11 reliability & power-user state operations (update staging/rollback, local API,
//! storage maintenance, profile import, startup verification, background mode).

use std::time::{Duration, SystemTime};

use gpui::Context;
use lapis_launcher_core::Identity;
use lapis_launcher_core::updates::{self, UpdateInfo};

use crate::maintenance;
use crate::prefs::UiPrefs;
use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};

impl LauncherState {
    /// Update staging folder under the data directory.
    pub fn update_staging_dir(&self) -> Option<std::path::PathBuf> {
        self.backend
            .data_dir()
            .map(|dir| maintenance::updates_dir(&dir))
    }

    /// Loads the persisted last-update record and restores any staged installer reference.
    pub fn refresh_update_record(&mut self) {
        let Some(dir) = self.update_staging_dir() else {
            self.last_update_record = None;
            self.staged_update = None;
            return;
        };
        let record = updates::read_last_update_record(&dir);
        if let Some(rec) = record.as_ref()
            && rec.path.is_file()
        {
            self.staged_update = Some(rec.clone());
        }
        self.last_update_record = record;
    }

    /// True when a retained previous installer exists for rollback.
    pub fn has_rollback_installer(&self) -> bool {
        self.update_staging_dir()
            .is_some_and(|dir| updates::previous_installer(&dir).is_some())
    }

    /// Opens the changelog/update modal for the available update.
    pub fn open_update_modal(&mut self, cx: &mut Context<Self>) {
        if self.available_update.is_some() {
            self.update_modal_open = true;
            self.update_advanced_open = false;
            self.update_install_error = None;
            cx.notify();
        }
    }

    /// Expands or collapses the secondary (advanced) update options.
    pub fn toggle_update_advanced(&mut self, cx: &mut Context<Self>) {
        self.update_advanced_open = !self.update_advanced_open;
        cx.notify();
    }

    /// Closes the update modal.
    pub fn close_update_modal(&mut self, cx: &mut Context<Self>) {
        self.update_modal_open = false;
        cx.notify();
    }

    /// Closes the modal and suppresses auto-opening it again for this version.
    pub fn remind_update_later(&mut self, cx: &mut Context<Self>) {
        if let Some(info) = self.available_update.as_ref() {
            self.snoozed_update_version = Some(info.version.clone());
            self.log_event(format!("Update v{} snoozed until next check", info.version));
        }
        self.persist_prefs();
        self.update_modal_open = false;
        cx.notify();
    }

    /// One-click update: installs an already verified installer for `info`, or downloads,
    /// verifies and immediately launches the installer.
    pub fn update_now(&mut self, info: UpdateInfo, cx: &mut Context<Self>) {
        if self.installing_update {
            return;
        }
        let staged_matches = self
            .staged_update
            .as_ref()
            .is_some_and(|s| s.version == info.version && s.path.is_file());
        if staged_matches {
            self.install_staged_update(cx);
        } else {
            self.stage_update_inner(info, true, cx);
        }
    }

    /// Validates a candidate update, downloads it, verifies its SHA-256, and stages it without
    /// launching the installer.
    pub fn stage_update(&mut self, info: UpdateInfo, cx: &mut Context<Self>) {
        self.stage_update_inner(info, false, cx);
    }

    fn stage_update_inner(&mut self, info: UpdateInfo, auto_install: bool, cx: &mut Context<Self>) {
        if self.installing_update {
            return;
        }
        if let Err(err) = updates::validate_update_candidate(
            env!("CARGO_PKG_VERSION"),
            &info,
            self.update_channel,
        ) {
            self.update_install_error = Some(err.message.clone());
            self.log_event(format!("Update blocked: {}", err.message));
            self.push_toast(
                format!("Update blocked: {}", err.message),
                ToastTone::Warning,
                cx,
            );
            cx.notify();
            return;
        }
        let Some(dir) = self.update_staging_dir() else {
            let msg = "Update failed: the launcher data folder is unavailable.".to_owned();
            self.update_install_error = Some(msg.clone());
            self.push_toast(msg, ToastTone::Error, cx);
            cx.notify();
            return;
        };
        self.installing_update = true;
        self.update_install_error = None;
        self.update_modal_open = true;
        self.push_toast(
            format!("Downloading & verifying v{} installer…", info.version),
            ToastTone::Info,
            cx,
        );
        let version = info.version.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { updates::stage_update_installer(info, dir).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.installing_update = false;
                    match res {
                        Ok(staged) => {
                            this.log_event(format!(
                                "Staged v{} installer · SHA-256 verified {}",
                                staged.version, staged.sha256
                            ));
                            this.last_update_record = Some(staged.clone());
                            this.staged_update = Some(staged);
                            this.update_modal_open = true;
                            this.push_toast(
                                format!("v{version} installer verified and staged"),
                                ToastTone::Success,
                                cx,
                            );
                            if auto_install {
                                this.install_staged_update(cx);
                            }
                        }
                        Err(err) => {
                            this.log_event(format!("Update staging failed: {}", err.message));
                            this.update_install_error = Some(err.message.clone());
                            this.push_toast(
                                format!("Update failed: {}", err.message),
                                ToastTone::Error,
                                cx,
                            );
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    /// After adding a game (or refreshing its metadata), recovers any Steam Auto-Cloud saves
    /// cached locally, snapshots existing local saves, and uploads them via cloud sync when a
    /// snapshot was recorded.
    pub fn import_existing_saves(
        &mut self,
        game_id: uuid::Uuid,
        refresh_meta: bool,
        cx: &mut Context<Self>,
    ) {
        let backend = self.backend.clone();
        let is_mock = backend.is_mock();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move {
                if refresh_meta {
                    let _ = backend.refresh_metadata(game_id, false).await;
                }
                let game = backend.get_game(game_id).await.ok().flatten();
                let installed = game
                    .as_ref()
                    .is_some_and(|g| g.state.has_files() || g.install_dir.is_some());
                if !installed {
                    return Ok(None);
                }
                if !is_mock && let Some(g) = game.as_ref() {
                    let cid = g.canonical_id.to_string();
                    if let Some(app_id) = cid.strip_prefix("steam:").map(str::to_owned) {
                        let data_dir = backend.data_dir();
                        let install_dir = g.install_dir.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            if let Some(snap) = lapis_launcher_core::steam_snapshot::load_or_fetch(
                                data_dir.as_deref(),
                                &app_id,
                                false,
                            ) {
                                let _ = lapis_launcher_core::steam_autocloud::recover_missing_saves(
                                    &app_id,
                                    &snap.save_rules,
                                    install_dir.as_deref(),
                                );
                            }
                        })
                        .await;
                    }
                }
                let req = lapis_engine::LaunchRequestDto {
                    game_id,
                    ..Default::default()
                };
                Ok::<_, lapis_engine::EngineError>(Some(backend.snapshot_saves(req).await?))
            },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.refresh_games(cx);
                    match res {
                        Ok(Some(snap)) => {
                            if snap.fingerprint.is_some() {
                                this.log_event("Existing local saves snapshotted");
                                this.refresh_saves(cx);
                                if !this.remotes.is_empty() {
                                    this.trigger_sync_now(cx);
                                }
                            }
                        }
                        Ok(None) => {}
                        Err(err) => {
                            this.log_event(format!(
                                "Automatic save snapshot skipped: {}",
                                err.message
                            ));
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Launches the verified, staged installer (Windows). On other platforms the file is kept
    /// for manual installation and the user is told where it is.
    pub fn install_staged_update(&mut self, cx: &mut Context<Self>) {
        if self.installing_update {
            return;
        }
        let Some(staged) = self.staged_update.clone() else {
            self.push_toast(
                "No verified installer is staged yet. Download the update first.",
                ToastTone::Warning,
                cx,
            );
            return;
        };
        self.installing_update = true;
        cx.notify();
        let weak = cx.entity().downgrade();
        let install_path = staged.path.clone();
        let version = staged.version.clone();
        let path_label = staged.path.display().to_string();
        spawn_with_result(
            cx,
            async move { updates::launch_staged_installer(install_path).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.installing_update = false;
                    match res {
                        Ok(true) => {
                            this.log_event(format!("Launched installer for v{version}"));
                            this.push_toast(
                                "Installer launched — close Lapis Launcher to finish updating.",
                                ToastTone::Success,
                                cx,
                            );
                        }
                        Ok(false) => {
                            this.push_toast(
                                format!(
                                    "Installer staged at {path_label} — extract and run it manually on this platform."
                                ),
                                ToastTone::Info,
                                cx,
                            );
                        }
                        Err(err) => {
                            this.update_install_error = Some(err.message.clone());
                            this.push_toast(
                                format!("Install failed: {}", err.message),
                                ToastTone::Error,
                                cx,
                            );
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Launches the retained previous installer (rollback after a bad update).
    pub fn rollback_update(&mut self, cx: &mut Context<Self>) {
        if self.installing_update {
            return;
        }
        let Some(dir) = self.update_staging_dir() else {
            self.push_toast(
                "Rollback unavailable: data folder not found.",
                ToastTone::Warning,
                cx,
            );
            return;
        };
        self.installing_update = true;
        cx.notify();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { updates::launch_previous_installer(dir).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.installing_update = false;
                    match res {
                        Ok(true) => {
                            this.log_event(
                                "Launched previous installer (rollback) - closing launcher",
                            );
                            cx.quit();
                        }
                        Ok(false) => {
                            this.push_toast(
                                "Previous installer is staged — run it manually to roll back.",
                                ToastTone::Info,
                                cx,
                            );
                        }
                        Err(err) => {
                            this.update_install_error = Some(err.message.clone());
                            this.push_toast(err.message.clone(), ToastTone::Warning, cx);
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Deletes the staged installer record (keeps the previous installer for rollback).
    pub fn discard_staged_update(&mut self, cx: &mut Context<Self>) {
        if let Some(staged) = self.staged_update.take() {
            let _ = std::fs::remove_file(&staged.path);
            if let Some(dir) = self.update_staging_dir() {
                let _ = std::fs::remove_file(dir.join("last-update.json"));
            }
            self.last_update_record = None;
            self.log_event("Discarded staged update installer");
            cx.notify();
        }
    }

    /// Toggles minimize-to-background on window close.
    pub fn set_close_to_tray(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.close_to_tray = enabled;
        self.persist_prefs();
        cx.notify();
    }

    /// Minimizes the window into the background and flags the state so the close hook keeps
    /// the process alive. (No tray icon is available without unsafe Win32/native deps; the
    /// taskbar button remains the way back.)
    pub fn enter_background(&mut self, cx: &mut Context<Self>) {
        self.backgrounded = true;
        self.log_event("Closed to background — minimized to taskbar (no tray icon)");
        self.set_launcher_visible(false, cx);
        cx.notify();
    }

    /// Marks the window as foreground again after restore.
    pub fn leave_background(&mut self, cx: &mut Context<Self>) {
        if self.backgrounded {
            self.backgrounded = false;
            self.set_launcher_visible(true, cx);
            cx.notify();
        }
    }

    /// Toggles periodic background update checks.
    pub fn set_auto_check_updates(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.auto_check_updates = enabled;
        self.persist_prefs();
        cx.notify();
    }

    /// Sets the image cache cap in MiB (0 = uncapped) and enforces it immediately.
    pub fn set_image_cache_cap_mb(&mut self, cap_mb: u64, cx: &mut Context<Self>) {
        let cap = if cap_mb == 0 {
            0
        } else {
            cap_mb.clamp(16, 8192)
        };
        self.image_cache_cap_mb = cap;
        crate::image_cache::set_image_cache_cap_bytes(cap.saturating_mul(1024 * 1024));
        let data_dir = self.backend.data_dir();
        let freed = crate::image_cache::enforce_image_cache_cap(
            data_dir.as_deref(),
            cap.saturating_mul(1024 * 1024),
        );
        if freed > 0 {
            self.log_event(format!("Evicted {freed} bytes from image cache to fit cap"));
        }
        self.persist_prefs();
        cx.notify();
    }

    /// Sets log retention in days (clamped 1..=365).
    pub fn set_log_retention_days(&mut self, days: u32, cx: &mut Context<Self>) {
        self.log_retention_days = days.clamp(1, 365);
        self.persist_prefs();
        cx.notify();
    }

    /// Toggles kiosk / Steam Deck presentation mode.
    pub fn set_kiosk_mode(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.kiosk_mode = enabled;
        self.persist_prefs();
        cx.notify();
    }

    /// Queries the Windows Run registry key and stores the verified startup state.
    pub fn verify_startup_state(&mut self) {
        if self.backend.is_mock() {
            self.startup_verified = None;
            return;
        }
        let verified = std::env::current_exe()
            .ok()
            .map(|exe| crate::startup::query_registered(&exe));
        self.startup_verified = verified;
    }

    /// Enables/disables the localhost API, generating a token on first enable.
    pub fn set_api_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.api_enabled = enabled;
        if enabled && self.api_token.is_none() {
            self.api_token = Some(crate::api_host::generate_api_token());
        }
        self.persist_prefs();
        self.restart_api_server(cx);
    }

    /// Replaces the API bearer token and restarts the server when enabled.
    pub fn regenerate_api_token(&mut self, cx: &mut Context<Self>) {
        self.api_token = Some(crate::api_host::generate_api_token());
        self.persist_prefs();
        if self.api_enabled {
            self.restart_api_server(cx);
        }
        cx.notify();
    }

    /// Changes the API port (1024..=65535) and restarts the server when enabled.
    pub fn set_api_port(&mut self, port: u16, cx: &mut Context<Self>) {
        if port < 1024 {
            self.log_event("Local API port must be between 1024 and 65535");
            cx.notify();
            return;
        }
        self.api_port = port;
        self.persist_prefs();
        if self.api_enabled {
            self.restart_api_server(cx);
        }
        cx.notify();
    }

    /// Starts the API server if enabled, or stops + resumes it at startup.
    pub fn resume_api_if_enabled(&mut self, cx: &mut Context<Self>) {
        if !self.api_enabled {
            return;
        }
        if self.api_token.as_deref().is_none_or(|t| t.len() < 16) {
            self.api_token = Some(crate::api_host::generate_api_token());
            self.persist_prefs();
        }
        self.restart_api_server(cx);
    }

    /// Stops any running API server and starts a fresh one if `api_enabled` is set.
    pub fn restart_api_server(&mut self, cx: &mut Context<Self>) {
        if let Some(host) = self.api_server.take() {
            host.stop();
        }
        if !self.api_enabled {
            cx.notify();
            return;
        }
        let token = self
            .api_token
            .clone()
            .unwrap_or_else(crate::api_host::generate_api_token);
        let port = self.api_port;
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { crate::api_host::ApiHost::start(backend, port, token).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    match res {
                        Ok(host) => {
                            this.api_port = host.port;
                            this.log_event(format!("Local API listening on {}", host.base_url()));
                            this.api_server = Some(host);
                        }
                        Err(err) => {
                            this.api_enabled = false;
                            this.api_server = None;
                            this.log_event(format!("Local API failed to start: {err}"));
                            this.push_toast(
                                format!("Local API failed: {err}"),
                                ToastTone::Error,
                                cx,
                            );
                        }
                    }
                    this.persist_prefs();
                    cx.notify();
                });
            },
        );
    }

    /// Prunes app-managed log files older than the configured retention window.
    pub fn prune_app_logs(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.backend.data_dir() else {
            self.push_toast(
                "No data folder available for log pruning.",
                ToastTone::Warning,
                cx,
            );
            return;
        };
        let logs = maintenance::logs_dir(&dir);
        let (freed, removed) = maintenance::prune_older_than(
            &logs,
            Duration::from_secs(u64::from(self.log_retention_days) * 86_400),
            SystemTime::now(),
        );
        self.log_event(format!(
            "Pruned {removed} log file(s) older than {} days ({freed} bytes freed)",
            self.log_retention_days
        ));
        self.push_toast(
            format!("Pruned {removed} old log file(s) · freed {} bytes", freed),
            ToastTone::Success,
            cx,
        );
        cx.notify();
    }

    /// Clears the app-managed image cache folder and reports bytes freed.
    pub fn clear_app_image_cache(&mut self, cx: &mut Context<Self>) {
        let data_dir = self.backend.data_dir();
        let freed = crate::image_cache::clear_image_cache(data_dir.as_deref());
        self.log_event(format!("Cleared app image cache · freed {freed} bytes"));
        self.push_toast(
            format!("Image cache cleared · freed {freed} bytes"),
            ToastTone::Success,
            cx,
        );
        cx.notify();
    }

    /// Applies an imported profile/backup bundle and persists it.
    pub fn apply_imported_profile(
        &mut self,
        prefs: &UiPrefs,
        identity: Option<Identity>,
        cx: &mut Context<Self>,
    ) {
        if let Some(host) = self.api_server.take() {
            host.stop();
        }
        self.apply_loaded_prefs(prefs);
        gpui_kit::base::set_reduce_motion_preference(
            if prefs.reduce_motion {
                gpui_kit::base::ReduceMotionPreference::Reduce
            } else {
                gpui_kit::base::ReduceMotionPreference::Allow
            },
            cx,
        );
        self.api_server = None;
        self.reapply_theme(cx);
        self.persist_prefs();
        self.log_event("Imported launcher profile/backup");
        self.push_toast(
            "Profile imported — preferences applied (secrets excluded)",
            ToastTone::Success,
            cx,
        );
        if let Some(id) = identity {
            let backend = self.backend.clone();
            let weak = cx.entity().downgrade();
            spawn_with_result(
                cx,
                async move { backend.set_identity(id).await },
                move |res, cx| {
                    let _ = weak.update(cx, |this, cx| match res {
                        Ok(id) => {
                            this.identity = Some(id);
                            this.log_event("Steam identity restored from profile backup");
                            cx.notify();
                        }
                        Err(err) => {
                            this.push_toast(
                                format!("Identity import failed: {}", err.message),
                                ToastTone::Error,
                                cx,
                            );
                        }
                    });
                },
            );
        }
        cx.notify();
    }

    /// Exports a redacted diagnostics zip and reports where it was written.
    pub fn export_diagnostics(&mut self, cx: &mut Context<Self>) {
        match crate::diagnostics_export::export_bundle(self) {
            Ok(path) => {
                self.log_event(format!("Exported diagnostics bundle: {}", path.display()));
                self.push_toast(
                    format!("Diagnostics bundle saved: {}", path.display()),
                    ToastTone::Success,
                    cx,
                );
            }
            Err(err) => {
                self.push_toast(
                    format!("Diagnostics export failed: {err}"),
                    ToastTone::Error,
                    cx,
                );
            }
        }
        cx.notify();
    }

    /// Formats the last update check timestamp for the About panel.
    pub fn last_update_check_label(&self) -> String {
        self.last_update_check
            .map(|at| at.format("%Y-%m-%d %H:%M UTC").to_string())
            .unwrap_or_else(|| "never".to_owned())
    }
}
