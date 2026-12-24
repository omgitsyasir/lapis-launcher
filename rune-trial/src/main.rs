//! The Lapis Launcher: a design that takes its colours from each game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod areas;
mod art;
mod backup;
mod carousel;
mod command;
mod data;
mod engine;
mod extensions;
mod form;
mod hud;
mod icons;
mod installed;
mod live;
mod logic;
mod media;
mod meta;
mod mock;
mod mode;
mod own_layer;
mod prefs;
mod records;
mod state;
mod steam;
mod store;
mod system;
mod theme;
mod tray;
mod views;

use rune::{App, AppSpec, Key, KeyEvent, Titlebar, Tx};
use state::{Page, State};
use views::shell;

const APP_ID: &str = "dev.lapis.rune-trial";
/// How long the engine may take to finish its writes when Lapis ends.
const CLOSING: std::time::Duration = std::time::Duration::from_secs(20);
const HEADLESS: &[&str] = &[
    "--snap",
    "--tree",
    "--script",
    "--strip",
    "--frames",
    "--list-scenes",
];

fn on_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
        Key::Function(11) if s.areas.system.kiosk => areas::system::set_kiosk(s, false, tx),
        Key::Function(11) => tx.toggle_full_screen(),
        Key::Command('k') => shell::open_palette(s, tx),
        Key::Escape if s.dialog.is_some() => s.close_dialog(),
        Key::Escape if s.palette_open => s.palette_open = false,
        Key::Escape if s.areas.library.log.open.is_some() => s.areas.library.log.open = None,
        Key::Escape if matches!(s.page, Page::Game(_)) => s.back(),
        Key::Escape if s.full_screen => tx.set_full_screen(false),
        _ => return areas::library::keys::key(s, event, tx) || areas::system::on_key(s, event, tx),
    }
    true
}

/// Headless scenes need the data before they can pick a page.
fn loaded(s: &mut State) {
    s.gem = art::gem();
    // A turning slideshow would keep a snapshot from ever settling.
    s.prefs.carousel = false;
    s.prefs.frozen = true;
    state::apply(s, data::load());
    s.load_ui();
    // `LAPIS_TRIAL_ENGINE=1` renders pages with an engine behind them: the mock one, or a real
    // one on the copy of the library that `LAPIS_DATA_DIR` names. Never on the player's own.
    let own = !mode::mocked()
        && (std::env::var_os("LAPIS_DATA_DIR").is_none() || !cfg!(debug_assertions));
    if std::env::var_os("LAPIS_TRIAL_ENGINE").is_some() && !own {
        s.live.engine = engine::Engine::start(std::sync::Arc::new(|| {})).ok();
        settle(s);
    }
}

/// Gives the engine a moment to answer before a headless scene is drawn.
fn settle(s: &mut State) {
    if s.live.engine.is_none() {
        return;
    }
    let mut quiet = 0;
    for _ in 0..200 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        quiet = if s.take_news() { 0 } else { quiet + 1 };
        if quiet > 40 {
            break;
        }
    }
}

/// The game a headless scene is about.
fn chosen(s: &State) -> usize {
    let at = std::env::var("LAPIS_TRIAL_GAME")
        .ok()
        .and_then(|v| v.parse().ok());
    at.unwrap_or(0).min(s.games.len().saturating_sub(1))
}

/// Headless renders must not claim the instance, open the engine or put an icon in the tray.
pub fn headless() -> bool {
    std::env::args().any(|a| HEADLESS.contains(&a.as_str()))
}

fn main() {
    if let Some(code) = command::run() {
        std::process::exit(code);
    }
    let spec = AppSpec::<State> {
        setup: Some(state::start),
        poll: Some(state::poll),
        on_key: Some(on_key),
        min_size: Some(theme::MIN_SIZE),
        scenes: &[
            ("home", |s| {
                loaded(s);
                // `LAPIS_TRIAL_GAME=3` features another game.
                s.focus = chosen(s);
            }),
            ("library", |s| {
                loaded(s);
                s.go(Page::Library);
            }),
            ("discover", |s| {
                loaded(s);
                s.go(Page::Discover);
            }),
            ("stats", |s| {
                loaded(s);
                s.visit(Page::Stats);
                settle(s);
            }),
            ("extensions", |s| {
                loaded(s);
                s.visit(Page::Extensions);
                settle(s);
                areas::get::pose(s);
                settle(s);
            }),
            ("settings", |s| {
                loaded(s);
                s.go(Page::Settings);
                // `LAPIS_TRIAL_TAB=Discord` renders that part.
                let tab = std::env::var("LAPIS_TRIAL_TAB").unwrap_or_default();
                let mut parts = areas::Section::ALL.iter();
                if let Some((part, _)) = parts.find(|(_, name)| *name == tab) {
                    part.enter(s);
                    settle(s);
                }
            }),
            // The settings with every fold open, the update dialog, and the notifications.
            ("unfolded", |s| {
                loaded(s);
                areas::system::unfold(s);
                s.go(Page::Settings);
                settle(s);
            }),
            ("update", |s| {
                loaded(s);
                areas::system::sample_update(s);
            }),
            ("notifications", |s| {
                loaded(s);
                s.toast("Settings saved", "They are in your documents");
                s.toast_bad("The local API did not start", "Port 47123 is taken");
                areas::system::journal::open(s);
            }),
            ("add", |s| {
                loaded(s);
                s.visit(Page::Add);
                settle(s);
                areas::get::pose(s);
                settle(s);
            }),
            ("transfers", |s| {
                loaded(s);
                s.visit(Page::Transfers);
                settle(s);
                areas::get::pose(s);
                settle(s);
            }),
            ("saves", |s| {
                loaded(s);
                s.visit(Page::Saves);
                settle(s);
            }),
            ("install", |s| {
                loaded(s);
                s.focus = chosen(s);
                s.sample_install();
            }),
            ("game", |s| {
                loaded(s);
                s.open(chosen(s), "none");
                s.read_records();
                // `LAPIS_TRIAL_TAB=achievements` or `activity` renders that tab.
                let tab = std::env::var("LAPIS_TRIAL_TAB").unwrap_or_default();
                let at = chosen(s);
                match tab.as_str() {
                    "achievements" => s.show_tab(at, state::Tab::Achievements),
                    "activity" => s.show_tab(at, state::Tab::Activity),
                    "saves" => s.show_tab(at, state::Tab::Saves),
                    "launch" => s.show_tab(at, state::Tab::Launch),
                    "discord" => s.show_tab(at, state::Tab::Discord),
                    "media" => s.show_tab(at, state::Tab::Media),
                    "lightbox" => {
                        s.show_tab(at, state::Tab::Media);
                        areas::edit::lightbox::open(s, 0);
                    }
                    // `LAPIS_TRIAL_TAB=edit-artwork` renders that part.
                    tab if tab.starts_with("edit") => {
                        let part = tab.trim_start_matches("edit").trim_start_matches('-');
                        areas::edit::go(s, at, areas::edit::part_named(part));
                    }
                    _ => {}
                }
                settle(s);
            }),
        ],
        ..AppSpec::new("Lapis", (1390.0, 870.0), State::default, shell::view)
    };
    let headless = headless();
    // A second copy for testing: `LAPIS_TRIAL_INSTANCE=b` gets an identity of its own.
    let id = match std::env::var("LAPIS_TRIAL_INSTANCE") {
        Ok(name) => format!("{APP_ID}.{name}"),
        Err(_) => APP_ID.into(),
    };
    if !headless && !rune::single_instance(&id) {
        return;
    }
    if !headless {
        command::catch_crashes();
    }
    let prefs = prefs::Prefs::load();
    let settings = logic::prefs::prefs_path().filter(|_| !mode::mocked());
    let kiosk = mode::now().kiosk
        || settings.is_some_and(|path| logic::prefs::load_prefs(&path).kiosk_mode);
    let mut app = App::new(spec)
        .titlebar(Titlebar::new(shell::BAR_H))
        .on_window_geometry(|s, geometry, _| {
            s.full_screen = geometry.full_screen;
            areas::system::resized(s, geometry.physical_size, geometry.scale_factor)
        })
        .on_close(|s, tx| {
            areas::discord::window_closed(s, tx);
            // The tray was turned off since the start, so closing means leaving.
            if !s.prefs.to_tray {
                tx.quit();
            }
        })
        .on_visibility(areas::discord::window_seen)
        // The engine finishes its writes before the process ends.
        .on_quit_cleanup(CLOSING, |s, done, _| {
            hud::hide();
            let after = s.areas.system.after.take();
            match (&s.live.engine, after) {
                (Some(engine), after) => engine.close(done, after),
                (None, Some(program)) => engine::leave_running(&program),
                (None, None) => {}
            }
        });
    if kiosk && !headless {
        app = app.full_screen(true);
    }
    if !headless {
        areas::discord::watch_window(app.handle());
    }
    if prefs.low_power && !headless {
        app = app.cpu_first(rune::CpuFirst::Only);
    }
    let tray = if headless || !prefs.to_tray {
        None
    } else {
        tray::install(app.handle())
    };
    // With a tray, closing the window hides Lapis there; without one it quits.
    match tray {
        Some(_) => app.keep_running().release_gpu_when_closed().run(),
        None => app.run(),
    }
}
