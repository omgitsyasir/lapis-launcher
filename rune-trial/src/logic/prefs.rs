//! Pure-Rust UI preferences persistence for Lapis Launcher.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::logic::discord_art::ExternalArt;
use crate::logic::discord_profiles::PresenceProfile;
use crate::logic::identity_profiles::IdentityProfile;
use crate::logic::processor_presets::ProcessorPreset;
use crate::logic::query::{LibraryQuery, SavedLibraryFilter};
use crate::logic::theme::{CornerRadiusPreset, LapisThemePreset};
use crate::logic::theme_profile::ThemeProfile;

const APP_DIR_NAME: &str = "dev.lapis.launcher-gpui";
const PREFS_FILE_NAME: &str = "ui-prefs.json";
const DEFAULT_THEME_PRESET: &str = "lapis-oled";

static PORTABLE_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Sets the portable data folder so prefs live beside the executable.
pub fn set_portable_dir(dir: PathBuf) {
    let _ = PORTABLE_DIR.set(dir);
}

/// True when launched with `--portable`.
pub fn is_portable() -> bool {
    PORTABLE_DIR.get().is_some()
}

/// The portable data folder when `--portable` is active.
pub fn portable_dir() -> Option<&'static Path> {
    PORTABLE_DIR.get().map(PathBuf::as_path)
}

pub const UI_SCALE_MIN: f32 = 0.85;
pub const UI_SCALE_MAX: f32 = 1.875;
/// The scale this app is drawn for, shown as 100%. The older launcher calls it 125%.
pub const UI_SCALE_DEFAULT: f32 = 1.25;

pub const POSTER_SCALE_MIN: f32 = 0.65;
pub const POSTER_SCALE_MAX: f32 = 1.60;
pub const POSTER_SCALE_DEFAULT: f32 = 1.0;

/// Persisted user interface preferences for Lapis Launcher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPrefs {
    pub theme_preset: String,
    pub accent_hex: Option<u32>,
    pub adapt_artwork: bool,
    pub reduce_motion: bool,
    pub ui_scale: f32,
    /// True once the 125% UI-scale default has been applied (or the user changed the scale).
    pub ui_scale_defaulted: bool,
    pub poster_scale: f32,
    pub library_view_mode: String,
    pub sidebar_collapsed: bool,
    pub discord_browse_rpc: bool,
    pub discord_browsing_defaulted: bool,
    pub close_to_tray: bool,
    pub start_with_os: bool,
    pub verbose_logs: bool,
    pub update_channel: String,
    pub ask_launch_games: Vec<String>,
    pub library_sort: String,
    pub library_sort_asc: bool,
    pub library_filter: String,
    pub library_query: LibraryQuery,
    pub library_search_scope: String,
    pub library_search_recents: Vec<String>,
    pub library_saved_filters: Vec<SavedLibraryFilter>,
    pub pinned_games: Vec<String>,
    pub library_banner_density: String,
    pub library_banner_badges: bool,
    pub library_banner_art: String,
    pub library_banner_hover: String,
    /// Global transfer speed limit preset in KiB/s (0 = unlimited).
    pub transfer_global_speed_limit_kbps: u32,
    /// Per-transfer speed limits keyed by transfer job id (KiB/s; 0/absent = global).
    pub transfer_speed_limits: BTreeMap<String, u32>,
    /// Manual display priority order for active transfers (job ids first = higher priority).
    pub transfer_priority: Vec<String>,
    /// Named Steam emulator identity profiles available for quick switch.
    pub identity_profiles: Vec<IdentityProfile>,
    /// Name of the last applied identity profile, when any.
    pub active_identity_profile: Option<String>,
    /// User-saved custom executable processor presets.
    pub processor_presets: Vec<ProcessorPreset>,
    /// Discord asset keys the user marked as uploaded to their Discord application.
    pub discord_uploaded_assets: Vec<String>,
    /// User-saved external https image URLs for Discord Rich Presence previews/notes.
    pub discord_external_art: Vec<ExternalArt>,
    /// Named Discord presence profiles.
    pub discord_presence_profiles: Vec<PresenceProfile>,
    /// Name of the last applied Discord presence profile, when any.
    pub active_presence_profile: Option<String>,
    /// Persisted sidebar section order (stable ids from `sidebar::SidebarKey`).
    pub sidebar_order: Vec<String>,
    /// Persisted hidden sidebar section ids.
    pub sidebar_hidden: Vec<String>,
    /// Compact density mode (tighter spacing/text scale).
    pub compact_mode: bool,
    /// Shared corner radius density preset (`sharp` / `default` / `rounded`).
    pub corner_radius: String,
    /// Optional subtle ambient background glow + translucent chrome.
    pub ambient_background: bool,
    /// Accessibility high-contrast boost over the active theme.
    pub high_contrast: bool,
    /// Interface language code (`en` / `es`).
    pub language: String,
    /// First-run onboarding completion flag.
    pub onboarding_complete: bool,
    /// Opt-in localhost HTTP API (disabled by default).
    pub api_enabled: bool,
    pub api_port: u16,
    /// Bearer token for the local API (never exported in profiles/backups).
    pub api_token: Option<String>,
    /// Periodic background update checks.
    pub auto_check_updates: bool,
    /// Disk cap for `<data_dir>/cache/images` in MiB (0 = uncapped).
    pub image_cache_cap_mb: u64,
    /// Retention window for app-managed log files in days.
    pub log_retention_days: u32,
    /// Steam Deck / kiosk presentation mode.
    pub kiosk_mode: bool,
    /// Saved custom theme profiles (community theme packs).
    pub theme_profiles: Vec<ThemeProfile>,
    /// Name of the active custom theme profile, when any.
    pub active_theme_profile: Option<String>,
    /// Custom token color overrides layered over the active preset.
    pub custom_background_hex: Option<u32>,
    pub custom_surface_hex: Option<u32>,
    pub custom_foreground_hex: Option<u32>,
    /// Update version the user chose to be reminded about later.
    pub snoozed_update_version: Option<String>,
    /// Last successful background update check (RFC 3339).
    pub last_update_check: Option<String>,
}

/// Default local API port.
pub const DEFAULT_API_PORT: u16 = 47123;

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            theme_preset: DEFAULT_THEME_PRESET.to_owned(),
            accent_hex: None,
            adapt_artwork: true,
            reduce_motion: false,
            ui_scale: UI_SCALE_DEFAULT,
            ui_scale_defaulted: false,
            poster_scale: POSTER_SCALE_DEFAULT,
            library_view_mode: "grid".to_owned(),
            sidebar_collapsed: false,
            discord_browse_rpc: false,
            discord_browsing_defaulted: false,
            close_to_tray: false,
            start_with_os: false,
            verbose_logs: false,
            update_channel: "beta".to_owned(),
            ask_launch_games: Vec::new(),
            library_sort: "title".to_owned(),
            library_sort_asc: true,
            library_filter: "all".to_owned(),
            library_query: LibraryQuery::default(),
            library_search_scope: "all".to_owned(),
            library_search_recents: Vec::new(),
            library_saved_filters: Vec::new(),
            pinned_games: Vec::new(),
            library_banner_density: "normal".to_owned(),
            library_banner_badges: true,
            library_banner_art: "header".to_owned(),
            library_banner_hover: "lift".to_owned(),
            transfer_global_speed_limit_kbps: 0,
            transfer_speed_limits: BTreeMap::new(),
            transfer_priority: Vec::new(),
            identity_profiles: Vec::new(),
            active_identity_profile: None,
            processor_presets: Vec::new(),
            discord_uploaded_assets: Vec::new(),
            discord_external_art: Vec::new(),
            discord_presence_profiles: Vec::new(),
            active_presence_profile: None,
            sidebar_order: Vec::new(),
            sidebar_hidden: Vec::new(),
            compact_mode: false,
            corner_radius: "default".to_owned(),
            ambient_background: false,
            high_contrast: false,
            language: "en".to_owned(),
            onboarding_complete: false,
            api_enabled: false,
            api_port: DEFAULT_API_PORT,
            api_token: None,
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
        }
    }
}

impl UiPrefs {
    /// Resolve `theme_preset` to a [`LapisThemePreset`], defaulting to [`LapisThemePreset::LapisOled`].
    pub fn preset(&self) -> LapisThemePreset {
        match self.theme_preset.as_str() {
            "lapis-oled" => LapisThemePreset::LapisOled,
            "lapis-navy" => LapisThemePreset::LapisNavy,
            "tokyo-night" => LapisThemePreset::TokyoNight,
            "catppuccin" => LapisThemePreset::Catppuccin,
            "lapis-light" => LapisThemePreset::LapisLight,
            "lapis-high-contrast" => LapisThemePreset::LapisHighContrast,
            _ => LapisThemePreset::LapisOled,
        }
    }

    /// Update `theme_preset` from a [`LapisThemePreset`].
    pub fn set_preset(&mut self, preset: LapisThemePreset) {
        self.theme_preset = match preset {
            LapisThemePreset::LapisOled => "lapis-oled",
            LapisThemePreset::LapisNavy => "lapis-navy",
            LapisThemePreset::TokyoNight => "tokyo-night",
            LapisThemePreset::Catppuccin => "catppuccin",
            LapisThemePreset::LapisLight => "lapis-light",
            LapisThemePreset::LapisHighContrast => "lapis-high-contrast",
        }
        .to_owned();
    }

    /// Resolve the persisted corner radius density preset.
    pub fn radius_preset(&self) -> CornerRadiusPreset {
        CornerRadiusPreset::from_pref(&self.corner_radius)
    }
}

/// Keeps `scale` within the limits, falling back to the default for non-finite values.
pub fn clamp_ui_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(UI_SCALE_MIN, UI_SCALE_MAX)
    } else {
        UI_SCALE_DEFAULT
    }
}

/// Clamp `scale` to `0.65..=1.60`, falling back to `1.0` for non-finite values.
pub fn clamp_poster_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(POSTER_SCALE_MIN, POSTER_SCALE_MAX)
    } else {
        POSTER_SCALE_DEFAULT
    }
}

/// Return the platform-specific path to `ui-prefs.json`.
///
/// Debug builds follow `LAPIS_DATA_DIR` exactly like the engine data folder; release builds
/// ignore it (the engine refuses to open with the variable set anyway).
pub fn prefs_path() -> Option<PathBuf> {
    if let Some(dir) = PORTABLE_DIR.get() {
        return Some(dir.join(PREFS_FILE_NAME));
    }
    if cfg!(debug_assertions)
        && let Some(dir) = std::env::var_os("LAPIS_DATA_DIR").filter(|v| !v.is_empty())
    {
        return Some(PathBuf::from(dir).join(PREFS_FILE_NAME));
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty())?;
        Some(PathBuf::from(base).join(APP_DIR_NAME).join(PREFS_FILE_NAME))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(xdg).join(APP_DIR_NAME).join(PREFS_FILE_NAME));
        }
        let home = std::env::var_os("HOME").filter(|v| !v.is_empty())?;
        Some(
            PathBuf::from(home)
                .join(".config")
                .join(APP_DIR_NAME)
                .join(PREFS_FILE_NAME),
        )
    }
}

/// Load preferences from `path`, returning [`UiPrefs::default()`] if missing or corrupt.
///
/// A corrupt file is kept beside it as `.bad`, so that the next save cannot destroy it.
pub fn load_prefs(path: &Path) -> UiPrefs {
    let Ok(bytes) = std::fs::read(path) else {
        return UiPrefs::default();
    };
    let Ok(mut prefs) = serde_json::from_slice::<UiPrefs>(&bytes) else {
        let _ = std::fs::copy(path, path.with_extension("bad"));
        return UiPrefs::default();
    };
    // Older builds stored 1.0 as the implicit default; upgrade that untouched value to 125%.
    if !prefs.ui_scale_defaulted {
        if (prefs.ui_scale - 1.0).abs() < 0.001 {
            prefs.ui_scale = UI_SCALE_DEFAULT;
        }
        prefs.ui_scale_defaulted = true;
    }
    prefs.ui_scale = clamp_ui_scale(prefs.ui_scale);
    prefs.poster_scale = clamp_poster_scale(prefs.poster_scale);
    prefs
}

/// Save preferences to `path`, keeping keys this version does not know, and moved into place
/// whole so that a crash cannot leave half a file.
pub fn save_prefs(path: &Path, prefs: &UiPrefs) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let invalid = |err| std::io::Error::new(std::io::ErrorKind::InvalidData, err);
    let mut normalized = prefs.clone();
    normalized.ui_scale = clamp_ui_scale(normalized.ui_scale);
    normalized.poster_scale = clamp_poster_scale(normalized.poster_scale);
    let mut whole = std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Map<_, _>>(&bytes).ok())
        .unwrap_or_default();
    if let serde_json::Value::Object(known) = serde_json::to_value(&normalized).map_err(invalid)? {
        whole.extend(known);
    }
    let json = serde_json::to_string_pretty(&whole).map_err(invalid)?;
    let aside = path.with_extension("tmp");
    std::fs::write(&aside, json)?;
    std::fs::rename(&aside, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!("lapis-prefs-test-{}-{label}", std::process::id()))
    }

    #[test]
    fn round_trip_save_and_load() -> std::io::Result<()> {
        let dir = test_dir("round-trip");
        let path = dir.join("nested").join(PREFS_FILE_NAME);
        let _ = std::fs::remove_dir_all(&dir);

        let mut prefs = UiPrefs::default();
        prefs.set_preset(LapisThemePreset::TokyoNight);
        prefs.accent_hex = Some(0x3B82F6);
        prefs.adapt_artwork = false;
        prefs.ui_scale = 1.15;
        prefs.ui_scale_defaulted = true;
        prefs.poster_scale = 1.35;
        prefs.library_view_mode = "steam".to_owned();
        prefs.sidebar_collapsed = true;
        prefs.library_sort = "rating".to_owned();
        prefs.library_sort_asc = false;
        prefs.library_filter = "favorites".to_owned();
        prefs.library_search_scope = "developer".to_owned();
        prefs.library_search_recents = vec!["hades".to_owned()];
        prefs.library_banner_density = "tall".to_owned();
        prefs.library_banner_badges = false;
        prefs.library_banner_art = "hero".to_owned();
        prefs.library_banner_hover = "expand".to_owned();
        let mut saved = SavedLibraryFilter::new("Indie RPGs");
        saved.filter = crate::logic::filter::LibraryFilter::Favorites;
        saved.query.genres.push("RPG".to_owned());
        prefs.library_saved_filters.push(saved);
        prefs
            .pinned_games
            .push(uuid::Uuid::from_u128(9).to_string());
        prefs.transfer_global_speed_limit_kbps = 5120;
        prefs.transfer_speed_limits.insert("job-1".to_owned(), 1024);
        prefs.transfer_priority.push("job-2".to_owned());
        let sample_identity = lapis_launcher_core::Identity {
            account_name: "Player".to_owned(),
            steam_id64: "76561198000000001".to_owned(),
            language: "english".to_owned(),
            generated: false,
        };
        prefs
            .identity_profiles
            .push(IdentityProfile::from_identity("Main", &sample_identity));
        prefs.active_identity_profile = Some("Main".to_owned());
        prefs.processor_presets.push(ProcessorPreset {
            name: "Custom".to_owned(),
            args: "{input}".to_owned(),
            output_pattern: "{exeName}".to_owned(),
            timeout_sec: 60,
        });
        prefs.discord_uploaded_assets.push("lapis".to_owned());
        prefs.discord_external_art.push(ExternalArt {
            name: "Banner".to_owned(),
            url: "https://cdn.example.com/banner.png".to_owned(),
        });
        prefs.discord_presence_profiles.push(PresenceProfile::new(
            "Standard",
            crate::logic::discord_config::DiscordForm::default(),
        ));
        prefs.active_presence_profile = Some("Standard".to_owned());
        prefs.sidebar_order = vec!["library".to_owned(), "home".to_owned()];
        prefs.sidebar_hidden = vec!["stats".to_owned()];
        prefs.compact_mode = true;
        prefs.corner_radius = "rounded".to_owned();
        prefs.ambient_background = true;
        prefs.high_contrast = true;
        prefs.language = "es".to_owned();
        prefs.onboarding_complete = true;

        save_prefs(&path, &prefs)?;
        let loaded = load_prefs(&path);
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(loaded, prefs);
        assert_eq!(loaded.preset(), LapisThemePreset::TokyoNight);
        Ok(())
    }

    #[test]
    fn missing_and_corrupt_files_return_default() -> std::io::Result<()> {
        let dir = test_dir("missing-corrupt");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;

        let missing = dir.join("does-not-exist.json");
        assert_eq!(load_prefs(&missing), UiPrefs::default());

        let corrupt = dir.join("corrupt.json");
        std::fs::write(&corrupt, b"{ not valid json")?;
        assert_eq!(load_prefs(&corrupt), UiPrefs::default());

        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn ui_scale_is_clamped_on_load_and_save() -> std::io::Result<()> {
        let dir = test_dir("clamp");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;

        let low_path = dir.join("low.json");
        std::fs::write(&low_path, r#"{"ui_scale": 0.25}"#)?;
        assert_eq!(load_prefs(&low_path).ui_scale, UI_SCALE_MIN);

        let high_path = dir.join("high.json");
        let prefs = UiPrefs {
            ui_scale: 3.0,
            ..UiPrefs::default()
        };
        save_prefs(&high_path, &prefs)?;
        assert_eq!(load_prefs(&high_path).ui_scale, UI_SCALE_MAX);
        assert_eq!(clamp_ui_scale(f32::NAN), UI_SCALE_DEFAULT);

        let poster_path = dir.join("poster.json");
        std::fs::write(&poster_path, r#"{"poster_scale": 0.1}"#)?;
        assert_eq!(load_prefs(&poster_path).poster_scale, POSTER_SCALE_MIN);
        let poster_high = UiPrefs {
            poster_scale: 9.0,
            ..UiPrefs::default()
        };
        save_prefs(&poster_path, &poster_high)?;
        assert_eq!(load_prefs(&poster_path).poster_scale, POSTER_SCALE_MAX);
        assert_eq!(clamp_poster_scale(f32::NAN), POSTER_SCALE_DEFAULT);

        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn legacy_default_ui_scale_migrates_to_125() -> std::io::Result<()> {
        let dir = test_dir("scale-migrate");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let legacy = dir.join("legacy.json");
        std::fs::write(&legacy, r#"{"ui_scale": 1.0}"#)?;
        let migrated = load_prefs(&legacy);
        assert_eq!(migrated.ui_scale, UI_SCALE_DEFAULT);
        assert!(migrated.ui_scale_defaulted);
        // Explicitly saved 100% after migration is preserved.
        let explicit = dir.join("explicit.json");
        std::fs::write(
            &explicit,
            r#"{"ui_scale": 1.0, "ui_scale_defaulted": true}"#,
        )?;
        assert_eq!(load_prefs(&explicit).ui_scale, 1.0);
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn preset_mapping_covers_all_variants() {
        let mut prefs = UiPrefs::default();
        assert_eq!(prefs.preset(), LapisThemePreset::LapisOled);
        for &preset in LapisThemePreset::ALL {
            prefs.set_preset(preset);
            assert_eq!(prefs.preset(), preset);
        }
        prefs.theme_preset = "unknown-theme".to_owned();
        assert_eq!(prefs.preset(), LapisThemePreset::LapisOled);
    }
}
