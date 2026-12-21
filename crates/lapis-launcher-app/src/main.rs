//! Lapis Launcher binary entry point (GPUI + `gpui-component` + `lapis-launcher-core`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

extern crate gpui_kit as gpui;

mod anim;
mod api_host;
mod assets;
mod cli;
mod diagnostics;
mod diagnostics_export;
mod discord_diag;
mod i18n;
mod identity_profiles;
mod image_cache;
mod maintenance;
mod prefs;
mod processor_presets;
mod profile_transfer;
mod routes;
mod runtime;
mod sidebar;
mod startup;
mod state;
mod state_power;
mod theme;
mod theme_profile;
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
    CloseOverlay, FocusLibrarySearch, GoHome, GoLibrary, NavDown, NavLeft, NavRight, NavUp,
    OpenCommandPalette, OpenSelected, OpenSettings, ToggleFavoriteSelected, ToggleKiosk,
    TogglePlaySelected, ZoomIn, ZoomOut, ZoomReset,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cli_command = match cli::parse_command(&args) {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(2);
        }
    };
    if let Some(cmd) = &cli_command {
        match cmd {
            cli::CliCommand::Help => {
                print!("{}", cli::USAGE);
                return;
            }
            cli::CliCommand::Version => {
                println!("lapis-launcher {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            _ => {}
        }
    }
    let kiosk_flag = args.iter().any(|a| a == "--kiosk");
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

    // The launcher's async work is mostly I/O (HTTP, metadata, file probes) and heavy transfer
    // work runs in sidecar processes, so two runtime workers keep thread/RSS overhead low.
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(16)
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
    if let Some(cmd) = cli_command {
        let code = rt.block_on(cli::run_command(cmd, backend));
        std::process::exit(code);
    }
    let panic_log_dir = backend
        .data_dir()
        .map(|dir| maintenance::crash_logs_dir(&dir))
        .or_else(|| Some(std::env::temp_dir().join("lapis-launcher-logs")));
    diagnostics_export::install_panic_hook(panic_log_dir);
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
    let initial_kiosk = kiosk_flag || initial_prefs.kiosk_mode;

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
            theme::set_custom_tokens(
                cx,
                initial_prefs.custom_background_hex,
                initial_prefs.custom_surface_hex,
                initial_prefs.custom_foreground_hex,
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
                KeyBinding::new("f11", ToggleKiosk, None),
                KeyBinding::new("alt-1", GoHome, None),
                KeyBinding::new("alt-2", GoLibrary, None),
                KeyBinding::new("ctrl-comma", OpenSettings, None),
                KeyBinding::new("cmd-comma", OpenSettings, None),
            ]);

            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let window_bounds = if initial_kiosk {
                WindowBounds::Fullscreen(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            };
            let options = WindowOptions {
                window_bounds: Some(window_bounds),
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
                    if kiosk_flag {
                        s.kiosk_mode = true;
                    }
                    s
                });
                state.update(cx, |s, cx| s.start(cx));
                cx.new(|cx| ShellView::new(state, window, cx))
            })
            .detach_and_log_err(cx);
        });

    rt.block_on(shutdown_backend.shutdown());
}
