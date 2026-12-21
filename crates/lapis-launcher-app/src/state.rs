//! Central reactive GPUI entity backing the Lapis Launcher shell and feature views.

use std::collections::{BTreeMap, HashSet};
use std::time::Duration;

use chrono::{Duration as ChronoDuration, Local, Utc};
use gpui::{App, Context, Entity};
use lapis_domain::{
    GameEntity, GameState, PlaytimeDay, SaveLineageEntry, TransferJob, TransferState,
};
use lapis_engine::{
    EngineEvent, ExtensionsOverview, RemoteDto, SyncConflictDto, SyncStatusDto, SyncStatusState,
};
use lapis_launcher_core::{Backend, DiscordStatus, EngineStatus, Identity, UpdateInfo};
use serde_json::Value;

use crate::i18n::Lang;
pub use crate::routes::{
    DrawerTab, LogEntry, LogFilter, Route, SettingsSection, ToastItem, ToastTone,
};
use crate::runtime::{BackendGlobal, spawn_with_result};
use crate::sidebar::{SidebarEntry, SidebarKey};
use crate::theme::{CornerRadiusPreset, LapisThemePreset, set_theme_full};
use crate::views::library::LibraryViewMode;
use crate::views::library::banner::{BannerArt, BannerConfig, BannerDensity, BannerHover};
use crate::views::library::filter::{LibraryFilter, LibrarySort};
use crate::views::library::query::{LibraryQuery, SavedLibraryFilter};
use crate::views::library::search::SearchScope;
use crate::widgets::SyncBadgeTone;

type TransferOpFuture = std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<TransferJob, lapis_engine::EngineError>> + Send>,
>;
type TransferOpFn = fn(Backend, uuid::Uuid) -> TransferOpFuture;

const MAX_LOGS: usize = 120;
const MAX_TOASTS: usize = 4;

/// Shared launcher state observed by the shell, drawer, palette, and all route views.
pub struct LauncherState {
    pub backend: Backend,
    pub games: Vec<GameEntity>,
    pub transfers: Vec<TransferJob>,
    pub saves: Vec<SaveLineageEntry>,
    pub sync_status: Option<SyncStatusDto>,
    pub remotes: Vec<RemoteDto>,
    pub conflicts: Vec<SyncConflictDto>,
    pub extensions: Option<ExtensionsOverview>,
    pub identity: Option<Identity>,
    pub discord_status: Option<DiscordStatus>,
    pub engine_status: Option<EngineStatus>,
    pub clock_tick: u64,
    pub route: Route,
    history: Vec<Route>,
    history_index: usize,
    pub sidebar_collapsed: bool,
    pub drawer_open: bool,
    /// Temporary Discover preview game (not added to the library) shown on Game Detail.
    pub preview_game: Option<GameEntity>,
    /// Optional detail tab to activate when entering Game Detail (e.g. from Cloud Saves).
    pub pending_detail_tab: Option<(uuid::Uuid, crate::views::detail::DetailTab)>,
    preview_cache_urls: Vec<String>,
    pub drawer_tab: DrawerTab,
    pub command_palette_open: bool,
    pub theme_preset: LapisThemePreset,
    pub accent_hex: Option<u32>,
    #[allow(dead_code)]
    pub adapt_artwork: bool,
    pub reduce_motion: bool,
    pub ui_scale: f32,
    pub poster_scale: f32,
    pub library_view_mode: LibraryViewMode,
    pub discord_browse_rpc: bool,
    pub discord_browsing_defaulted: bool,
    pub start_with_os: bool,
    pub verbose_logs: bool,
    pub update_channel: lapis_launcher_core::updates::UpdateChannel,
    pub ask_launch_games: HashSet<String>,
    pub library_sort: LibrarySort,
    pub library_sort_asc: bool,
    pub library_filter: LibraryFilter,
    pub library_query: LibraryQuery,
    pub library_search_scope: SearchScope,
    pub library_search_recents: Vec<String>,
    pub saved_library_filters: Vec<SavedLibraryFilter>,
    pub pinned_games: HashSet<uuid::Uuid>,
    pub library_selection: HashSet<uuid::Uuid>,
    pub banner_density: BannerDensity,
    pub banner_show_badges: bool,
    pub banner_art: BannerArt,
    pub banner_hover: BannerHover,
    pub playtime_days: Vec<PlaytimeDay>,
    pub add_game_open: bool,
    /// Install/update wizard request currently shown by the shell overlay.
    pub install_wizard: Option<crate::views::install_wizard::InstallWizardRequest>,
    /// Transfer cards whose download details are expanded in the drawer.
    pub transfer_expanded: HashSet<uuid::Uuid>,
    pub transfer_global_speed_limit_kbps: u32,
    pub transfer_speed_limits: BTreeMap<String, u32>,
    pub transfer_priority: Vec<String>,
    pub identity_profiles: Vec<crate::identity_profiles::IdentityProfile>,
    pub active_identity_profile: Option<String>,
    pub processor_presets: Vec<crate::processor_presets::ProcessorPreset>,
    pub discord_history: Vec<crate::discord_diag::DiscordDiagnosticSnapshot>,
    pub discord_checked_at: Option<chrono::DateTime<Utc>>,
    pub discord_status_error: Option<String>,
    pub discord_uploaded_assets: Vec<String>,
    pub discord_external_art: Vec<crate::views::settings::discord_art::ExternalArt>,
    pub discord_presence_profiles: Vec<crate::views::settings::discord_profiles::PresenceProfile>,
    pub active_presence_profile: Option<String>,
    pub sidebar_order: Vec<String>,
    pub sidebar_hidden: Vec<String>,
    pub compact_mode: bool,
    pub corner_radius: CornerRadiusPreset,
    pub ambient_background: bool,
    pub high_contrast: bool,
    pub language: Lang,
    pub onboarding_complete: bool,
    pub onboarding_open: bool,
    pub onboarding_step: usize,
    pub toast_history: Vec<ToastItem>,
    pub toast_center_open: bool,
    pub unread_toasts: usize,
    pub log_filter: LogFilter,
    pub is_syncing: bool,
    pub available_update: Option<UpdateInfo>,
    pub installing_update: bool,
    pub toasts: Vec<ToastItem>,
    pub logs: Vec<LogEntry>,
    next_toast_id: u64,
    // Phase 11 reliability / power-user state.
    pub close_to_tray: bool,
    pub backgrounded: bool,
    pub startup_verified: Option<bool>,
    pub api_enabled: bool,
    pub api_port: u16,
    pub api_token: Option<String>,
    pub api_server: Option<crate::api_host::ApiHost>,
    pub auto_check_updates: bool,
    pub image_cache_cap_mb: u64,
    pub log_retention_days: u32,
    pub kiosk_mode: bool,
    pub theme_profiles: Vec<crate::theme_profile::ThemeProfile>,
    pub active_theme_profile: Option<String>,
    pub custom_background_hex: Option<u32>,
    pub custom_surface_hex: Option<u32>,
    pub custom_foreground_hex: Option<u32>,
    pub snoozed_update_version: Option<String>,
    pub last_update_check: Option<chrono::DateTime<Utc>>,
    pub update_modal_open: bool,
    pub staged_update: Option<lapis_launcher_core::updates::StagedInstaller>,
    pub last_update_record: Option<lapis_launcher_core::updates::StagedInstaller>,
    pub update_install_error: Option<String>,
    pub network_error: Option<String>,
    pub games_loaded: bool,
    pub games_loaded_at: Option<chrono::DateTime<Utc>>,
    /// Monotonic request id so older `list_games` responses cannot overwrite newer ones.
    games_req_seq: u64,
}

impl LauncherState {
    /// Creates a new state entity wired to `backend` and kicks off initial loads + listeners.
    pub fn new(backend: Backend, _cx: &mut Context<Self>) -> Self {
        let initial_route = Route::Home;
        Self {
            backend,
            games: Vec::new(),
            transfers: Vec::new(),
            saves: Vec::new(),
            sync_status: None,
            remotes: Vec::new(),
            conflicts: Vec::new(),
            extensions: None,
            identity: None,
            discord_status: None,
            engine_status: None,
            clock_tick: 0,
            route: initial_route,
            history: vec![initial_route],
            history_index: 0,
            sidebar_collapsed: false,
            drawer_open: false,
            preview_game: None,
            pending_detail_tab: None,
            preview_cache_urls: Vec::new(),
            drawer_tab: DrawerTab::Transfers,
            command_palette_open: false,
            theme_preset: LapisThemePreset::LapisOled,
            accent_hex: None,
            adapt_artwork: true,
            reduce_motion: false,
            ui_scale: crate::prefs::UI_SCALE_DEFAULT,
            poster_scale: crate::prefs::POSTER_SCALE_DEFAULT,
            library_view_mode: LibraryViewMode::Grid,
            discord_browse_rpc: false,
            discord_browsing_defaulted: false,
            start_with_os: false,
            verbose_logs: false,
            update_channel: lapis_launcher_core::updates::UpdateChannel::Beta,
            ask_launch_games: HashSet::new(),
            library_sort: LibrarySort::Title,
            library_sort_asc: true,
            library_filter: LibraryFilter::All,
            library_query: LibraryQuery::default(),
            library_search_scope: SearchScope::All,
            library_search_recents: Vec::new(),
            saved_library_filters: Vec::new(),
            pinned_games: HashSet::new(),
            library_selection: HashSet::new(),
            banner_density: BannerDensity::Normal,
            banner_show_badges: true,
            banner_art: BannerArt::Header,
            banner_hover: BannerHover::Lift,
            playtime_days: Vec::new(),
            add_game_open: false,
            install_wizard: None,
            transfer_expanded: HashSet::new(),
            transfer_global_speed_limit_kbps: 0,
            transfer_speed_limits: BTreeMap::new(),
            transfer_priority: Vec::new(),
            identity_profiles: Vec::new(),
            active_identity_profile: None,
            processor_presets: Vec::new(),
            discord_history: Vec::new(),
            discord_checked_at: None,
            discord_status_error: None,
            discord_uploaded_assets: Vec::new(),
            discord_external_art: Vec::new(),
            discord_presence_profiles: Vec::new(),
            active_presence_profile: None,
            sidebar_order: Vec::new(),
            sidebar_hidden: Vec::new(),
            compact_mode: false,
            corner_radius: CornerRadiusPreset::Default,
            ambient_background: false,
            high_contrast: false,
            language: Lang::English,
            onboarding_complete: false,
            onboarding_open: false,
            onboarding_step: 0,
            toast_history: Vec::new(),
            toast_center_open: false,
            unread_toasts: 0,
            log_filter: LogFilter::All,
            is_syncing: false,
            available_update: None,
            installing_update: false,
            toasts: Vec::new(),
            logs: Vec::new(),
            next_toast_id: 1,
            close_to_tray: false,
            backgrounded: false,
            startup_verified: None,
            api_enabled: false,
            api_port: crate::prefs::DEFAULT_API_PORT,
            api_token: None,
            api_server: None,
            auto_check_updates: true,
            image_cache_cap_mb: 256,
            log_retention_days: 14,
            kiosk_mode: false,
            theme_profiles: Vec::new(),
            active_theme_profile: None,
            custom_background_hex: None,
            custom_surface_hex: None,
            custom_foreground_hex: None,
            snoozed_update_version: None,
            last_update_check: None,
            update_modal_open: false,
            staged_update: None,
            last_update_record: None,
            update_install_error: None,
            network_error: None,
            games_loaded: false,
            games_loaded_at: None,
            games_req_seq: 0,
        }
    }

    /// Starts initial data load, engine event forwarding, and the 30s live-clock ticker.
    pub fn start(&mut self, cx: &mut Context<Self>) {
        let mode_label = if self.backend.is_mock() {
            "Started in mock mode"
        } else {
            "Connected to live engine"
        };
        self.log_event(mode_label);
        self.refresh_all(cx);
        self.ensure_discord_browsing_default(cx);
        self.refresh_update_record();
        self.resume_api_if_enabled(cx);
        self.verify_startup_state();
        if self.auto_check_updates {
            self.check_updates_silently(cx);
        }
        self.start_event_listener(cx);
        self.start_clock_ticker(cx);
    }

    /// First-run migration: when the lapis-discord config has never stored `browsing`,
    /// enable browsing presence once so Discord RPC works immediately after install. Users
    /// who turn it off get a stored `false` and are never overridden again.
    pub fn ensure_discord_browsing_default(&mut self, cx: &mut Context<Self>) {
        if self.backend.is_mock() || self.discord_browsing_defaulted {
            return;
        }
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move {
                let dto = match backend.extension_config("lapis-discord".to_owned()).await {
                    Ok(dto) => dto,
                    Err(_) => return Ok::<bool, lapis_engine::EngineError>(false),
                };
                let mut obj = dto.value.as_object().cloned().unwrap_or_default();
                obj.insert("browsing".to_owned(), Value::Bool(true));
                let saved = backend
                    .set_extension_config("lapis-discord".to_owned(), Value::Object(obj))
                    .await;
                Ok(saved.is_ok())
            },
            move |res, cx| {
                if let Ok(true) = res {
                    let _ = weak.update(cx, |this, cx| {
                        this.discord_browse_rpc = true;
                        this.discord_browsing_defaulted = true;
                        this.persist_prefs();
                        this.refresh_profile_after(Duration::from_secs(2), cx);
                        this.refresh_profile_after(Duration::from_secs(11), cx);
                        cx.notify();
                    });
                }
            },
        );
    }

    /// Convenience accessor for the active backend from globals.
    #[allow(dead_code)]
    pub fn backend_from(cx: &App) -> Option<Backend> {
        cx.try_global::<BackendGlobal>().map(|g| g.0.clone())
    }

    /// Navigates to `next`, truncating any forward history.
    pub fn navigate(&mut self, next: Route, cx: &mut Context<Self>) {
        if self.route == next {
            return;
        }
        self.leave_preview_if_needed(next);
        self.history.truncate(self.history_index + 1);
        self.history.push(next);
        self.history_index = self.history.len().saturating_sub(1);
        self.route = next;
        self.command_palette_open = false;
        cx.notify();
    }

    /// Opens a Discover candidate as a temporary Game Detail page without adding it to the
    /// library. Its remote artwork cache is removed again when the preview closes.
    pub fn open_preview_game(&mut self, game: GameEntity, cx: &mut Context<Self>) {
        let id = game.id;
        // Drop any previous preview (and its disk cache) before installing the new one.
        self.leave_preview_if_needed(Route::GameDetail(id));
        self.preview_game = Some(game);
        self.preview_cache_urls.clear();
        self.navigate(Route::GameDetail(id), cx);
    }

    /// Navigates to a game's Game Detail page opened on a specific tab.
    pub fn open_detail_tab(
        &mut self,
        game_id: uuid::Uuid,
        tab: crate::views::detail::DetailTab,
        cx: &mut Context<Self>,
    ) {
        self.pending_detail_tab = Some((game_id, tab));
        self.navigate(Route::GameDetail(game_id), cx);
        cx.notify();
    }

    /// Remembers a remote image URL downloaded while previewing a non-library game.
    pub fn record_preview_cache_url(&mut self, url: &str) {
        if !self.preview_cache_urls.iter().any(|u| u == url) {
            self.preview_cache_urls.push(url.to_owned());
        }
    }

    fn leave_preview_if_needed(&mut self, next: Route) {
        let Some(preview_id) = self.preview_game.as_ref().map(|g| g.id) else {
            return;
        };
        if matches!(next, Route::GameDetail(id) if id == preview_id) {
            return;
        }
        let urls = std::mem::take(&mut self.preview_cache_urls);
        let data_dir = self.backend.data_dir();
        for url in urls {
            crate::image_cache::remove_cached_image(data_dir.as_deref(), &url);
        }
        self.preview_game = None;
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index + 1 < self.history.len()
    }

    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.can_go_back() {
            let next = self.history[self.history_index - 1];
            self.leave_preview_if_needed(next);
            self.history_index -= 1;
            self.route = next;
            cx.notify();
        }
    }

    pub fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.can_go_forward() {
            let next = self.history[self.history_index + 1];
            self.leave_preview_if_needed(next);
            self.history_index += 1;
            self.route = next;
            cx.notify();
        }
    }

    /// Restores UI preferences from disk on startup.
    pub fn apply_loaded_prefs(&mut self, prefs: &crate::prefs::UiPrefs) {
        self.theme_preset = prefs.preset();
        self.accent_hex = prefs.accent_hex;
        self.adapt_artwork = prefs.adapt_artwork;
        self.reduce_motion = prefs.reduce_motion;
        crate::anim::set_reduce_motion(prefs.reduce_motion);
        self.ui_scale = crate::prefs::clamp_ui_scale(prefs.ui_scale);
        self.poster_scale = crate::prefs::clamp_poster_scale(prefs.poster_scale);
        self.library_view_mode = LibraryViewMode::from_pref(&prefs.library_view_mode);
        self.sidebar_collapsed = prefs.sidebar_collapsed;
        self.discord_browse_rpc = prefs.discord_browse_rpc;
        self.discord_browsing_defaulted = prefs.discord_browsing_defaulted;
        self.start_with_os = prefs.start_with_os;
        self.verbose_logs = prefs.verbose_logs;
        self.update_channel =
            lapis_launcher_core::updates::UpdateChannel::from_pref(&prefs.update_channel);
        self.ask_launch_games = prefs.ask_launch_games.iter().cloned().collect();
        self.library_sort = LibrarySort::from_pref(&prefs.library_sort);
        self.library_sort_asc = prefs.library_sort_asc;
        self.library_filter = LibraryFilter::from_pref(&prefs.library_filter);
        self.library_query = prefs.library_query.clone();
        self.library_search_scope = SearchScope::from_pref(&prefs.library_search_scope);
        self.library_search_recents = prefs.library_search_recents.clone();
        self.saved_library_filters = prefs.library_saved_filters.clone();
        self.pinned_games = prefs
            .pinned_games
            .iter()
            .filter_map(|raw| uuid::Uuid::parse_str(raw).ok())
            .collect();
        self.banner_density = BannerDensity::from_pref(&prefs.library_banner_density);
        self.banner_show_badges = prefs.library_banner_badges;
        self.banner_art = BannerArt::from_pref(&prefs.library_banner_art);
        self.banner_hover = BannerHover::from_pref(&prefs.library_banner_hover);
        self.transfer_global_speed_limit_kbps = prefs.transfer_global_speed_limit_kbps;
        self.transfer_speed_limits = prefs.transfer_speed_limits.clone();
        self.transfer_priority = prefs.transfer_priority.clone();
        self.identity_profiles = prefs.identity_profiles.clone();
        self.active_identity_profile = prefs.active_identity_profile.clone();
        self.processor_presets = prefs.processor_presets.clone();
        self.discord_uploaded_assets = prefs.discord_uploaded_assets.clone();
        self.discord_external_art = prefs.discord_external_art.clone();
        self.discord_presence_profiles = prefs.discord_presence_profiles.clone();
        self.active_presence_profile = prefs.active_presence_profile.clone();
        self.sidebar_order = prefs.sidebar_order.clone();
        self.sidebar_hidden = prefs.sidebar_hidden.clone();
        self.compact_mode = prefs.compact_mode;
        self.corner_radius = prefs.radius_preset();
        self.ambient_background = prefs.ambient_background;
        self.high_contrast = prefs.high_contrast;
        self.language = Lang::from_pref(&prefs.language);
        crate::i18n::set_language(self.language);
        self.onboarding_complete = prefs.onboarding_complete;
        self.close_to_tray = prefs.close_to_tray;
        self.api_enabled = prefs.api_enabled;
        self.api_port = prefs.api_port.clamp(1024, 65535);
        self.api_token = prefs.api_token.clone();
        self.auto_check_updates = prefs.auto_check_updates;
        self.image_cache_cap_mb = prefs.image_cache_cap_mb;
        crate::image_cache::set_image_cache_cap_bytes(
            prefs.image_cache_cap_mb.saturating_mul(1024 * 1024),
        );
        self.log_retention_days = prefs.log_retention_days.clamp(1, 365);
        self.kiosk_mode = prefs.kiosk_mode;
        self.theme_profiles = prefs.theme_profiles.clone();
        self.active_theme_profile = prefs.active_theme_profile.clone();
        self.custom_background_hex = prefs.custom_background_hex;
        self.custom_surface_hex = prefs.custom_surface_hex;
        self.custom_foreground_hex = prefs.custom_foreground_hex;
        self.snoozed_update_version = prefs.snoozed_update_version.clone();
        self.last_update_check = prefs
            .last_update_check
            .as_deref()
            .and_then(|raw| chrono::DateTime::parse_from_rfc3339(raw).ok())
            .map(|dt| dt.with_timezone(&Utc));
    }

    /// Builds the persisted preferences snapshot from current state.
    pub fn current_prefs(&self) -> crate::prefs::UiPrefs {
        let mut pinned: Vec<String> = self.pinned_games.iter().map(|id| id.to_string()).collect();
        pinned.sort();
        let mut prefs = crate::prefs::UiPrefs {
            accent_hex: self.accent_hex,
            adapt_artwork: self.adapt_artwork,
            reduce_motion: self.reduce_motion,
            ui_scale: self.ui_scale,
            ui_scale_defaulted: true,
            poster_scale: self.poster_scale,
            library_view_mode: self.library_view_mode.as_str().to_owned(),
            sidebar_collapsed: self.sidebar_collapsed,
            discord_browse_rpc: self.discord_browse_rpc,
            discord_browsing_defaulted: self.discord_browsing_defaulted,
            close_to_tray: self.close_to_tray,
            start_with_os: self.start_with_os,
            verbose_logs: self.verbose_logs,
            update_channel: self.update_channel.as_str().to_owned(),
            ask_launch_games: self.ask_launch_games.iter().cloned().collect(),
            library_sort: self.library_sort.as_str().to_owned(),
            library_sort_asc: self.library_sort_asc,
            library_filter: self.library_filter.as_str().to_owned(),
            library_query: self.library_query.clone(),
            library_search_scope: self.library_search_scope.as_str().to_owned(),
            library_search_recents: self.library_search_recents.clone(),
            library_saved_filters: self.saved_library_filters.clone(),
            pinned_games: pinned,
            library_banner_density: self.banner_density.as_str().to_owned(),
            library_banner_badges: self.banner_show_badges,
            library_banner_art: self.banner_art.as_str().to_owned(),
            library_banner_hover: self.banner_hover.as_str().to_owned(),
            transfer_global_speed_limit_kbps: self.transfer_global_speed_limit_kbps,
            transfer_speed_limits: self.transfer_speed_limits.clone(),
            transfer_priority: self.transfer_priority.clone(),
            identity_profiles: self.identity_profiles.clone(),
            active_identity_profile: self.active_identity_profile.clone(),
            processor_presets: self.processor_presets.clone(),
            discord_uploaded_assets: self.discord_uploaded_assets.clone(),
            discord_external_art: self.discord_external_art.clone(),
            discord_presence_profiles: self.discord_presence_profiles.clone(),
            active_presence_profile: self.active_presence_profile.clone(),
            sidebar_order: self.sidebar_order.clone(),
            sidebar_hidden: self.sidebar_hidden.clone(),
            compact_mode: self.compact_mode,
            corner_radius: self.corner_radius.as_str().to_owned(),
            ambient_background: self.ambient_background,
            high_contrast: self.high_contrast,
            language: self.language.as_str().to_owned(),
            onboarding_complete: self.onboarding_complete,
            api_enabled: self.api_enabled,
            api_port: self.api_port,
            api_token: self.api_token.clone(),
            auto_check_updates: self.auto_check_updates,
            image_cache_cap_mb: self.image_cache_cap_mb,
            log_retention_days: self.log_retention_days,
            kiosk_mode: self.kiosk_mode,
            theme_profiles: self.theme_profiles.clone(),
            active_theme_profile: self.active_theme_profile.clone(),
            custom_background_hex: self.custom_background_hex,
            custom_surface_hex: self.custom_surface_hex,
            custom_foreground_hex: self.custom_foreground_hex,
            snoozed_update_version: self.snoozed_update_version.clone(),
            last_update_check: self.last_update_check.map(|dt| dt.to_rfc3339()),
            ..Default::default()
        };
        prefs.set_preset(self.theme_preset);
        prefs
    }

    /// Snapshot of the Steam banner customization preferences.
    pub fn banner_config(&self) -> BannerConfig {
        BannerConfig {
            density: self.banner_density,
            show_badges: self.banner_show_badges,
            art: self.banner_art,
            hover: self.banner_hover,
        }
    }

    /// Saves current UI preferences to disk (no-op in mock mode). Write failures are recorded
    /// in the in-app event log instead of being dropped silently.
    pub fn persist_prefs(&mut self) {
        if self.backend.is_mock() {
            return;
        }
        let Some(path) = crate::prefs::prefs_path() else {
            return;
        };
        let prefs = self.current_prefs();
        if let Err(err) = crate::prefs::save_prefs(&path, &prefs) {
            self.log_event(format!("Could not save preferences: {err}"));
        }
    }

    /// Mirrors the lapis-discord `browsing` option into the local preferences.
    pub fn set_discord_browse_rpc(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.discord_browse_rpc = enabled;
        self.persist_prefs();
        cx.notify();
    }

    /// Stores a fresh `DiscordStatus` and records it in the diagnostics history.
    pub fn apply_discord_status(&mut self, status: DiscordStatus) {
        let now = Utc::now();
        self.discord_checked_at = Some(now);
        self.discord_status_error = None;
        crate::discord_diag::record_snapshot(
            &mut self.discord_history,
            crate::discord_diag::DiscordDiagnosticSnapshot::from_status(&status, now),
        );
        self.discord_status = Some(status);
    }

    /// Records why the launcher could not read the Discord status.
    pub fn record_discord_error(&mut self, message: String) {
        self.discord_checked_at = Some(Utc::now());
        self.discord_status_error = Some(message);
    }

    /// Saves or replaces a named Discord presence profile and marks it active.
    pub fn save_presence_profile(
        &mut self,
        profile: crate::views::settings::discord_profiles::PresenceProfile,
        cx: &mut Context<Self>,
    ) -> bool {
        let name = profile.name.clone();
        let ok = crate::views::settings::discord_profiles::upsert_profile(
            &mut self.discord_presence_profiles,
            profile,
        );
        if ok {
            self.active_presence_profile = Some(name);
            self.persist_prefs();
            cx.notify();
        }
        ok
    }

    /// Removes a named Discord presence profile.
    pub fn delete_presence_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        crate::views::settings::discord_profiles::remove_profile(
            &mut self.discord_presence_profiles,
            name,
        );
        if self
            .active_presence_profile
            .as_deref()
            .is_some_and(|active| active.eq_ignore_ascii_case(name.trim()))
        {
            self.active_presence_profile = None;
        }
        self.persist_prefs();
        cx.notify();
    }

    /// Marks the named Discord presence profile as active (or clears it).
    pub fn set_active_presence_profile(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        self.active_presence_profile = name;
        self.persist_prefs();
        cx.notify();
    }

    /// Flips a game's favorite flag, preserving every other user detail field.
    pub fn toggle_favorite(&mut self, game_id: uuid::Uuid, cx: &mut Context<Self>) {
        let Some(game) = self.games.iter().find(|g| g.id == game_id).cloned() else {
            return;
        };
        let mut input = crate::user_details::user_details_input(&game);
        input.favorite = !input.favorite;
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.set_user_details(game_id, input).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| match res {
                    Ok(updated) => {
                        if let Some(existing) = this.games.iter_mut().find(|g| g.id == game_id) {
                            *existing = updated.clone();
                        }
                        this.push_toast(
                            if updated.user.favorite {
                                "Added to favorites"
                            } else {
                                "Removed from favorites"
                            },
                            ToastTone::Info,
                            cx,
                        );
                        cx.notify();
                    }
                    Err(err) => this.push_toast(
                        format!("Favorite failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    /// Enables/disables motion transitions and persists it.
    pub fn set_reduce_motion(&mut self, reduced: bool, cx: &mut Context<Self>) {
        self.reduce_motion = reduced;
        crate::anim::set_reduce_motion(reduced);
        gpui_kit::base::set_reduce_motion_preference(
            if reduced {
                gpui_kit::base::ReduceMotionPreference::Reduce
            } else {
                gpui_kit::base::ReduceMotionPreference::Allow
            },
            cx,
        );
        self.persist_prefs();
        cx.notify();
    }

    /// Sets the poster card scale clamped to `0.65..=1.60` and persists it.
    pub fn set_poster_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
        let clamped = (scale * 20.0).round() / 20.0;
        self.poster_scale = crate::prefs::clamp_poster_scale(clamped);
        self.persist_prefs();
        cx.notify();
    }

    /// Switches the Library presentation mode and persists it.
    pub fn set_library_view_mode(&mut self, mode: LibraryViewMode, cx: &mut Context<Self>) {
        self.library_view_mode = mode;
        self.persist_prefs();
        cx.notify();
    }

    /// Sends the launcher window visibility to the lapis-discord host params (gates the
    /// browsing presence).
    pub fn set_launcher_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.set_launcher_visible(visible).await },
            move |res, cx| {
                if let Err(err) = res {
                    let _ = weak.update(cx, |s, cx| {
                        s.log_event(format!("Discord visibility update failed: {}", err.message));
                        cx.notify();
                    });
                }
            },
        );
    }

    /// Toggles launching Lapis Launcher automatically on Windows sign-in and verifies the
    /// registry write with a read-back query.
    pub fn set_start_with_os(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.start_with_os = enabled;
        self.persist_prefs();
        if self.backend.is_mock() {
            self.startup_verified = None;
            cx.notify();
            return;
        }
        let result = std::env::current_exe()
            .map_err(|err| format!("Could not locate the launcher executable: {err}"))
            .and_then(|exe| crate::startup::set_registered(enabled, &exe));
        match result {
            Ok(verified) => {
                self.startup_verified = Some(verified);
                if verified == enabled {
                    self.log_event(if enabled {
                        "Start with Windows registered and verified"
                    } else {
                        "Start with Windows removed"
                    });
                } else {
                    self.log_event(
                        "Start with Windows registry state did not match the requested change",
                    );
                }
            }
            Err(err) => {
                self.startup_verified = Some(false);
                self.log_event(format!("Start with Windows update failed: {err}"));
                self.push_toast(
                    format!("Startup setting failed: {err}"),
                    ToastTone::Error,
                    cx,
                );
            }
        }
        cx.notify();
    }

    /// Toggles descriptive/verbose entries in the Activity drawer Logs tab.
    pub fn set_verbose_logs(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.verbose_logs = enabled;
        self.persist_prefs();
        self.log_event(if enabled {
            "Verbose debug logging enabled"
        } else {
            "Verbose debug logging disabled"
        });
        cx.notify();
    }

    /// Toggles "Ask which launch command each time" for a game.
    pub fn toggle_ask_launch(&mut self, game_id: uuid::Uuid, cx: &mut Context<Self>) {
        let key = game_id.to_string();
        if !self.ask_launch_games.remove(&key) {
            self.ask_launch_games.insert(key);
        }
        self.persist_prefs();
        cx.notify();
    }

    /// Applies an accent swatch hex override and persists it.
    pub fn apply_accent(&mut self, hex: Option<u32>, cx: &mut Context<Self>) {
        self.accent_hex = hex;
        self.reapply_theme(cx);
        self.persist_prefs();
        cx.notify();
    }

    /// Re-applies the active theme preset with accent, high contrast, and radius density.
    pub fn reapply_theme(&mut self, cx: &mut Context<Self>) {
        let accent = self.accent_hex.map(crate::theme::swatch_hsla);
        set_theme_full(
            self.theme_preset,
            accent,
            self.high_contrast,
            self.corner_radius,
            cx,
        );
        crate::theme::set_custom_tokens(
            cx,
            self.custom_background_hex,
            self.custom_surface_hex,
            self.custom_foreground_hex,
        );
    }

    /// Applies a theme profile: sets preset/accent/radius/tokens/flags, persists and notifies.
    pub fn apply_theme_profile(
        &mut self,
        profile: crate::theme_profile::ThemeProfile,
        cx: &mut Context<Self>,
    ) {
        let profile = profile.normalized();
        self.theme_preset = profile.preset();
        self.accent_hex = profile.accent_hex;
        self.corner_radius = profile.radius_preset();
        self.high_contrast = profile.high_contrast;
        self.compact_mode = profile.compact_mode;
        self.ambient_background = profile.ambient_background;
        self.custom_background_hex = profile.background_hex;
        self.custom_surface_hex = profile.surface_hex;
        self.custom_foreground_hex = profile.foreground_hex;
        self.active_theme_profile = Some(profile.name.clone());
        self.reapply_theme(cx);
        self.persist_prefs();
        self.push_toast(
            format!("Applied theme profile `{}`", profile.name),
            ToastTone::Success,
            cx,
        );
        cx.notify();
    }

    /// Saves the current appearance as a named theme profile without switching to it.
    pub fn save_theme_profile(
        &mut self,
        name: &str,
        cx: &mut Context<Self>,
    ) -> crate::theme_profile::ThemeProfile {
        let profile = crate::theme_profile::ThemeProfile {
            name: name.to_owned(),
            base_preset: crate::theme_profile::ThemeProfile::preset_id(self.theme_preset)
                .to_owned(),
            accent_hex: self.accent_hex,
            background_hex: self.custom_background_hex,
            surface_hex: self.custom_surface_hex,
            foreground_hex: self.custom_foreground_hex,
            radius: self.corner_radius.as_str().to_owned(),
            high_contrast: self.high_contrast,
            compact_mode: self.compact_mode,
            ambient_background: self.ambient_background,
        };
        let stored = crate::theme_profile::upsert_profile(&mut self.theme_profiles, profile);
        self.active_theme_profile = Some(stored.name.clone());
        self.persist_prefs();
        self.push_toast(
            format!("Saved theme profile `{}`", stored.name),
            ToastTone::Success,
            cx,
        );
        cx.notify();
        stored
    }

    /// Deletes a saved theme profile by name.
    pub fn delete_theme_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        crate::theme_profile::remove_profile(&mut self.theme_profiles, name);
        if self.active_theme_profile.as_deref() == Some(name) {
            self.active_theme_profile = None;
        }
        self.persist_prefs();
        cx.notify();
    }

    /// Resets custom token overrides to the base preset.
    pub fn clear_custom_theme_tokens(&mut self, cx: &mut Context<Self>) {
        self.custom_background_hex = None;
        self.custom_surface_hex = None;
        self.custom_foreground_hex = None;
        self.reapply_theme(cx);
        self.persist_prefs();
        cx.notify();
    }

    /// Effective window rem size honoring UI scale and compact density.
    pub fn rem_size(&self) -> f32 {
        16.0 * self.ui_scale * if self.compact_mode { 0.88 } else { 1.0 }
    }

    /// Toggles the accessibility high-contrast boost over the active theme.
    pub fn set_high_contrast(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.high_contrast = enabled;
        self.reapply_theme(cx);
        self.persist_prefs();
        cx.notify();
    }

    /// Toggles compact density mode and persists it.
    pub fn set_compact_mode(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.compact_mode = enabled;
        self.persist_prefs();
        cx.notify();
    }

    /// Sets shared corner radius density and persists it.
    pub fn set_corner_radius(&mut self, radius: CornerRadiusPreset, cx: &mut Context<Self>) {
        self.corner_radius = radius;
        self.reapply_theme(cx);
        self.persist_prefs();
        cx.notify();
    }

    /// Toggles the subtle ambient background/translucent chrome option.
    pub fn set_ambient_background(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.ambient_background = enabled;
        self.persist_prefs();
        cx.notify();
    }

    /// Sets the interface language and persists it.
    pub fn set_language(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.language = lang;
        crate::i18n::set_language(lang);
        self.persist_prefs();
        cx.notify();
    }

    /// Persisted sidebar entries in effective order with visibility flags.
    pub fn sidebar_entries(&self) -> Vec<SidebarEntry> {
        crate::sidebar::effective_entries(&self.sidebar_order, &self.sidebar_hidden)
    }

    /// Shows or hides a sidebar section and persists it.
    pub fn toggle_sidebar_item(&mut self, key: SidebarKey, cx: &mut Context<Self>) {
        self.sidebar_hidden =
            crate::sidebar::toggle_hidden(&self.sidebar_order, &self.sidebar_hidden, key);
        self.persist_prefs();
        cx.notify();
    }

    /// Moves a sidebar section up (`delta = -1`) or down (`delta = 1`) and persists it.
    pub fn move_sidebar_item(&mut self, key: SidebarKey, delta: i32, cx: &mut Context<Self>) {
        self.sidebar_order =
            crate::sidebar::move_entry(&self.sidebar_order, &self.sidebar_hidden, key, delta);
        self.persist_prefs();
        cx.notify();
    }

    /// Restores the default sidebar order and visibility.
    pub fn reset_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_order.clear();
        self.sidebar_hidden.clear();
        self.persist_prefs();
        cx.notify();
    }

    /// Marks first-run onboarding complete and closes any open onboarding overlay.
    pub fn complete_onboarding(&mut self, cx: &mut Context<Self>) {
        self.onboarding_complete = true;
        self.onboarding_open = false;
        self.persist_prefs();
        cx.notify();
    }

    /// Reopens the onboarding tour from the palette or settings.
    pub fn open_onboarding(&mut self, cx: &mut Context<Self>) {
        self.onboarding_open = true;
        self.onboarding_step = 0;
        cx.notify();
    }

    /// Updates the active onboarding wizard step.
    pub fn set_onboarding_step(&mut self, step: usize, cx: &mut Context<Self>) {
        self.onboarding_step = step.min(crate::views::onboarding::STEP_COUNT.saturating_sub(1));
        cx.notify();
    }

    /// Closes the onboarding overlay without changing completion (used by Skip via complete).
    pub fn close_onboarding_overlay(&mut self, cx: &mut Context<Self>) {
        self.onboarding_open = false;
        self.onboarding_complete = true;
        self.persist_prefs();
        cx.notify();
    }

    pub fn open_add_game(&mut self, cx: &mut Context<Self>) {
        self.add_game_open = true;
        cx.notify();
    }

    pub fn close_add_game(&mut self, cx: &mut Context<Self>) {
        self.add_game_open = false;
        cx.notify();
    }

    /// Opens the Smart Install wizard for `game_id` (install or update mode).
    pub fn open_install_wizard(
        &mut self,
        game_id: uuid::Uuid,
        update: bool,
        cx: &mut Context<Self>,
    ) {
        self.install_wizard =
            Some(crate::views::install_wizard::InstallWizardRequest { game_id, update });
        cx.notify();
    }

    pub fn close_install_wizard(&mut self, cx: &mut Context<Self>) {
        self.install_wizard = None;
        cx.notify();
    }

    /// Sets UI scale factor clamped between 0.85 and 1.40 and persists it.
    pub fn set_ui_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
        let clamped = (scale * 20.0).round() / 20.0;
        self.ui_scale = clamped.clamp(0.85, 1.40);
        self.persist_prefs();
        cx.notify();
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        self.persist_prefs();
        cx.notify();
    }

    pub fn toggle_drawer(&mut self, cx: &mut Context<Self>) {
        self.drawer_open = !self.drawer_open;
        cx.notify();
    }

    pub fn set_drawer_tab(&mut self, tab: DrawerTab, cx: &mut Context<Self>) {
        self.drawer_tab = tab;
        self.drawer_open = true;
        cx.notify();
    }

    pub fn open_command_palette(&mut self, cx: &mut Context<Self>) {
        self.command_palette_open = true;
        cx.notify();
    }

    pub fn close_command_palette(&mut self, cx: &mut Context<Self>) {
        if self.command_palette_open {
            self.command_palette_open = false;
            cx.notify();
        }
    }

    pub fn apply_theme(&mut self, preset: LapisThemePreset, cx: &mut Context<Self>) {
        self.theme_preset = preset;
        self.reapply_theme(cx);
        self.persist_prefs();
        self.push_toast(format!("Theme: {}", preset.label()), ToastTone::Info, cx);
        cx.notify();
    }

    pub fn push_toast(
        &mut self,
        message: impl Into<String>,
        tone: ToastTone,
        cx: &mut Context<Self>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        let msg = message.into();
        self.toasts.push(ToastItem {
            id,
            message: msg.clone(),
            tone,
            exiting: false,
        });
        if self.toasts.len() > MAX_TOASTS {
            self.toasts.remove(0);
        }
        self.toast_history.push(ToastItem {
            id,
            message: msg,
            tone,
            exiting: false,
        });
        if self.toast_history.len() > 40 {
            let overflow = self.toast_history.len() - 40;
            self.toast_history.drain(0..overflow);
        }
        if !self.toast_center_open {
            self.unread_toasts = self.unread_toasts.saturating_add(1);
        }
        cx.notify();
        let entity: Entity<Self> = cx.entity();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            entity.update(cx, |this, cx| this.dismiss_toast(id, cx));
        })
        .detach();
    }

    /// Starts the toast exit transition; the item is removed shortly afterwards.
    pub fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        let reduce = self.reduce_motion || crate::anim::reduce_motion_enabled();
        let mut changed = false;
        if reduce {
            let before = self.toasts.len();
            self.toasts.retain(|t| t.id != id);
            changed = self.toasts.len() != before;
        } else if let Some(toast) = self.toasts.iter_mut().find(|t| t.id == id)
            && !toast.exiting
        {
            toast.exiting = true;
            changed = true;
            let entity: Entity<Self> = cx.entity();
            cx.spawn(async move |_, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(220))
                    .await;
                entity.update(cx, |this, cx| this.remove_toast(id, cx));
            })
            .detach();
        }
        if changed {
            cx.notify();
        }
    }

    /// Removes a toast immediately (end of exit transition).
    pub fn remove_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.id != id);
        if self.toasts.len() != before {
            cx.notify();
        }
    }

    pub fn toggle_toast_center(&mut self, cx: &mut Context<Self>) {
        self.toast_center_open = !self.toast_center_open;
        if self.toast_center_open {
            self.unread_toasts = 0;
        }
        cx.notify();
    }

    pub fn close_toast_center(&mut self, cx: &mut Context<Self>) {
        if self.toast_center_open {
            self.toast_center_open = false;
            cx.notify();
        }
    }

    pub fn clear_toast_history(&mut self, cx: &mut Context<Self>) {
        self.toast_history.clear();
        self.toasts.clear();
        self.toast_center_open = false;
        self.unread_toasts = 0;
        cx.notify();
    }

    pub fn set_log_filter(&mut self, filter: LogFilter, cx: &mut Context<Self>) {
        self.log_filter = filter;
        cx.notify();
    }

    /// Runs the configured executable processor (e.g. Steamless) for `game_id`.
    pub fn run_steamless_on(&mut self, game_id: uuid::Uuid, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.rerun_processor(game_id).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| match res {
                    Ok(record) => {
                        let label = match record.status {
                            lapis_domain::ProcessorStatus::Applied => "Processor applied",
                            lapis_domain::ProcessorStatus::NotNeeded => "No changes needed",
                            lapis_domain::ProcessorStatus::Failed => "Processor failed",
                            _ => "Processor ran",
                        };
                        let msg = record
                            .message
                            .clone()
                            .map(|m| format!("{label}: {m}"))
                            .unwrap_or_else(|| label.to_string());
                        this.log_event(msg.clone());
                        this.push_toast(
                            msg,
                            if record.status == lapis_domain::ProcessorStatus::Failed {
                                ToastTone::Error
                            } else {
                                ToastTone::Success
                            },
                            cx,
                        );
                        this.refresh_games(cx);
                    }
                    Err(err) => this.push_toast(
                        format!("Processor failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    pub fn log_event(&mut self, message: impl Into<String>) {
        let message = message.into();
        let level = crate::diagnostics::classify_level(&message);
        self.logs.insert(
            0,
            LogEntry {
                at: Utc::now(),
                level,
                message,
            },
        );
        self.logs.truncate(MAX_LOGS);
    }

    pub fn installed_game_count(&self) -> usize {
        self.games
            .iter()
            .filter(|g| {
                matches!(
                    g.state,
                    GameState::Installed | GameState::Running | GameState::Suspended
                )
            })
            .count()
    }

    pub fn active_transfer_count(&self) -> usize {
        self.transfers
            .iter()
            .filter(|t| matches!(t.state, TransferState::Queued | TransferState::Running))
            .count()
    }

    pub fn conflict_count(&self) -> usize {
        self.conflicts.len()
    }

    pub fn sync_tone(&self) -> SyncBadgeTone {
        if self.is_syncing {
            return SyncBadgeTone::Syncing;
        }
        if !self.conflicts.is_empty() {
            return SyncBadgeTone::Warning;
        }
        match self.sync_status.as_ref().map(|s| s.state) {
            Some(SyncStatusState::Syncing) => SyncBadgeTone::Syncing,
            Some(SyncStatusState::Idle) => SyncBadgeTone::Ok,
            Some(SyncStatusState::Disabled | SyncStatusState::Offline) => SyncBadgeTone::Offline,
            Some(SyncStatusState::Error) => SyncBadgeTone::Danger,
            None => SyncBadgeTone::Offline,
        }
    }

    /// Saves (or replaces by name) a named identity profile in preferences.
    pub fn save_identity_profile(
        &mut self,
        profile: crate::identity_profiles::IdentityProfile,
        cx: &mut Context<Self>,
    ) {
        let name = profile.name.trim().to_owned();
        if name.is_empty() {
            self.push_toast("Enter a profile name first.", ToastTone::Warning, cx);
            return;
        }
        if crate::identity_profiles::upsert_profile(&mut self.identity_profiles, profile.clone()) {
            self.persist_prefs();
            self.push_toast(
                format!("Identity profile saved: {name}"),
                ToastTone::Success,
                cx,
            );
        } else {
            self.push_toast(
                "Identity profile was not saved (profile limit reached).",
                ToastTone::Warning,
                cx,
            );
        }
        cx.notify();
    }

    /// Deletes a named identity profile from preferences.
    pub fn delete_identity_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        crate::identity_profiles::remove_profile(&mut self.identity_profiles, name);
        if self
            .active_identity_profile
            .as_deref()
            .is_some_and(|active| active.eq_ignore_ascii_case(name))
        {
            self.active_identity_profile = None;
        }
        self.persist_prefs();
        self.push_toast(
            format!("Identity profile removed: {name}"),
            ToastTone::Info,
            cx,
        );
        cx.notify();
    }

    /// Applies a named profile to the backend Steam emulator identity.
    pub fn apply_identity_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(profile) =
            crate::identity_profiles::find_profile(&self.identity_profiles, name).cloned()
        else {
            self.push_toast(
                format!("Identity profile not found: {name}"),
                ToastTone::Warning,
                cx,
            );
            return;
        };
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        let profile_name = profile.name.clone();
        spawn_with_result(
            cx,
            async move { backend.set_identity(profile.to_identity()).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    match res {
                        Ok(saved) => {
                            this.identity = Some(saved);
                            this.active_identity_profile = Some(profile_name.clone());
                            this.persist_prefs();
                            this.log_event(format!("Identity profile applied: {profile_name}"));
                            this.push_toast(
                                format!("Switched identity profile: {profile_name}"),
                                ToastTone::Success,
                                cx,
                            );
                            this.refresh_profile(cx);
                        }
                        Err(err) => this.push_toast(
                            format!("Identity profile failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        ),
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Saves or replaces a custom processor preset in preferences.
    pub fn save_processor_preset(
        &mut self,
        preset: crate::processor_presets::ProcessorPreset,
        cx: &mut Context<Self>,
    ) -> bool {
        let saved =
            crate::processor_presets::upsert_custom_preset(&mut self.processor_presets, preset);
        if saved {
            self.persist_prefs();
            cx.notify();
        }
        saved
    }

    /// Removes a custom processor preset by name.
    pub fn delete_processor_preset(&mut self, name: &str, cx: &mut Context<Self>) {
        crate::processor_presets::remove_custom_preset(&mut self.processor_presets, name);
        self.persist_prefs();
        cx.notify();
    }

    /// Refreshes all dashboard data concurrently from the active backend.
    pub fn refresh_all(&mut self, cx: &mut Context<Self>) {
        self.refresh_games(cx);
        self.refresh_playtime_days(cx);
        self.refresh_transfers(cx);
        self.refresh_saves(cx);
        self.refresh_sync(cx);
        self.refresh_extensions(cx);
        self.refresh_profile(cx);
    }

    pub fn refresh_games(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let entity = cx.entity();
        let seq = self.games_req_seq.wrapping_add(1);
        self.games_req_seq = seq;
        spawn_with_result(
            cx,
            async move { backend.list_games().await },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    if this.games_req_seq != seq {
                        return;
                    }
                    match res {
                    Ok(games) => {
                        this.games = games;
                        this.games_loaded = true;
                        this.games_loaded_at = Some(Utc::now());
                        if this
                            .network_error
                            .as_deref()
                            .is_some_and(|m| m.starts_with("Library refresh failed"))
                        {
                            this.network_error = None;
                        }
                        this.refresh_playtime_days(cx);
                    }
                    Err(err) => {
                        this.games_loaded = true;
                        this.network_error = Some(format!(
                            "Library refresh failed: {}. Showing cached metadata when available.",
                            err.message
                        ));
                        this.log_event(format!("Library refresh failed: {}", err.message));
                    }
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Loads daily per-game playtime for the recent activity sparkline window.
    pub fn refresh_playtime_days(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let entity = cx.entity();
        let to = Utc::now();
        let from = to - ChronoDuration::days(crate::views::library::activity::SPARK_DAYS as i64);
        let offset_minutes = Local::now().offset().local_minus_utc() / 60;
        spawn_with_result(
            cx,
            async move { backend.playtime_days(from, to, offset_minutes, None).await },
            move |res, cx| {
                if let Ok(days) = res {
                    entity.update(cx, |this, cx| {
                        this.playtime_days = days;
                        cx.notify();
                    });
                }
            },
        );
    }

    /// Applies an updated transfer job to the local list (inserting it when new).
    pub fn apply_transfer_job(&mut self, job: TransferJob, cx: &mut Context<Self>) {
        if let Some(existing) = self.transfers.iter_mut().find(|t| t.id == job.id) {
            *existing = job;
        } else {
            self.transfers.insert(0, job);
        }
        cx.notify();
    }

    fn transfer_job_op(&mut self, id: uuid::Uuid, cx: &mut Context<Self>, op: TransferOpFn) {
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(cx, op(backend, id), move |res, cx| {
            if let Ok(job) = res {
                let _ = weak.update(cx, |this, cx| this.apply_transfer_job(job, cx));
            } else if let Err(err) = res {
                let _ = weak.update(cx, |this, cx| {
                    this.push_toast(
                        format!("Transfer action failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    );
                });
            }
        });
    }

    pub fn pause_transfer(&mut self, id: uuid::Uuid, cx: &mut Context<Self>) {
        self.transfer_job_op(id, cx, |b, id| {
            Box::pin(async move { b.pause_transfer(id).await })
        });
    }

    pub fn resume_transfer(&mut self, id: uuid::Uuid, cx: &mut Context<Self>) {
        self.transfer_job_op(id, cx, |b, id| {
            Box::pin(async move { b.resume_transfer(id).await })
        });
    }

    pub fn cancel_transfer(&mut self, id: uuid::Uuid, cx: &mut Context<Self>) {
        self.transfer_job_op(id, cx, |b, id| {
            Box::pin(async move { b.cancel_transfer(id).await })
        });
    }

    /// Retries a failed or interrupted transfer through the engine's resume path.
    pub fn retry_transfer(&mut self, id: uuid::Uuid, cx: &mut Context<Self>) {
        self.transfer_job_op(id, cx, |b, id| {
            Box::pin(async move { b.resume_transfer(id).await })
        });
    }

    fn transfer_many_op(
        &mut self,
        ids: Vec<uuid::Uuid>,
        cx: &mut Context<Self>,
        verb: &'static str,
        op: TransferOpFn,
    ) {
        if ids.is_empty() {
            return;
        }
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move {
                let mut jobs = Vec::new();
                let mut failed = 0usize;
                for id in ids {
                    match op(backend.clone(), id).await {
                        Ok(job) => jobs.push(job),
                        Err(_) => failed += 1,
                    }
                }
                (jobs, failed)
            },
            move |(jobs, failed), cx| {
                let _ = weak.update(cx, |this, cx| {
                    for job in jobs {
                        this.apply_transfer_job(job, cx);
                    }
                    let count = this
                        .transfers
                        .iter()
                        .filter(|j| j.state.is_active())
                        .count();
                    let msg = if failed > 0 {
                        format!("{verb} transfers: {failed} failed · {count} active")
                    } else {
                        format!("{verb} {count} active transfer(s)")
                    };
                    this.push_toast(
                        msg,
                        if failed > 0 {
                            ToastTone::Warning
                        } else {
                            ToastTone::Info
                        },
                        cx,
                    );
                    cx.notify();
                });
            },
        );
    }

    /// Pauses every queued or running transfer.
    pub fn pause_all_transfers(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<uuid::Uuid> = self
            .transfers
            .iter()
            .filter(|j| matches!(j.state, TransferState::Queued | TransferState::Running))
            .map(|j| j.id)
            .collect();
        self.transfer_many_op(ids, cx, "Paused", |b, id| {
            Box::pin(async move { b.pause_transfer(id).await })
        });
    }

    /// Resumes every paused, interrupted, or retryable failed transfer.
    pub fn resume_all_transfers(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<uuid::Uuid> = self
            .transfers
            .iter()
            .filter(|j| j.state == TransferState::Paused || j.can_resume())
            .map(|j| j.id)
            .collect();
        self.transfer_many_op(ids, cx, "Resumed", |b, id| {
            Box::pin(async move { b.resume_transfer(id).await })
        });
    }

    pub fn toggle_transfer_expanded(&mut self, id: uuid::Uuid, cx: &mut Context<Self>) {
        if !self.transfer_expanded.remove(&id) {
            self.transfer_expanded.insert(id);
        }
        cx.notify();
    }

    /// Cycles the global speed-limit preset (saved in UI prefs; engine throttling is not exposed).
    pub fn cycle_global_speed_limit(&mut self, cx: &mut Context<Self>) {
        self.transfer_global_speed_limit_kbps =
            crate::views::transfers::queue::next_speed_limit(self.transfer_global_speed_limit_kbps);
        self.persist_prefs();
        cx.notify();
    }

    /// Sets a per-transfer speed limit in KiB/s (`0` clears the override).
    pub fn set_transfer_speed_limit(&mut self, id: uuid::Uuid, kbps: u32, cx: &mut Context<Self>) {
        let key = id.to_string();
        if kbps == 0 {
            self.transfer_speed_limits.remove(&key);
        } else {
            self.transfer_speed_limits.insert(key, kbps);
        }
        self.persist_prefs();
        cx.notify();
    }

    /// Moves an active transfer up (`delta = -1`) or down (`delta = 1`) in priority order.
    pub fn move_transfer_priority(&mut self, id: uuid::Uuid, delta: i32, cx: &mut Context<Self>) {
        let mut order =
            crate::views::transfers::queue::current_order(&self.transfers, &self.transfer_priority);
        if crate::views::transfers::queue::move_priority(&mut order, &id.to_string(), delta)
            .is_some()
        {
            self.transfer_priority = order;
            self.persist_prefs();
            cx.notify();
        }
    }

    /// Opens a transfer's destination folder in the system file manager.
    pub fn open_transfer_destination(&mut self, path: String, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.open_dir(std::path::PathBuf::from(path)).await },
            move |res, cx| {
                if let Err(err) = res {
                    let _ = weak.update(cx, |this, cx| {
                        this.push_toast(
                            format!("Open destination failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    });
                }
            },
        );
    }

    /// Removes a terminal transfer job from the queue and refreshes the library.
    pub fn discard_transfer(&mut self, id: uuid::Uuid, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.discard_transfer(id).await },
            move |res, cx| match res {
                Ok(()) => {
                    let _ = weak.update(cx, |this, cx| {
                        this.transfers.retain(|t| t.id != id);
                        this.transfer_expanded.remove(&id);
                        this.transfer_priority.retain(|p| *p != id.to_string());
                        this.transfer_speed_limits.remove(&id.to_string());
                        this.persist_prefs();
                        this.refresh_games(cx);
                        cx.notify();
                    });
                }
                Err(err) => {
                    let _ = weak.update(cx, |this, cx| {
                        this.push_toast(
                            format!("Discard failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    });
                }
            },
        );
    }

    /// Clears all finished/failed/cancelled transfers.
    pub fn clear_finished_transfers(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.remove_finished_transfers().await },
            move |res, cx| match res {
                Ok(count) => {
                    let _ = weak.update(cx, |this, cx| {
                        this.refresh_transfers(cx);
                        if count > 0 {
                            this.push_toast(
                                format!("Cleared {count} finished transfer(s)"),
                                ToastTone::Info,
                                cx,
                            );
                        }
                        cx.notify();
                    });
                }
                Err(err) => {
                    let _ = weak.update(cx, |this, cx| {
                        this.push_toast(
                            format!("Clear failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    });
                }
            },
        );
    }

    pub fn refresh_transfers(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move { backend.list_transfers(60).await },
            move |res, cx| {
                if let Ok(transfers) = res {
                    entity.update(cx, |this, cx| {
                        this.transfers = transfers;
                        let active_ids: HashSet<String> = this
                            .transfers
                            .iter()
                            .filter(|t| !crate::views::transfers::queue::is_history_state(t.state))
                            .map(|t| t.id.to_string())
                            .collect();
                        crate::views::transfers::queue::prune_priority(
                            &mut this.transfer_priority,
                            &active_ids,
                        );
                        cx.notify();
                    });
                }
            },
        );
    }

    pub fn refresh_saves(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move { backend.list_saves(5).await },
            move |res, cx| {
                if let Ok(saves) = res {
                    entity.update(cx, |this, cx| {
                        this.saves = saves;
                        cx.notify();
                    });
                }
            },
        );
    }

    pub fn refresh_sync(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move {
                (
                    backend.sync_status().await,
                    backend.remotes().await,
                    backend.list_conflicts(None).await,
                )
            },
            move |(status, remotes, conflicts), cx| {
                entity.update(cx, |this, cx| {
                    if let Ok(s) = status {
                        this.sync_status = Some(s);
                    }
                    if let Ok(r) = remotes {
                        this.remotes = r;
                    }
                    if let Ok(c) = conflicts {
                        this.conflicts = deduplicate_conflicts(c);
                    }
                    cx.notify();
                });
            },
        );
    }

    pub fn refresh_extensions(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move { backend.list_extensions().await },
            move |res, cx| {
                if let Ok(ext) = res {
                    entity.update(cx, |this, cx| {
                        // Only reload games when the usable extension set changed: enabled
                        // acquisition extensions contribute Depot sources to games.
                        let mut new_sig: Vec<(String, bool, bool)> = ext
                            .extensions
                            .iter()
                            .map(|e| (e.id.clone(), e.enabled, e.problem.is_none()))
                            .collect();
                        new_sig.sort();
                        let changed = this.extensions.as_ref().is_some_and(|old| {
                            let mut old_sig: Vec<(String, bool, bool)> = old
                                .extensions
                                .iter()
                                .map(|e| (e.id.clone(), e.enabled, e.problem.is_none()))
                                .collect();
                            old_sig.sort();
                            old_sig != new_sig
                        });
                        this.extensions = Some(ext);
                        if changed {
                            this.refresh_games(cx);
                        }
                        cx.notify();
                    });
                }
            },
        );
    }

    pub fn refresh_profile(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move {
                (
                    backend.get_identity().await,
                    backend.discord_status().await,
                    backend.get_engine_status().await,
                )
            },
            move |(identity, discord, engine), cx| {
                entity.update(cx, |this, cx| {
                    if let Ok(id) = identity {
                        this.identity = Some(id);
                    }
                    match discord {
                        Ok(d) => this.apply_discord_status(d),
                        Err(err) => {
                            this.record_discord_error(format!("{}: {}", err.code, err.message))
                        }
                    }
                    if let Ok(e) = engine {
                        this.engine_status = Some(e);
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Refreshes identity, engine, and Discord status again after `delay` (used after a
    /// Discord config change restarts the extension so its new status is picked up).
    pub fn refresh_profile_after(&self, delay: Duration, cx: &mut Context<Self>) {
        let entity: Entity<Self> = cx.entity();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(delay).await;
            entity.update(cx, |this, cx| this.refresh_profile(cx));
        })
        .detach();
    }

    /// Triggers an immediate sync pass across all configured remotes.
    pub fn trigger_sync_now(&mut self, cx: &mut Context<Self>) {
        if self.is_syncing {
            return;
        }
        self.is_syncing = true;
        self.log_event("Sync pass started");
        cx.notify();
        let backend = self.backend.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move { backend.sync_now(None).await },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.is_syncing = false;
                    match res {
                        Ok(_) => {
                            this.log_event("Sync pass completed");
                            this.push_toast("Sync complete", ToastTone::Success, cx);
                            this.refresh_sync(cx);
                            this.refresh_saves(cx);
                        }
                        Err(err) => {
                            this.log_event(format!("Sync failed: {}", err.message));
                            this.push_toast(
                                format!("Sync failed: {}", err.message),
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

    fn start_event_listener(&self, cx: &mut Context<Self>) {
        let rx = self.backend.subscribe_events();
        let entity = cx.entity();
        cx.spawn(async move |_, cx| {
            while let Ok(event) = rx.recv().await {
                let keep_going = !matches!(event, EngineEvent::ShutDown);
                entity.update(cx, |this, cx| this.handle_engine_event(event, cx));
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn handle_engine_event(&mut self, event: EngineEvent, cx: &mut Context<Self>) {
        match event {
            EngineEvent::GameChanged { .. } | EngineEvent::GameStateChanged { .. } => {
                self.refresh_games(cx);
            }
            EngineEvent::TransferChanged { job } => {
                if let Some(existing) = self.transfers.iter_mut().find(|t| t.id == job.id) {
                    *existing = job;
                } else {
                    self.transfers.insert(0, job);
                }
                cx.notify();
            }
            EngineEvent::TransferRemoved { id } => {
                self.transfers.retain(|t| t.id != id);
                self.transfer_expanded.remove(&id);
                self.transfer_priority.retain(|p| *p != id.to_string());
                self.transfer_speed_limits.remove(&id.to_string());
                cx.notify();
            }
            EngineEvent::SyncStateChanged {
                state,
                remote_id,
                game_ids,
                datasets,
                error,
            } => {
                let mut parts = vec![format!("Sync: {state:?}")];
                if let Some(err) = error.as_ref() {
                    parts.push(format!("error={}", err.message));
                }
                if self.verbose_logs {
                    if let Some(rid) = remote_id.as_deref() {
                        parts.push(format!("remote={rid}"));
                    }
                    if let Some(ds) = datasets.as_ref().filter(|d| !d.is_empty()) {
                        let names: Vec<String> = ds.iter().map(|d| format!("{d:?}")).collect();
                        parts.push(format!("datasets=[{}]", names.join(", ")));
                    }
                    if let Some(ids) = game_ids.as_ref().filter(|g| !g.is_empty()) {
                        parts.push(format!("games={}", ids.len()));
                    }
                }
                // Only log non-empty transitions (always log when verbose or on error).
                let is_noisy = matches!(state, lapis_engine::SyncEventState::Syncing)
                    && !self.verbose_logs
                    && error.is_none();
                if !is_noisy {
                    self.log_event(parts.join(" · "));
                }
                self.refresh_sync(cx);
                // Refresh games so the game detail hero sync pill never gets stuck on Syncing.
                self.refresh_games(cx);
            }
            EngineEvent::ConflictResolved { conflict_id, .. } => {
                self.log_event(format!("Resolved conflict {conflict_id}"));
                self.refresh_sync(cx);
                self.refresh_saves(cx);
            }
            EngineEvent::RemotesChanged => self.refresh_sync(cx),
            EngineEvent::ExtensionsChanged | EngineEvent::ExtensionConfigChanged { .. } => {
                self.refresh_extensions(cx);
                self.refresh_profile(cx);
            }
            EngineEvent::Resync => self.refresh_all(cx),
            EngineEvent::ShutDown => self.log_event("Engine shutting down"),
            _ => {}
        }
    }

    /// Changes the active update channel (`Beta` or `Pre-release`) and re-checks updates.
    pub fn set_update_channel(
        &mut self,
        channel: lapis_launcher_core::updates::UpdateChannel,
        cx: &mut Context<Self>,
    ) {
        self.update_channel = channel;
        self.available_update = None;
        self.persist_prefs();
        self.check_updates_silently(cx);
        cx.notify();
    }

    /// Silently checks GitHub Releases for a newer version on the active channel.
    pub fn check_updates_silently(&mut self, cx: &mut Context<Self>) {
        if self.backend.is_mock() {
            return;
        }
        let channel = self.update_channel;
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { lapis_launcher_core::updates::check_update_for_channel(channel).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| match res {
                    Ok(info) => {
                        this.last_update_check = Some(Utc::now());
                        if let Some(found) = info.as_ref() {
                            this.log_event(format!("Update available: v{}", found.version));
                            let snoozed = this.snoozed_update_version.as_deref()
                                == Some(found.version.as_str());
                            if !snoozed && !this.installing_update {
                                this.update_modal_open = true;
                            }
                        }
                        this.available_update = info;
                        this.persist_prefs();
                        cx.notify();
                    }
                    Err(err) => {
                        this.log_event(format!("Update check failed: {}", err.message));
                    }
                });
            },
        );
    }

    /// Downloads and launches the installer for the available update directly (legacy path;
    /// new installs route through the verified staging flow in [`state_power`]).
    pub fn install_update(&mut self, info: UpdateInfo, cx: &mut Context<Self>) {
        self.stage_update(info, cx);
    }

    fn start_clock_ticker(&self, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(30))
                    .await;
                let alive = weak.update(cx, |this, cx| {
                    this.clock_tick = this.clock_tick.wrapping_add(1);
                    // 720 * 30s = 6 hours periodic background update check
                    if this.clock_tick.is_multiple_of(720) && this.auto_check_updates {
                        this.check_updates_silently(cx);
                    }
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }
}

/// Deduplicates sync conflicts by `(conflict.id, conflict.game_id)` preserving order.
pub fn deduplicate_conflicts(items: Vec<SyncConflictDto>) -> Vec<SyncConflictDto> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if seen.insert((item.id.clone(), item.game_id)) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapis_domain::Dataset;
    use uuid::Uuid;

    fn sample_conflict(id: &str, game_id: Uuid) -> SyncConflictDto {
        SyncConflictDto {
            id: id.to_string(),
            dataset: Dataset::Saves,
            game_id,
            detected_at: Utc::now(),
            sides: Vec::new(),
        }
    }

    #[test]
    fn deduplicates_conflicts_by_id_and_game_id() {
        let g1 = Uuid::from_u128(1);
        let g2 = Uuid::from_u128(2);
        let deduped = deduplicate_conflicts(vec![
            sample_conflict("c1", g1),
            sample_conflict("c1", g1),
            sample_conflict("c1", g2),
            sample_conflict("c2", g1),
        ]);
        assert_eq!(deduped.len(), 3);
    }
}
