//! The Lapis engine on threads of its own: commands go in, news comes out.
//!
//! Nothing here blocks the window. A command given before the engine is open waits for it.

mod events;
mod source;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use lapis_domain::TransferState;
use lapis_engine::{EngineError, EngineEvent, GameEntity, LaunchRequestDto};
use lapis_launcher_core::{Backend, LiveBackendOptions};
use rune::{QuitCleanup, Waker};
use tokio::runtime::Runtime;
use tokio::sync::watch;
use uuid::Uuid;

use crate::activity::Activity;
use crate::data::Entry;
use crate::extensions::Extension;
use crate::live::PlayAs;

/// What an install would do, for the player to agree to first.
pub struct Offer {
    pub game: String,
    pub server: String,
    pub destination: PathBuf,
}

pub struct Job {
    pub id: Uuid,
    pub game: String,
    pub state: TransferState,
    pub done: u64,
    pub total: Option<u64>,
    pub speed: Option<f64>,
    pub error: Option<String>,
}

pub enum News {
    /// The engine opened, or why it did not.
    Opened(Result<(), String>),
    Started(String),
    Exited(String, u64),
    /// A command about this game failed.
    Refused(String, String),
    Offer(Offer),
    /// The game has no server to install from.
    NoServer(String),
    Job(Job),
    JobGone(Uuid),
    Library(Vec<Entry>, Activity),
    Extensions(Vec<Extension>),
    ExtensionRefused(String),
    /// Every game as the engine knows it.
    Entities(Vec<GameEntity>),
    /// Something a page asked for, on its way back to the window.
    Answer(Answer),
    /// An engine event no other news covers, for the pages that follow it.
    Event(EngineEvent),
}

/// What to do with an answer, run on the window's thread.
pub type Answer = Box<dyn FnOnce(&mut crate::state::State) + Send>;

#[derive(Clone)]
struct Outbox {
    send: Sender<News>,
    waker: Waker,
}

impl Outbox {
    fn tell(&self, news: News) {
        // The window is gone when this fails, and so is the need to tell it.
        let _ = self.send.send(news);
        (self.waker)();
    }
}

pub struct Engine {
    runtime: Runtime,
    backend: Arc<watch::Sender<Option<Backend>>>,
    outbox: Outbox,
    news: Mutex<Receiver<News>>,
}

fn mocked() -> bool {
    std::env::var_os("LAPIS_TRIAL_MOCK").is_some()
}

fn why(error: &EngineError) -> String {
    if error.code == "engine.alreadyRunning" {
        "Lapis is already open in another window. Close it there, then try again.".into()
    } else {
        error.message.clone()
    }
}

impl Engine {
    pub fn start(waker: Waker) -> Result<Engine, String> {
        let engine = Engine::unopened(waker)?;
        engine.open(mocked());
        Ok(engine)
    }

    #[cfg(test)]
    pub fn mock(waker: Waker) -> Result<Engine, String> {
        let engine = Engine::unopened(waker)?;
        engine.open(true);
        Ok(engine)
    }

    fn unopened(waker: Waker) -> Result<Engine, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .max_blocking_threads(16)
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let (send, news) = channel();
        Ok(Engine {
            runtime,
            backend: Arc::new(watch::channel(None).0),
            outbox: Outbox { send, waker },
            news: Mutex::new(news),
        })
    }

    /// Opens the player's library, as the installed launcher does. Only one engine can hold
    /// it, so this fails while that launcher runs; call `reopen` to retry.
    fn open(&self, mock: bool) {
        let (slot, outbox) = (self.backend.clone(), self.outbox.clone());
        slot.send_replace(None);
        self.runtime.spawn(async move {
            let backend = if mock {
                Backend::mock()
            } else {
                let _ = tokio::task::spawn_blocking(crate::backup::once).await;
                Backend::open_live(LiveBackendOptions::default()).await
            };
            let status = backend.get_engine_status().await;
            let opened = match status {
                Ok(status) => status.error.as_ref().map_or(Ok(()), |e| Err(why(e))),
                Err(error) => Err(why(&error)),
            };
            if opened.is_ok() {
                tokio::spawn(events::listen(backend.clone(), outbox.clone()));
            }
            slot.send_replace(Some(backend));
            outbox.tell(News::Opened(opened));
        });
    }

    pub fn reopen(&self) {
        self.open(mocked());
    }

    pub fn news(&self) -> Vec<News> {
        self.news
            .lock()
            .map(|news| news.try_iter().collect())
            .unwrap_or_default()
    }

    /// Runs `work` once the engine is open; its error is told as news about `game`.
    fn command<F>(&self, game: &str, work: impl FnOnce(Backend, Uuid, Outbox) -> F + Send + 'static)
    where
        F: Future<Output = Result<(), EngineError>> + Send,
    {
        let (outbox, game) = (self.outbox.clone(), game.to_string());
        let mut ready = self.backend.subscribe();
        self.runtime.spawn(async move {
            let Ok(id) = Uuid::parse_str(&game) else {
                outbox.tell(News::Refused(game, "This is a made-up demo game.".into()));
                return;
            };
            let backend = match ready.wait_for(Option::is_some).await {
                Ok(backend) => backend.clone(),
                Err(_) => return,
            };
            let Some(backend) = backend else { return };
            if let Err(error) = work(backend, id, outbox.clone()).await {
                outbox.tell(News::Refused(game, why(&error)));
            }
        });
    }

    pub fn play(&self, game: &str, how: PlayAs) {
        let record = game.to_string();
        self.command(game, |backend, game_id, outbox| async move {
            let request = LaunchRequestDto {
                game_id,
                ..how.request()
            };
            let notices = backend.launch_game(request).await?.notices;
            if !notices.is_empty() {
                outbox.tell(News::Answer(Box::new(move |s| {
                    crate::areas::launch::noticed(s, &record, &notices);
                })));
            }
            Ok(())
        });
    }

    pub fn suspend(&self, game: &str) {
        self.command(game, |backend, id, _| async move {
            backend.suspend_game(id).await
        });
    }

    pub fn resume(&self, game: &str) {
        self.command(game, |backend, id, _| async move {
            backend.resume_game(id).await
        });
    }

    pub fn stop(&self, game: &str) {
        self.command(
            game,
            |backend, id, _| async move { backend.stop_game(id).await },
        );
    }

    pub fn offer(&self, game: &str) {
        self.command(game, |backend, id, outbox| async move {
            outbox.tell(match source::offer(&backend, id).await? {
                None => News::NoServer(id.to_string()),
                Some((game, destination)) => {
                    let source = game.sources.first();
                    let server = source.map(|s| s.label.clone().unwrap_or(s.driver_key.clone()));
                    News::Offer(Offer {
                        game: id.to_string(),
                        server: server.unwrap_or_default(),
                        destination,
                    })
                }
            });
            Ok(())
        });
    }

    pub fn install(&self, game: &str) {
        self.command(game, |backend, id, outbox| async move {
            match source::install(&backend, id).await? {
                Some(started) => events::job(started)
                    .into_iter()
                    .for_each(|j| outbox.tell(News::Job(j))),
                None => outbox.tell(News::NoServer(id.to_string())),
            }
            Ok(())
        });
    }

    pub fn cancel(&self, game: &str, transfer: Uuid) {
        self.command(game, move |backend, _, _| async move {
            backend.cancel_transfer(transfer).await.map(|_| ())
        });
    }

    pub fn set_extension(&self, extension: &str, on: bool) {
        let (outbox, extension) = (self.outbox.clone(), extension.to_string());
        let mut ready = self.backend.subscribe();
        self.runtime.spawn(async move {
            let backend = match ready.wait_for(Option::is_some).await {
                Ok(backend) => backend.clone(),
                Err(_) => return,
            };
            let Some(backend) = backend else { return };
            if let Err(error) = backend.set_extension_enabled(extension, on).await {
                outbox.tell(News::ExtensionRefused(why(&error)));
            }
            let read = tokio::task::spawn_blocking(crate::extensions::load).await;
            outbox.tell(News::Extensions(read.unwrap_or_default()));
        });
    }

    /// Runs `work` once the engine is open and sends its answer back to the window.
    pub fn ask<T, F, W>(
        &self,
        work: W,
        then: impl FnOnce(&mut crate::state::State, Result<T, String>) + Send + 'static,
    ) where
        T: Send + 'static,
        F: Future<Output = Result<T, EngineError>> + Send,
        W: FnOnce(Backend) -> F + Send + 'static,
    {
        let outbox = self.outbox.clone();
        let mut ready = self.backend.subscribe();
        self.runtime.spawn(async move {
            let backend = match ready.wait_for(Option::is_some).await {
                Ok(backend) => backend.clone(),
                Err(_) => return,
            };
            let Some(backend) = backend else { return };
            let answer = work(backend).await.map_err(|e| why(&e));
            outbox.tell(News::Answer(Box::new(move |s| then(s, answer))));
        });
    }

    /// Runs slow work that needs no engine (files, hashing, decoding) off the window's thread.
    pub fn aside<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
        then: impl FnOnce(&mut crate::state::State, T) + Send + 'static,
    ) {
        let outbox = self.outbox.clone();
        self.runtime.spawn_blocking(move || {
            let answer = work();
            outbox.tell(News::Answer(Box::new(move |s| then(s, answer))));
        });
    }

    /// Closes the engine, then lets the app quit.
    pub fn close(&self, done: QuitCleanup) {
        let mut ready = self.backend.subscribe();
        self.runtime.spawn(async move {
            let backend = match ready.wait_for(Option::is_some).await {
                Ok(backend) => backend.clone(),
                Err(_) => None,
            };
            if let Some(backend) = backend {
                backend.shutdown().await;
                eprintln!("the engine closed");
            }
            done.finish();
        });
    }
}
