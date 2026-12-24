//! App state and the background load.

use std::collections::HashMap;

use lapis_engine::GameEntity;
use rune::{TextEdit, Tx, Waker};

use crate::activity::Activity;
use crate::areas::{Areas, Section};
use crate::carousel::{self, Carousel};
use crate::data::{self, Game};
use crate::engine::Engine;
use crate::extensions::Extension;
use crate::form::{Dialog, Form};
use crate::live::Live;
use crate::logic::prefs::{self as ui_prefs, UiPrefs};
use crate::prefs::Prefs;
use crate::records::{self, Records};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Home,
    Library,
    Discover,
    Stats,
    Extensions,
    Settings,
    /// Adding a game: by search, by folder, or from a server.
    Add,
    Transfers,
    Saves,
    Game(usize),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Overview,
    Achievements,
    Media,
    Activity,
    Saves,
    Launch,
    Discord,
    Edit,
}

#[derive(Default)]
pub struct State {
    pub games: Vec<Game>,
    pub activity: Activity,
    pub extensions: Vec<Extension>,
    /// The open game's achievements and sessions.
    pub records: Records,
    pub gem: rune::Pixels,
    pub page: Page,
    pub history: Vec<Page>,
    pub future: Vec<Page>,
    pub full_screen: bool,
    pub drive: bool,
    pub theatre: crate::media::Theatre,
    /// The game whose colours light the window.
    pub focus: usize,
    /// Which card was opened, so its cover flies into the game page and back.
    pub flight: String,
    pub tab: Tab,
    /// The tag Discover is filtered by.
    pub tag: Option<String>,
    pub query: TextEdit,
    pub prefs: Prefs,
    pub carousel: Carousel,
    pub palette_open: bool,
    pub palette_query: TextEdit,
    pub palette_pick: usize,
    /// Running games, installs and the engine behind them.
    pub live: Live,
    pub error: Option<String>,
    /// The settings the installed launcher keeps in `ui-prefs.json`; save with `save_ui`.
    pub ui: UiPrefs,
    /// Every game as the engine knows it, by record id.
    pub entities: HashMap<String, GameEntity>,
    /// The text of every form field, by its key.
    pub form: Form,
    /// The dialog over the page.
    pub dialog: Option<Dialog>,
    /// Which part of Settings shows.
    pub section: Section,
    pub areas: Areas,
}

impl State {
    pub fn open(&mut self, game: usize, slot: &str) {
        self.flight = slot.into();
        self.go(Page::Game(game));
        self.focus = game;
        self.show_tab(game, Tab::Overview);
    }

    /// Goes to a page and asks the engine for what it shows.
    pub fn visit(&mut self, page: Page) {
        self.go(page);
        match page {
            Page::Add => crate::areas::get::enter_add(self),
            Page::Transfers => crate::areas::get::enter_transfers(self),
            Page::Extensions => crate::areas::get::ext::enter(self),
            Page::Saves => crate::areas::launch::enter_saves(self),
            Page::Settings => self.section.enter(self),
            Page::Stats => crate::areas::library::days::enter(self),
            _ => {}
        }
    }

    pub fn show_tab(&mut self, game: usize, tab: Tab) {
        self.tab = tab;
        self.form.open = None;
        match tab {
            Tab::Overview => crate::areas::launch::enter_overview(self, game),
            Tab::Saves => crate::areas::launch::enter_saves_tab(self, game),
            Tab::Launch => crate::areas::launch::enter_game(self, game),
            Tab::Discord => crate::areas::discord::enter_game(self, game),
            Tab::Edit => crate::areas::edit::enter_game(self, game),
            _ => {}
        }
    }

    pub fn go(&mut self, page: Page) {
        if page != self.page {
            self.history.push(self.page);
            self.future.clear();
            self.page = page;
        }
        self.palette_open = false;
    }

    /// Saves `ui` and wears its theme. A headless render saves nothing.
    pub fn save_ui(&mut self) {
        crate::areas::system::wear(self);
        if self.prefs.frozen || cfg!(test) || crate::mode::mocked() {
            return;
        }
        let ui = self.ui.clone();
        if let Some(path) = ui_prefs::prefs_path()
            && let Err(error) = ui_prefs::save_prefs(&path, &ui)
        {
            self.toast_bad("The settings were not saved", error.to_string());
        }
    }

    pub fn load_ui(&mut self) {
        self.ui = ui_prefs::prefs_path()
            .filter(|_| !crate::mode::mocked())
            .map(|path| ui_prefs::load_prefs(&path))
            .unwrap_or_default();
        crate::areas::system::adopt(self);
    }

    pub fn back(&mut self) {
        if let Some(page) = self.history.pop() {
            self.future.push(std::mem::replace(&mut self.page, page));
        }
    }

    pub fn forward(&mut self) {
        if let Some(page) = self.future.pop() {
            self.history.push(std::mem::replace(&mut self.page, page));
        }
    }

    /// Opens Discover on one tag.
    pub fn browse(&mut self, tag: &str) {
        self.tag = Some(tag.to_string());
        self.go(Page::Discover);
    }

    /// Reads the open game's achievements and sessions once.
    pub fn read_records(&mut self) -> bool {
        let Page::Game(index) = self.page else {
            return false;
        };
        let Some(game) = self.games.get(index).map(|g| g.id.clone()) else {
            return false;
        };
        if game == self.records.game && !self.records.stale {
            return false;
        }
        if game != self.records.game {
            self.records = Records::of(&game);
        }
        self.records.stale = false;
        records::read(self, game);
        true
    }
}

pub fn apply(state: &mut State, loaded: Result<Vec<Game>, String>) {
    state.drive = crate::installed::drive_linked();
    state.activity = crate::activity::load();
    state.extensions = crate::extensions::load();
    match loaded {
        Ok(games) => state.games = games,
        Err(error) => state.error = Some(error),
    }
    crate::areas::library::arrived(state);
    crate::areas::library::days::draw_sparks(state);
}

/// Loads the library before the first frame. Content that arrives later and fades in
/// leaves Rune's real window redrawing forever (one core busy), and painting is quick.
pub fn start(state: &mut State, waker: Waker) {
    state.theatre.set_waker(waker.clone());
    if state.games.is_empty() && state.error.is_none() {
        state.gem = crate::art::gem();
        state.prefs = Prefs::load();
        state.load_ui();
        state.prefs.follow(&state.ui);
        apply(state, data::load());
        // A headless render only looks.
        if !crate::headless() {
            match Engine::start(waker) {
                Ok(engine) => state.live.engine = Some(engine),
                Err(error) => state.live.closed = Some(error),
            }
            crate::areas::edit::fetch_missing(state);
        }
    }
}

/// `AppSpec::poll`: take in what other threads finished.
pub fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = state.theatre.collect();
    changed |= carousel::tick(state, now, tx);
    changed |= state.listen(now, tx);
    changed |= state.read_records();
    crate::areas::system::tick(state, now, tx);
    changed |= crate::areas::discord::watch(state, tx);
    // The media tab owns the network and the players only while it is showing.
    match state.page {
        Page::Game(index) if state.tab == Tab::Media => {
            if let Some(game) = state.games.get(index) {
                state.theatre.show(&game.id, &game.meta.screenshots);
            }
        }
        _ if !state.theatre.game.is_empty() => state.theatre.clear(),
        _ => {}
    }
    changed
}
