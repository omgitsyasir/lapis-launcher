//! Turns the engine's events into news for the window.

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

/// Reads again what a session or an install changed.
fn reread(outbox: &Outbox) {
    let outbox = outbox.clone();
    tokio::task::spawn_blocking(move || {
        if let Some(entries) = crate::installed::library() {
            outbox.tell(News::Library(entries, crate::activity::load()));
        }
    });
}

pub async fn listen(backend: Backend, outbox: Outbox) {
    let events = backend.subscribe_events();
    // What was already going on when the engine opened.
    for game in backend.list_games().await.unwrap_or_default() {
        if game.state.is_running() {
            outbox.tell(News::Started(game.id.to_string()));
        }
    }
    for found in backend.list_transfers(20).await.unwrap_or_default() {
        if found.state.is_active()
            && let Some(job) = job(found)
        {
            outbox.tell(News::Job(job));
        }
    }
    while let Ok(event) = events.recv().await {
        match event {
            EngineEvent::GameStarted { game_id, .. } => {
                outbox.tell(News::Started(game_id.to_string()));
            }
            EngineEvent::GameExited { game_id, summary } => {
                outbox.tell(News::Exited(game_id.to_string(), summary.played_seconds));
                reread(&outbox);
            }
            EngineEvent::TransferChanged { job: changed } => {
                let finished = changed.state == TransferState::Completed;
                if let Some(job) = job(changed) {
                    outbox.tell(News::Job(job));
                }
                if finished {
                    reread(&outbox);
                }
            }
            EngineEvent::TransferRemoved { id } => outbox.tell(News::JobGone(id)),
            EngineEvent::GameChanged { .. } | EngineEvent::Resync => reread(&outbox),
            EngineEvent::ShutDown => break,
            _ => {}
        }
    }
}
