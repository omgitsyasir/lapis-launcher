//! App state, the background load and the simulated launch.

use rune::{TextEdit, Tx, Waker};

use crate::activity::Activity;
use crate::carousel::{self, Carousel};
use crate::data::{self, Game};
use crate::extensions::Extension;
use crate::prefs::Prefs;
use crate::records::{self, Records};

const LAUNCH_SECONDS: f64 = 2.6;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Home,
    Library,
    Discover,
    Stats,
    Extensions,
    Settings,
    Game(usize),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Overview,
    Achievements,
    Media,
    Activity,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Installed,
    Favourites,
}

pub struct Launch {
    pub game: usize,
    pub started: Option<f64>,
    pub progress: f32,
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
    pub by_title: bool,
    pub posters: bool,
    pub full_screen: bool,
    pub drive: bool,
    pub theatre: crate::media::Theatre,
    /// The game whose colours light the window.
    pub focus: usize,
    /// Which card was opened, so its cover flies into the game page and back.
    pub flight: String,
    pub tab: Tab,
    pub filter: Filter,
    /// The tag Discover is filtered by.
    pub tag: Option<String>,
    pub query: TextEdit,
    pub prefs: Prefs,
    pub carousel: Carousel,
    pub palette_open: bool,
    pub palette_query: TextEdit,
    pub palette_pick: usize,
    pub launch: Option<Launch>,
    pub error: Option<String>,
}

impl State {
    pub fn open(&mut self, game: usize, slot: &str) {
        self.flight = slot.into();
        self.go(Page::Game(game));
        self.focus = game;
        self.tab = Tab::Overview;
    }

    pub fn go(&mut self, page: Page) {
        if page != self.page {
            self.history.push(self.page);
            self.future.clear();
            self.page = page;
        }
        self.palette_open = false;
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

    pub fn matches(&self, index: usize, query: &str) -> bool {
        let game = &self.games[index];
        let needle = query.to_lowercase();
        game.title.to_lowercase().contains(&needle) || game.genres.to_lowercase().contains(&needle)
    }

    pub fn visible(&self) -> Vec<usize> {
        let mut shown: Vec<usize> = (0..self.games.len())
            .filter(|&i| match self.filter {
                Filter::All => true,
                Filter::Installed => self.games[i].installed,
                Filter::Favourites => self.prefs.favourites.contains(&self.games[i].id),
            })
            .filter(|&i| self.matches(i, &self.query.text))
            .collect();
        // The library arrives most recently played first.
        if self.by_title {
            shown.sort_by_key(|&i| self.games[i].title.to_lowercase());
        }
        shown
    }

    pub fn palette_results(&self) -> Vec<usize> {
        let needle = self.palette_query.text.to_lowercase();
        let mut found: Vec<usize> = (0..self.games.len())
            .filter(|&i| self.matches(i, &needle))
            .collect();
        // Title matches rank above genre-only ones.
        found.sort_by_key(|&i| !self.games[i].title.to_lowercase().contains(&needle));
        found.truncate(6);
        found
    }

    pub fn play(&mut self, game: usize, tx: &mut Tx) {
        if self.launch.is_some() {
            return;
        }
        if let Some(played) = self.games.get(game)
            && self.prefs.hud
            && !self.prefs.frozen
            && played.installed
        {
            crate::hud::show(&played.title, played.art.palette.accent_bytes());
        }
        self.launch = Some(Launch {
            game,
            started: None,
            progress: 0.0,
        });
        tx.wake_after(std::time::Duration::from_millis(16));
    }

    /// Opens Discover on one tag.
    pub fn browse(&mut self, tag: &str) {
        self.tag = Some(tag.to_string());
        self.go(Page::Discover);
    }

    /// Every tag in the library with how many games carry it, the commonest first.
    pub fn tag_counts(&self) -> Vec<(String, usize)> {
        let mut counts = std::collections::BTreeMap::<&str, usize>::new();
        for tag in self.games.iter().flat_map(|g| &g.meta.tags) {
            *counts.entry(tag).or_default() += 1;
        }
        let mut ranked: Vec<(String, usize)> = counts
            .into_iter()
            .map(|(t, n)| (t.to_string(), n))
            .collect();
        ranked.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        ranked
    }

    /// Reads the open game's achievements and sessions once.
    pub fn read_records(&mut self) -> bool {
        let Page::Game(index) = self.page else {
            return false;
        };
        match self.games.get(index) {
            Some(game) if game.id != self.records.game => {
                self.records = records::load(&game.id);
                true
            }
            _ => false,
        }
    }

    pub fn toggle_favourite(&mut self, game: usize) {
        let id = self.games[game].id.clone();
        if !self.prefs.favourites.remove(&id) {
            self.prefs.favourites.insert(id);
        }
        self.prefs.save();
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
}

/// Loads the library before the first frame. Content that arrives later and fades in
/// leaves Rune's real window redrawing forever (one core busy), and painting is quick.
pub fn start(state: &mut State, waker: Waker) {
    state.theatre.set_waker(waker);
    if state.games.is_empty() && state.error.is_none() {
        state.gem = crate::art::gem();
        state.prefs = Prefs::load();
        apply(state, data::load());
    }
}

/// `AppSpec::poll`: advance a simulated launch.
pub fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = state.theatre.collect();
    changed |= carousel::tick(state, now, tx);
    changed |= state.read_records();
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
    if let Some(launch) = &mut state.launch {
        let started = *launch.started.get_or_insert(now);
        let elapsed = now - started;
        launch.progress = (elapsed / LAUNCH_SECONDS).min(1.0) as f32;
        if elapsed > LAUNCH_SECONDS + 1.4 {
            state.launch = None;
        } else {
            tx.wake_after(std::time::Duration::from_millis(16));
        }
        changed = true;
    }
    changed
}
