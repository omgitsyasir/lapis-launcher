//! Lapis Launcher binary entry point (GPUI + `gpui-component` + `lapis-launcher-core`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

extern crate gpui_kit as gpui;

mod anim;
mod assets;
mod diagnostics;
mod discord_diag;
mod i18n;
mod identity_profiles;
mod image_cache;
mod prefs;
mod processor_presets;
mod routes;
mod runtime;
mod sidebar;
mod state;
mod theme;
mod user_details;
mod views;
mod widgets;

use gpui::{AppContext, Bounds, KeyBinding, TaskExt, WindowBounds, WindowOptions, px, size};
use lapis_launcher_core::{Backend, LiveBackendOptions};

use crate::assets::LapisAssets;
use crate::runtime::{BackendGlobal, TokioHandle};
use crate::state::LauncherState;
use crate::theme::set_theme_full;
use crate::views::ShellView;
use gpui_kit::component::TitleBar;

use crate::views::shell::{
    CloseOverlay, FocusLibrarySearch, NavDown, NavLeft, NavRight, NavUp, OpenCommandPalette,
    OpenSelected, ToggleFavoriteSelected, TogglePlaySelected, ZoomIn, ZoomOut, ZoomReset,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let use_mock = args.iter().any(|a| a == "--mock");
    let use_mock_empty = args.iter().any(|a| a == "--mock-empty");
    let portable = args.iter().any(|a| a == "--portable") && !use_mock && !use_mock_empty;
    let portable_dir = if portable {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|p| p.join("lapis-data")))
    } else {
        None
    };
    if let Some(dir) = &portable_dir {
        prefs::set_portable_dir(dir.clone());
    }

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("Failed to initialize Tokio runtime: {err}");
            return;
        }
    };

    let backend = if use_mock_empty {
        Backend::mock_empty()
    } else if use_mock {
        Backend::mock()
    } else {
        let options = LiveBackendOptions {
            data_dir_override: portable_dir.clone(),
            ..LiveBackendOptions::default()
        };
        rt.block_on(Backend::open_live(options))
    };
    let shutdown_backend = backend.clone();
    let rt_handle = rt.handle().clone();

    let initial_prefs = if use_mock || use_mock_empty {
        prefs::UiPrefs::default()
    } else {
        prefs::prefs_path()
            .map(|p| prefs::load_prefs(&p))
            .unwrap_or_default()
    };
    let initial_preset = initial_prefs.preset();
    let initial_accent = initial_prefs.accent_hex.map(theme::swatch_hsla);
    let initial_radius = initial_prefs.radius_preset();
    let initial_high_contrast = initial_prefs.high_contrast;
    let initial_language = i18n::Lang::from_pref(&initial_prefs.language);

    gpui_kit::application()
        .with_assets(LapisAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            // GPUI follows the OS "Animation effects" toggle by default. Lapis owns motion via
            // its own Appearance → Reduce Motion preference so transitions run even when Windows
            // visual animations are switched off.
            gpui_kit::base::set_reduce_motion_preference(
                if initial_prefs.reduce_motion {
                    gpui_kit::base::ReduceMotionPreference::Reduce
                } else {
                    gpui_kit::base::ReduceMotionPreference::Allow
                },
                cx,
            );
            cx.set_global(TokioHandle(rt_handle.clone()));
            cx.set_global(BackendGlobal(backend.clone()));
            set_theme_full(
                initial_preset,
                initial_accent,
                initial_high_contrast,
                initial_radius,
                cx,
            );
            i18n::set_language(initial_language);

            cx.bind_keys([
                KeyBinding::new("ctrl-k", OpenCommandPalette, None),
                KeyBinding::new("cmd-k", OpenCommandPalette, None),
                KeyBinding::new("ctrl-f", FocusLibrarySearch, None),
                KeyBinding::new("cmd-f", FocusLibrarySearch, None),
                KeyBinding::new("ctrl-=", ZoomIn, None),
                KeyBinding::new("ctrl-+", ZoomIn, None),
                KeyBinding::new("cmd-=", ZoomIn, None),
                KeyBinding::new("ctrl--", ZoomOut, None),
                KeyBinding::new("cmd--", ZoomOut, None),
                KeyBinding::new("ctrl-0", ZoomReset, None),
                KeyBinding::new("cmd-0", ZoomReset, None),
                KeyBinding::new("escape", CloseOverlay, Some("LapisShell")),
                KeyBinding::new("up", NavUp, Some("LapisLibrary")),
                KeyBinding::new("down", NavDown, Some("LapisLibrary")),
                KeyBinding::new("left", NavLeft, Some("LapisLibrary")),
                KeyBinding::new("right", NavRight, Some("LapisLibrary")),
                KeyBinding::new("enter", OpenSelected, Some("LapisLibrary")),
                KeyBinding::new("space", TogglePlaySelected, Some("LapisLibrary")),
                KeyBinding::new("f", ToggleFavoriteSelected, Some("LapisLibrary")),
            ]);

            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(960.0), px(600.0))),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Lapis Launcher".into()),
                    ..TitleBar::title_bar_options()
                }),
                ..TitleBar::window_options()
            };

            let state_backend = backend.clone();
            let startup_prefs = initial_prefs.clone();
            gpui_kit::open_window(options, cx, move |window, cx| {
                let state = cx.new(|cx| {
                    let mut s = LauncherState::new(state_backend, cx);
                    s.apply_loaded_prefs(&startup_prefs);
                    s
                });
                state.update(cx, |s, cx| s.start(cx));
                cx.new(|cx| ShellView::new(state, window, cx))
            })
            .detach_and_log_err(cx);
        });

    rt.block_on(shutdown_backend.shutdown());
}
