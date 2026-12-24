//! Playing, stopping and installing: what the buttons ask of the engine.

mod hear;

use std::time::Duration;

use rune::Tx;

use crate::data::Game;
use crate::engine::{Engine, Job, Offer};
use crate::state::State;

const NOTICE_SECONDS: f64 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Run {
    Starting,
    Running,
    Stopping,
}

/// A line in the corner about one game, or about the launcher.
pub struct Notice {
    pub game: Option<usize>,
    pub title: String,
    pub detail: String,
    pub bad: bool,
    /// When it goes away; set by the first frame that shows it.
    pub until: Option<f64>,
}

/// What the engine last said.
#[derive(Default)]
pub struct Live {
    pub engine: Option<Engine>,
    /// Why the library could not be opened for playing.
    pub closed: Option<String>,
    pub runs: std::collections::HashMap<String, Run>,
    pub jobs: Vec<Job>,
    pub offer: Option<Offer>,
    pub notice: Option<Notice>,
}

impl Game {
    /// The library's id, without the copy number `LAPIS_TRIAL_COPIES` adds.
    pub fn record(&self) -> &str {
        self.id.rsplit_once('-').map_or(&self.id, |(id, _)| id)
    }
}

impl State {
    fn say(&mut self, game: Option<usize>, title: String, detail: impl Into<String>, bad: bool) {
        let detail = detail.into();
        crate::areas::library::log::notice(self, &title, &detail, bad);
        self.live.notice = Some(Notice {
            game,
            title,
            detail,
            bad,
            until: None,
        });
    }

    /// A line in the corner that something worked.
    pub fn toast(&mut self, title: impl Into<String>, detail: impl Into<String>) {
        self.say(None, title.into(), detail, false);
    }

    /// A line in the corner that something did not work.
    pub fn toast_bad(&mut self, title: impl Into<String>, detail: impl Into<String>) {
        self.say(None, title.into(), detail, true);
    }

    /// Asks the engine something; `then` runs on the window's thread with the answer.
    pub fn ask<T, F, W>(
        &mut self,
        work: W,
        then: impl FnOnce(&mut State, Result<T, String>) + Send + 'static,
    ) where
        T: Send + 'static,
        F: Future<Output = Result<T, lapis_engine::EngineError>> + Send,
        W: FnOnce(lapis_launcher_core::Backend) -> F + Send + 'static,
    {
        match self.engine() {
            Some(engine) => engine.ask(work, then),
            None => then(self, Err("The Lapis engine is not running.".into())),
        }
    }

    /// Runs slow work that needs no engine off the window's thread.
    pub fn aside<T: Send + 'static>(
        &mut self,
        work: impl FnOnce() -> T + Send + 'static,
        then: impl FnOnce(&mut State, T) + Send + 'static,
    ) {
        match &self.live.engine {
            Some(engine) => engine.aside(work, then),
            None => then(self, work()),
        }
    }

    /// The engine's own record of a game on the page.
    pub fn entity(&self, game: usize) -> Option<&lapis_engine::GameEntity> {
        self.entities.get(self.games.get(game)?.record())
    }

    /// The dialog, a running install and a notice at once, for a headless render.
    pub fn sample_install(&mut self) {
        let Some(record) = self.games.get(self.focus).map(|g| g.record().to_string()) else {
            return;
        };
        self.live.jobs.push(Job {
            id: uuid::Uuid::nil(),
            game: record.clone(),
            state: lapis_domain::TransferState::Running,
            done: 6_200_000_000,
            total: Some(14_100_000_000),
            speed: Some(48_000_000.0),
            error: None,
        });
        self.live.offer = Some(Offer {
            game: record,
            server: "Living room server".into(),
            destination: "E:/Games/Example".into(),
        });
        let title = self.titled("Playing", Some(self.focus));
        self.say(
            Some(self.focus),
            title,
            "The session is being recorded",
            false,
        );
    }

    fn find(&self, record: &str) -> Option<usize> {
        self.games.iter().position(|g| g.record() == record)
    }

    fn titled(&self, verb: &str, game: Option<usize>) -> String {
        let title = game.and_then(|g| self.games.get(g)).map(|g| &g.title);
        title.map_or_else(|| verb.into(), |title| format!("{verb} {title}"))
    }

    pub fn run(&self, game: &Game) -> Option<Run> {
        self.live.runs.get(game.record()).copied()
    }

    pub fn job(&self, game: &Game) -> Option<&Job> {
        self.live.jobs.iter().find(|j| j.game == game.record())
    }

    /// The engine, opened again if another Lapis held the library the last time.
    fn engine(&mut self) -> Option<&Engine> {
        let retry = self.live.closed.take().is_some();
        let engine = self.live.engine.as_ref()?;
        if retry {
            engine.reopen();
        }
        Some(engine)
    }

    pub fn play(&mut self, game: usize) {
        let Some(played) = self.games.get(game) else {
            return;
        };
        let record = played.record().to_string();
        if !played.installed || self.live.runs.contains_key(&record) {
            return;
        }
        if let Some(engine) = self.engine() {
            engine.play(&record);
            self.live.runs.insert(record, Run::Starting);
            let title = self.titled("Starting", Some(game));
            self.say(Some(game), title, "Preparing saves and overlays", false);
        }
    }

    pub fn stop(&mut self, game: usize) {
        let Some(record) = self.games.get(game).map(|g| g.record().to_string()) else {
            return;
        };
        if self.live.runs.get(&record) == Some(&Run::Running)
            && let Some(engine) = self.engine()
        {
            engine.stop(&record);
            self.live.runs.insert(record, Run::Stopping);
        }
    }

    /// Asks where the game could come from; the answer opens the dialog.
    pub fn ask_install(&mut self, game: usize) {
        if let Some(record) = self.games.get(game).map(|g| g.record().to_string())
            && let Some(engine) = self.engine()
        {
            engine.offer(&record);
        }
    }

    pub fn install(&mut self) {
        if let Some(offer) = self.live.offer.take()
            && let Some(engine) = self.engine()
        {
            engine.install(&offer.game);
        }
    }

    pub fn cancel_job(&mut self, id: uuid::Uuid) {
        let job = self.live.jobs.iter().find(|j| j.id == id);
        if let (Some(engine), Some(job)) = (&self.live.engine, job) {
            engine.cancel(&job.game, job.id);
        }
    }

    pub fn flip_extension(&mut self, id: &str) {
        let on = self.extensions.iter().find(|e| e.id == id);
        if let Some(on) = on.map(|e| e.enabled)
            && let Some(engine) = self.engine()
        {
            engine.set_extension(id, !on);
        }
    }

    /// Whether the engine starts a HUD of its own beside each game.
    pub fn engine_hud(&self) -> bool {
        let mut huds = self.extensions.iter().filter(|e| e.kind == "Companion");
        huds.any(|e| e.enabled && e.problem.is_none())
    }

    /// Takes in what the engine said since the last call; whether it said anything.
    pub fn take_news(&mut self) -> bool {
        let news = self.live.engine.as_ref().map(Engine::news);
        let news = news.unwrap_or_default();
        let any = !news.is_empty();
        for item in news {
            self.hear(item);
        }
        any
    }

    /// Takes in what the engine said since the last frame, and retires an old notice.
    pub fn listen(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = self.take_news();
        let starting = self.live.runs.values().any(|r| *r == Run::Starting);
        if let Some(notice) = &mut self.live.notice {
            let until = *notice.until.get_or_insert(now + NOTICE_SECONDS);
            if now < until {
                tx.wake_after(Duration::from_secs_f64(until - now));
            } else if !starting {
                self.live.notice = None;
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
