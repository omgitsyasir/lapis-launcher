//! App state and the Tokio bridge to `lapis-launcher-core`.

use std::sync::mpsc::{Receiver, channel};

use lapis_launcher_core::Backend;
use rune::{El, Pixels, SurfaceFit, TextEdit, Tx, Waker, el};

use crate::art;

/// Extra copies of the mock library, to judge scrolling: `LAPIS_TRIAL_COPIES=50`.
const COPIES_VAR: &str = "LAPIS_TRIAL_COPIES";

pub struct Game {
    pub id: String,
    pub title: String,
    pub developer: String,
    pub genres: String,
    pub description: String,
    pub installed: bool,
    pub size_gb: Option<f64>,
    pub cover: Pixels,
    pub hero: Pixels,
}

#[derive(Default)]
pub struct State {
    pub games: Vec<Game>,
    pub open: Option<usize>,
    pub query: TextEdit,
    pub installed_only: bool,
    pub notice: bool,
    incoming: Option<Receiver<Result<Vec<Game>, String>>>,
    pub error: Option<String>,
}

impl State {
    /// Indices of the games passing the search box and the installed filter.
    pub fn visible(&self) -> Vec<usize> {
        let needle = self.query.text.to_lowercase();
        (0..self.games.len())
            .filter(|&i| {
                let game = &self.games[i];
                (!self.installed_only || game.installed)
                    && game.title.to_lowercase().contains(&needle)
            })
            .collect()
    }
}

/// An image filling its box, cropped to cover.
pub fn picture(pixels: &Pixels) -> El {
    el().pixels_fit(pixels, SurfaceFit::Fill)
}

/// Loads the mock library on a Tokio runtime; the artwork is drawn on the same thread.
pub fn load() -> Result<Vec<Game>, String> {
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let entities = runtime
        .block_on(Backend::mock().list_games())
        .map_err(|e| e.to_string())?;
    let copies: usize = std::env::var(COPIES_VAR)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let base: Vec<Game> = entities
        .into_iter()
        .map(|entity| Game {
            id: entity.id.to_string(),
            developer: entity.metadata.developers.join(", "),
            genres: entity.metadata.genres.join("  ·  "),
            description: entity
                .metadata
                .description
                .or(entity.metadata.short_description)
                .unwrap_or_else(|| "No description yet.".into()),
            installed: entity.install_dir.is_some(),
            size_gb: entity.install_size_bytes.map(|b| b as f64 / 1e9),
            cover: art::generate(&entity.title, 300, 450),
            hero: art::generate(&entity.title, 960, 400),
            title: entity.title,
        })
        .collect();
    let mut games = Vec::new();
    for copy in 0..copies.max(1) {
        games.extend(base.iter().map(|g| Game {
            id: format!("{}-{copy}", g.id),
            title: g.title.clone(),
            developer: g.developer.clone(),
            genres: g.genres.clone(),
            description: g.description.clone(),
            installed: g.installed,
            size_gb: g.size_gb,
            cover: g.cover.clone(),
            hero: g.hero.clone(),
        }));
    }
    Ok(games)
}

pub fn apply(state: &mut State, loaded: Result<Vec<Game>, String>) {
    match loaded {
        Ok(games) => state.games = games,
        Err(error) => state.error = Some(error),
    }
}

/// `AppSpec::setup`: start loading off the UI thread and wake the window when done.
pub fn start(state: &mut State, waker: Waker) {
    if !state.games.is_empty() || state.incoming.is_some() {
        return;
    }
    let (send, receive) = channel();
    state.incoming = Some(receive);
    std::thread::spawn(move || {
        if send.send(load()).is_ok() {
            waker();
        }
    });
}

/// `AppSpec::poll`: take the loaded library once it arrives.
pub fn poll(state: &mut State, _now: f64, _tx: &mut Tx) -> bool {
    let Some(loaded) = state.incoming.as_ref().and_then(|r| r.try_recv().ok()) else {
        return false;
    };
    state.incoming = None;
    apply(state, loaded);
    true
}
