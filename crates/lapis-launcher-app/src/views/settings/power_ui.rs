//! Input entities and transient state for Phase 11 settings cards (backup, API, theme editor).

use chrono::Utc;
use gpui::{AppContext, Context, Entity, Window};
use gpui_kit::component::input::InputState;

use crate::maintenance::AppStorageStats;
use crate::state::LauncherState;

/// Inputs and busy flags shared by the power-user settings cards.
pub struct PowerUi {
    pub backup_path_input: Entity<InputState>,
    pub import_path_input: Entity<InputState>,
    pub include_identity: bool,
    pub api_port_input: Entity<InputState>,
    pub theme_name_input: Entity<InputState>,
    pub theme_bg_input: Entity<InputState>,
    pub theme_surface_input: Entity<InputState>,
    pub theme_fg_input: Entity<InputState>,
    pub theme_import_input: Entity<InputState>,
    pub theme_export_input: Entity<InputState>,
    pub app_storage: Option<AppStorageStats>,
    pub busy_maintenance: bool,
    pub profile_feedback: Option<(bool, String)>,
}

fn input<T>(
    window: &mut Window,
    cx: &mut Context<T>,
    placeholder: &str,
    value: &str,
) -> Entity<InputState> {
    let placeholder = placeholder.to_owned();
    let value = value.to_owned();
    cx.new(|cx| {
        let mut state = InputState::new(window, cx);
        state.set_placeholder(placeholder, window, cx);
        if !value.is_empty() {
            state.set_value(value, window, cx);
        }
        state
    })
}

impl PowerUi {
    /// Builds the inputs with sensible defaults anchored at the launcher data folder.
    pub fn new<T>(state: &Entity<LauncherState>, window: &mut Window, cx: &mut Context<T>) -> Self {
        let data_dir = state.read(cx).backend.data_dir();
        let dir_text = data_dir
            .as_ref()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default();
        let join = |name: &str| {
            if dir_text.is_empty() {
                name.to_owned()
            } else {
                format!("{dir_text}{}{name}", std::path::MAIN_SEPARATOR)
            }
        };
        let api_port = state.read(cx).api_port.to_string();
        let bg = state
            .read(cx)
            .custom_background_hex
            .map(crate::theme_profile::format_hex_color)
            .unwrap_or_default();
        let surface = state
            .read(cx)
            .custom_surface_hex
            .map(crate::theme_profile::format_hex_color)
            .unwrap_or_default();
        let fg = state
            .read(cx)
            .custom_foreground_hex
            .map(crate::theme_profile::format_hex_color)
            .unwrap_or_default();
        let profile = crate::profile_transfer::default_profile_file_name(Utc::now());
        Self {
            backup_path_input: input(window, cx, "Backup file path…", &join(&profile)),
            import_path_input: input(
                window,
                cx,
                "Path to a profile/backup .json…",
                &join("lapis-profile.json"),
            ),
            include_identity: false,
            api_port_input: input(window, cx, "Local port (1024-65535)", &api_port),
            theme_name_input: input(window, cx, "Profile name, e.g. My Pack", "Custom Theme"),
            theme_bg_input: input(window, cx, "#rrggbb background", &bg),
            theme_surface_input: input(window, cx, "#rrggbb surface", &surface),
            theme_fg_input: input(window, cx, "#rrggbb foreground", &fg),
            theme_import_input: input(
                window,
                cx,
                "Theme pack .json path…",
                &join("lapis-theme-pack.json"),
            ),
            theme_export_input: input(window, cx, "Export path…", &join("lapis-theme-pack.json")),
            app_storage: None,
            busy_maintenance: false,
            profile_feedback: None,
        }
    }
}
