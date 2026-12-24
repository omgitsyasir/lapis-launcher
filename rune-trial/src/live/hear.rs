//! What changes when the engine answers.

use std::collections::{HashMap, HashSet};

use lapis_domain::{GameState, TransferState};

use super::Run;
use crate::data::Entry;
use crate::engine::{Job, News};
use crate::state::{Page, State};

impl State {
    pub fn hear(&mut self, news: News) {
        match news {
            News::Opened(Ok(())) => {
                self.live.closed = None;
                crate::areas::system::opened(self);
                crate::areas::sync::opened(self);
                crate::areas::discord::opened(self);
            }
            News::Opened(Err(reason)) => {
                self.live.runs.clear();
                self.say(None, "Playing is off for now".into(), reason.clone(), true);
                self.live.closed = Some(reason);
            }
            News::Started(record) => {
                let game = self.find(&record);
                self.live.runs.insert(record, Run::Running);
                let title = self.titled("Playing", game);
                self.say(game, title, "The session is being recorded", false);
                if let Some(game) = game.and_then(|g| self.games.get(g))
                    && self.prefs.hud
                    && !self.engine_hud()
                {
                    crate::hud::show(&game.title, game.art.palette.accent_bytes());
                }
            }
            News::Exited(record, seconds) => {
                self.live.runs.remove(&record);
                if self.live.runs.is_empty() {
                    crate::hud::hide();
                }
                let game = self.find(&record);
                let title = self.titled("Finished", game);
                let played = match seconds {
                    s if s < 60 => format!("Played for {s} s"),
                    s => format!("Played for {} min", s / 60),
                };
                self.say(game, title, played, false);
                crate::areas::launch::ended(self, &record);
            }
            News::Refused(record, reason) => {
                // A failed stop leaves the game running.
                if self.live.runs.get(&record) == Some(&Run::Stopping) {
                    self.live.runs.insert(record.clone(), Run::Running);
                } else if self.live.runs.get(&record) == Some(&Run::Starting) {
                    self.live.runs.remove(&record);
                }
                let game = self.find(&record);
                let title = self.titled("Problem with", game);
                self.say(game, title, reason, true);
            }
            News::Job(job) => self.hear_job(job),
            News::JobGone(id) => self.live.jobs.retain(|j| j.id != id),
            News::Library(entries, activity) => {
                self.refresh(entries);
                self.activity = activity;
                crate::areas::library::days::draw_sparks(self);
            }
            News::Entities(games) => self.take_entities(games),
            News::Answer(answer) => answer(self),
            News::Event(event) => crate::areas::hear(self, &event),
        }
    }

    fn hear_job(&mut self, job: Job) {
        let place = self.live.jobs.iter().position(|j| j.id == job.id);
        if job.state.is_active() {
            // In place, so that the cards keep their order.
            match place {
                Some(place) => self.live.jobs[place] = job,
                None => self.live.jobs.push(job),
            }
            return;
        }
        if let Some(place) = place {
            self.live.jobs.remove(place);
        }
        let game = self.find(&job.game);
        let (verb, detail) = match job.state {
            TransferState::Completed => ("Installed", "Ready to play".to_string()),
            TransferState::Cancelled => (
                "Cancelled",
                "What was fetched is kept, to resume".to_string(),
            ),
            TransferState::Interrupted => ("Interrupted", "Resume it in Downloads".to_string()),
            _ => (
                "Could not install",
                job.error.unwrap_or_else(|| "The transfer stopped".into()),
            ),
        };
        let bad = !matches!(
            job.state,
            TransferState::Completed | TransferState::Cancelled
        );
        let title = self.titled(verb, game);
        self.say(game, title, detail, bad);
    }

    pub fn take_entities(&mut self, games: Vec<lapis_engine::GameEntity>) {
        if self.entities.is_empty() {
            // Games that were already suspended when Lapis opened.
            let paused = games.iter().filter(|g| g.state == GameState::Suspended);
            let paused = paused.map(|g| (g.id.to_string(), Run::Paused));
            self.live.runs.extend(paused);
        }
        self.entities = games.into_iter().map(|g| (g.id.to_string(), g)).collect();
        let shown: HashSet<&str> = self.games.iter().map(|g| g.record()).collect();
        let gone = shown.iter().any(|&id| !self.entities.contains_key(id));
        let changed = gone || !self.entities.keys().all(|id| shown.contains(id.as_str()));
        crate::areas::library::arrived(self);
        if changed {
            self.reload_library();
        }
        crate::areas::edit::renew(self);
    }

    /// Reads the library and its artwork again after games came, went or changed looks.
    /// Pages keep showing the game they were about.
    pub fn reload_library(&mut self) {
        self.aside(crate::data::load, |s, loaded| match loaded {
            Ok(games) => s.replace_games(games),
            Err(error) => s.toast_bad("Could not read the library", error),
        });
    }

    fn replace_games(&mut self, games: Vec<crate::data::Game>) {
        let ids: Vec<String> = self.games.iter().map(|g| g.id.clone()).collect();
        self.games = games;
        let place = |old: usize| {
            let id = ids.get(old)?;
            self.games.iter().position(|g| &g.id == id)
        };
        let moved = |page: Page| match page {
            Page::Game(old) => place(old).map_or(Page::Library, Page::Game),
            other => other,
        };
        let focus = place(self.focus).unwrap_or(0);
        let page = moved(self.page);
        let history = self.history.iter().map(|p| moved(*p)).collect();
        let future = self.future.iter().map(|p| moved(*p)).collect();
        if let Some(notice) = &mut self.live.notice {
            notice.game = None;
        }
        (self.focus, self.page) = (focus, page);
        (self.history, self.future) = (history, future);
        self.carousel = Default::default();
        self.records = Default::default();
        crate::areas::library::arrived(self);
    }

    /// Takes new names, playtime and install facts. The order stays, since pages point into it.
    fn refresh(&mut self, entries: Vec<Entry>) {
        let entries: HashMap<&str, &Entry> = entries.iter().map(|e| (e.id.as_str(), e)).collect();
        for game in &mut self.games {
            if let Some(entry) = entries.get(game.record()) {
                game.title = entry.title.clone();
                game.developer = entry.developer.clone();
                game.genres = entry.genres.clone();
                game.description = entry.description.clone();
                game.year = entry.year.clone();
                game.installed = entry.installed;
                game.size_gb = entry.size_gb;
                game.seconds = entry.seconds;
                game.sessions = entry.sessions;
                game.days_ago = entry.days_ago;
                game.last_day = entry.last_day.clone();
                game.week = entry.week;
                game.meta = entry.meta.clone();
            }
        }
        // Read again when a game page next needs them; the old ones show until then.
        self.records.stale = true;
        crate::areas::library::arrived(self);
    }
}
