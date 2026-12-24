//! Turns the engine's events into news for the window.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use lapis_domain::TransferState;
use lapis_engine::{EngineEvent, TransferJob};
use lapis_launcher_core::Backend;

use super::{Job, News, Outbox};

pub fn job(job: TransferJob) -> Option<Job> {
    Some(Job {
        id: job.id,
        game: job.game_id?.to_string(),
        state: job.state,
        done: job.bytes_done,
        total: job.bytes_total,
        speed: job.bytes_per_second,
        error: job.error.map(|e| e.message),
    })
}

/// Changes this close together, such as one edit of many games, share one read.
const GATHER: Duration = Duration::from_millis(60);

/// Reads again what a session, an edit or an install changed.
fn reread(backend: &Backend, outbox: &Outbox, waiting: &Arc<AtomicBool>) {
    if waiting.swap(true, Ordering::AcqRel) {
        return;
    }
    let (backend, outbox, waiting) = (backend.clone(), outbox.clone(), waiting.clone());
    tokio::spawn(async move {
        tokio::time::sleep(GATHER).await;
        // Lowered before the read, so that a change during it is read as well.
        waiting.store(false, Ordering::Release);
        let news = outbox.clone();
        tokio::task::spawn_blocking(move || {
            if let Some(entries) = crate::installed::library() {
                news.tell(News::Library(entries, crate::activity::load()));
            }
        });
        if let Ok(games) = backend.list_games().await {
            outbox.tell(News::Entities(games));
        }
    });
}

pub async fn listen(backend: Backend, outbox: Outbox) {
    let events = backend.subscribe_events();
    let waiting = Arc::new(AtomicBool::new(false));
    // What was already going on when the engine opened.
    let games = backend.list_games().await.unwrap_or_default();
    for game in games.iter().filter(|g| g.state.is_running()) {
        outbox.tell(News::Started(game.id.to_string()));
    }
    outbox.tell(News::Entities(games));
    for found in backend.list_transfers(20).await.unwrap_or_default() {
        if found.state.is_active()
            && let Some(job) = job(found)
        {
            outbox.tell(News::Job(job));
        }
    }
    while let Ok(event) = events.recv().await {
        // The Downloads page follows whole jobs, not only what the corner shows of them.
        if matches!(
            event,
            EngineEvent::TransferChanged { .. }
                | EngineEvent::TransferRemoved { .. }
                | EngineEvent::Resync
        ) {
            outbox.tell(News::Event(Box::new(event.clone())));
        }
        match event {
            EngineEvent::GameStarted { game_id, .. } => {
                outbox.tell(News::Started(game_id.to_string()));
            }
            EngineEvent::GameExited { game_id, summary } => {
                outbox.tell(News::Exited(game_id.to_string(), summary.played_seconds));
                reread(&backend, &outbox, &waiting);
            }
            EngineEvent::TransferChanged { job: changed } => {
                let finished = changed.state == TransferState::Completed;
                if let Some(job) = job(changed) {
                    outbox.tell(News::Job(job));
                }
                if finished {
                    reread(&backend, &outbox, &waiting);
                }
            }
            EngineEvent::TransferRemoved { id } => outbox.tell(News::JobGone(id)),
            EngineEvent::GameChanged { .. } => reread(&backend, &outbox, &waiting),
            EngineEvent::Resync => {
                reread(&backend, &outbox, &waiting);
                outbox.tell(News::Event(Box::new(EngineEvent::Resync)));
            }
            EngineEvent::ShutDown => break,
            other => outbox.tell(News::Event(Box::new(other))),
        }
    }
}
