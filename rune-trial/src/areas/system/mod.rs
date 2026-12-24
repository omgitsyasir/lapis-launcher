//! The app itself: looks, storage, start-up, local API, diagnostics and updates.

mod api;
mod installing;
pub mod journal;
mod keys;
mod looks;
mod machine;
mod rail;
mod storage;
mod themes;
mod transfer;
mod update_view;
pub mod updates;

use std::path::PathBuf;

use lapis_engine::EngineEvent;
use rune::{El, Tx, row};

use super::Section;
use crate::logic::prefs::UiPrefs;
use crate::state::State;
use crate::views::controls::toggle;

pub use keys::on_key;
pub use machine::set_kiosk;
pub use rail::rail;
pub use update_view::dialog as update_dialog;

#[derive(Default)]
pub struct Store {
    pub updates: updates::Updates,
    pub journal: journal::Journal,
    storage: storage::Storage,
    api: api::Api,
    /// Whether Windows really starts Lapis, as last read from its registry.
    starts: Option<bool>,
    /// Full screen without the top bar and the rail.
    pub kiosk: bool,
    /// The window's size before any zoom.
    pub window: Option<(f32, f32)>,
    /// Asks the next frame to end the app.
    pub quit: bool,
    /// What to start once the engine has closed.
    pub after: Option<PathBuf>,
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    journal::hear(s, event);
    if matches!(event, EngineEvent::Resync) {
        storage::measure(s, false);
    }
}

pub fn enter(s: &mut State, section: Section) {
    match section {
        Section::Storage => storage::measure(s, false),
        Section::System => machine::enter(s),
        _ => {}
    }
}

/// The engine opened: starts what needs one.
pub fn opened(s: &mut State) {
    api::resume(s);
    if !s.prefs.frozen && !crate::mode::mocked() {
        storage::upkeep(s);
    }
}

/// Takes up settings that were just loaded or imported.
pub fn adopt(s: &mut State) {
    s.areas.system.kiosk = s.ui.kiosk_mode || crate::mode::now().kiosk;
    wear(s);
}

/// Puts on the colours, corners and language the settings ask for.
pub fn wear(s: &State) {
    crate::theme::wear(crate::theme::Look::chosen(&s.ui));
    crate::logic::i18n::set_language(crate::logic::i18n::Lang::from_pref(&s.ui.language));
}

/// Takes note of the window's size, in points. Whether everything is drawn in another size now.
pub fn resized(s: &mut State, pixels: (u32, u32), scale: f64) -> bool {
    // A minimised window has no size.
    if pixels.0 == 0 || pixels.1 == 0 || scale <= 0.0 {
        return false;
    }
    let points = |n: u32| (f64::from(n) / scale) as f32;
    let before = crate::theme::zoom(&s.ui, s.areas.system.window);
    s.areas.system.window = Some((points(pixels.0), points(pixels.1)));
    before != crate::theme::zoom(&s.ui, s.areas.system.window)
}

/// Every frame's turn: whether the app should end, and whether to look for updates.
pub fn tick(s: &mut State, now: f64, tx: &mut Tx) {
    if std::mem::take(&mut s.areas.system.quit) {
        tx.quit();
    }
    updates::tick(s, now, tx);
}

/// A switch for one of the shared settings.
fn ui_toggle(key: &'static str, title: &str, note: &str, on: bool, flip: fn(&mut UiPrefs)) -> El {
    toggle(key, title, note, on, move |s| {
        flip(&mut s.ui);
        s.save_ui();
    })
}

/// A line of buttons that breaks when there is no room.
fn wrap() -> El {
    row().w_full().flex_wrap().gap(10.0)
}

pub fn appearance(s: &State, _: f32) -> El {
    looks::view(s)
}

pub fn storage(s: &State, _: f32) -> El {
    storage::view(s)
}

pub fn system(s: &State, _: f32) -> El {
    machine::view(s)
}

pub fn about(s: &State, _: f32) -> El {
    update_view::about(s)
}

/// Opens every fold and shows the API as if it ran, for a headless render.
pub fn unfold(s: &mut State) {
    for key in ["themes", "rail", "shortcuts", "installers"] {
        s.form.unfolded.insert(format!("system.{key}"));
    }
    s.ui.api_enabled = true;
    s.ui.theme_profiles = vec![crate::logic::theme_profile::ThemeProfile::default()];
    // `LAPIS_TRIAL_TAB=System` renders that part.
    let tab = std::env::var("LAPIS_TRIAL_TAB").unwrap_or_default();
    if let Some((part, _)) = Section::ALL.iter().find(|(_, name)| *name == tab) {
        part.enter(s);
    }
}

/// States a headless render of the library picks with `LAPIS_TRIAL_TAB`.
pub fn pose(s: &mut State) {
    use crate::logic::routes::DrawerTab;
    match std::env::var("LAPIS_TRIAL_TAB").as_deref() {
        Ok("offline") => s.live.closed = Some(crate::engine::HELD.into()),
        Ok("activity") => crate::areas::library::log::open(s, DrawerTab::Transfers),
        Ok("log") => crate::areas::library::log::open(s, DrawerTab::Logs),
        Ok("light") => {
            let light = crate::logic::theme::LapisThemePreset::LapisLight;
            s.ui.set_preset(light);
            wear(s);
        }
        _ => {}
    }
}

/// The dialog of an invented update, for a headless render.
pub fn sample_update(s: &mut State) {
    updates::sample(s);
    s.show(update_dialog);
}
