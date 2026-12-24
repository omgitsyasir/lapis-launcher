//! What the launcher manages, one module per area. Each keeps its own state in `Areas` and
//! draws its own pages, tabs and settings.

pub mod discord;
pub mod edit;
pub mod get;
pub mod launch;
pub mod library;
pub mod sync;
pub mod system;

use lapis_engine::EngineEvent;
use rune::El;

use crate::state::State;

#[derive(Default)]
pub struct Areas {
    pub discord: discord::Store,
    pub edit: edit::Store,
    pub get: get::Store,
    pub launch: launch::Store,
    pub library: library::Store,
    pub sync: sync::Store,
    pub system: system::Store,
}

/// Tells every area what the engine just did.
pub fn hear(s: &mut State, event: &EngineEvent) {
    discord::hear(s, event);
    edit::hear(s, event);
    get::hear(s, event);
    launch::hear(s, event);
    library::hear(s, event);
    sync::hear(s, event);
    system::hear(s, event);
}

/// The parts of Settings, in the order of its list.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Appearance,
    Library,
    Sync,
    Identity,
    Discord,
    Launching,
    Downloads,
    Storage,
    System,
    About,
}

impl Section {
    pub const ALL: [(Section, &'static str); 10] = [
        (Section::Appearance, "Appearance"),
        (Section::Library, "Library"),
        (Section::Sync, "Sync & servers"),
        (Section::Identity, "Steam identity"),
        (Section::Discord, "Discord"),
        (Section::Launching, "Launching"),
        (Section::Downloads, "Downloads"),
        (Section::Storage, "Storage"),
        (Section::System, "System"),
        (Section::About, "Updates & about"),
    ];

    pub fn view(self, s: &State, width: f32) -> El {
        match self {
            Section::Library => library::settings(s, width),
            Section::Sync => sync::settings(s, width),
            Section::Identity => sync::identity(s, width),
            Section::Discord => discord::settings(s, width),
            Section::Launching => launch::settings(s, width),
            Section::Downloads => get::settings(s, width),
            Section::Appearance => system::appearance(s, width),
            Section::Storage => system::storage(s, width),
            Section::System => system::system(s, width),
            Section::About => system::about(s, width),
        }
    }

    /// Called when the section is opened, to ask the engine for what it shows.
    pub fn enter(self, s: &mut State) {
        s.section = self;
        match self {
            Section::Sync | Section::Identity => sync::enter(s),
            Section::Discord => discord::enter(s),
            Section::Launching => launch::enter(s),
            Section::Storage | Section::System | Section::About => system::enter(s, self),
            Section::Appearance | Section::Library | Section::Downloads => {}
        }
    }
}
