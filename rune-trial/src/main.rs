//! Rune trial of the Lapis Launcher: a design that takes its colours from each game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod areas;
mod art;
mod backup;
mod carousel;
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
        Key::Function(11) => tx.toggle_full_screen(),
        Key::Command('k') => shell::open_palette(s, tx),
        Key::Escape if s.dialog.is_some() => s.close_dialog(),
        Key::Escape if s.palette_open => s.palette_open = false,
        Key::Escape if matches!(s.page, Page::Game(_)) => s.back(),
        Key::Escape if s.full_screen => tx.set_full_screen(false),
        _ => return false,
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
    let own = std::env::var_os("LAPIS_TRIAL_MOCK").is_none()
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
    let spec = AppSpec::<State> {
        setup: Some(state::start),
        poll: Some(state::poll),
        on_key: Some(on_key),
        min_size: Some((1000.0, 660.0)),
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
                s.go(Page::Stats);
            }),
            ("extensions", |s| {
                loaded(s);
                s.go(Page::Extensions);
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
            ("add", |s| {
                loaded(s);
                s.visit(Page::Add);
                settle(s);
            }),
            ("transfers", |s| {
                loaded(s);
                s.visit(Page::Transfers);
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
    let prefs = prefs::Prefs::load();
    let mut app = App::new(spec)
        .titlebar(Titlebar::new(shell::BAR_H))
        .on_window_geometry(|s, geometry, _| {
            s.full_screen = geometry.full_screen;
            false
        })
        // The engine finishes its writes before the process ends.
        .on_quit_cleanup(std::time::Duration::from_secs(10), |s, done, _| {
            hud::hide();
            if let Some(engine) = &s.live.engine {
                engine.close(done);
            }
        });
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
