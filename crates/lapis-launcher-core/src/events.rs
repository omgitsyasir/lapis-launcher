//! Passes engine events on, holding back progress-only transfer updates, and fans out
//! throttled events to subscribers via [`EventHub`].

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use async_channel::{Receiver, Sender};
use lapis_engine::{EngineEvent, TransferJob};
use tokio::sync::broadcast::{error::RecvError, Receiver as BroadcastReceiver};
use tokio::time::{timeout_at, Instant};
use uuid::Uuid;

/// The name the window listens on.
pub const EVENT_NAME: &str = "engine-event";

/// How long a progress-only update may wait.
pub const FLUSH_AFTER: Duration = Duration::from_millis(200);

/// Fanout hub for broadcasting [`EngineEvent`] values to multiple async subscribers.
#[derive(Default)]
pub struct EventHub {
    subscribers: Mutex<Vec<Sender<EngineEvent>>>,
}

impl EventHub {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a new subscriber and returns its receiving channel.
    pub fn subscribe(&self) -> Receiver<EngineEvent> {
        let (tx, rx) = async_channel::unbounded();
        let mut subscribers = self.subscribers.lock().unwrap_or_else(|e| e.into_inner());
        subscribers.push(tx);
        rx
    }

    /// Sends `event` to all live subscribers, pruning any whose receivers have been dropped.
    pub fn publish(&self, event: EngineEvent) {
        let mut subscribers = self.subscribers.lock().unwrap_or_else(|e| e.into_inner());
        subscribers.retain(|tx| !tx.is_closed() && tx.try_send(event.clone()).is_ok());
    }

    /// Prunes closed subscribers and returns the number of active subscribers.
    pub fn subscriber_count(&self) -> usize {
        let mut subscribers = self.subscribers.lock().unwrap_or_else(|e| e.into_inner());
        subscribers.retain(|tx| !tx.is_closed());
        subscribers.len()
    }
}

/// Coalesces progress: the latest update of a job wins until the next flush.
#[derive(Default)]
pub struct Throttle {
    seen: HashMap<Uuid, TransferJob>,
    pending: HashMap<Uuid, TransferJob>,
}

/// Whether anything but bytes, speed, step progress or log lines changed.
fn moved(before: &TransferJob, after: &TransferJob) -> bool {
    before.state != after.state
        || before.error != after.error
        || before.game_id != after.game_id
        || before.attempt != after.attempt
        || before.steps.len() != after.steps.len()
        || before
            .steps
            .iter()
            .zip(&after.steps)
            .any(|(a, b)| a.name != b.name || a.state != b.state)
}

impl Throttle {
    /// Takes one event and returns what to emit now.
    pub fn push(&mut self, event: EngineEvent) -> Vec<EngineEvent> {
        match event {
            EngineEvent::TransferChanged { job } => {
                let urgent = self
                    .seen
                    .get(&job.id)
                    .is_none_or(|before| moved(before, &job));
                self.seen.insert(job.id, job.clone());
                if urgent {
                    self.pending.remove(&job.id);
                    vec![EngineEvent::TransferChanged { job }]
                } else {
                    self.pending.insert(job.id, job);
                    Vec::new()
                }
            }
            EngineEvent::TransferRemoved { id } => {
                self.seen.remove(&id);
                self.pending.remove(&id);
                vec![EngineEvent::TransferRemoved { id }]
            }
            EngineEvent::ShutDown => {
                let mut out = self.flush();
                out.push(EngineEvent::ShutDown);
                out
            }
            other => vec![other],
        }
    }

    /// The held updates, emptying the queue.
    pub fn flush(&mut self) -> Vec<EngineEvent> {
        self.pending
            .drain()
            .map(|(_, job)| EngineEvent::TransferChanged { job })
            .collect()
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }
}

/// Reads until the engine is gone, calling `emit` for what should reach the window.
pub async fn forward(
    mut events: BroadcastReceiver<EngineEvent>,
    mut emit: impl FnMut(&EngineEvent),
) {
    let mut throttle = Throttle::default();
    let mut deadline: Option<Instant> = None;
    loop {
        // A busy stream must not starve the flush.
        if deadline.is_some_and(|at| at <= Instant::now()) {
            throttle.flush().iter().for_each(&mut emit);
            deadline = None;
        }
        let received = match deadline {
            Some(at) => match timeout_at(at, events.recv()).await {
                Ok(received) => received,
                Err(_) => continue,
            },
            None => events.recv().await,
        };
        match received {
            Ok(event) => throttle.push(event).iter().for_each(&mut emit),
            Err(RecvError::Lagged(_)) => emit(&EngineEvent::Resync),
            Err(RecvError::Closed) => break,
        }
        deadline = throttle
            .has_pending()
            .then(|| deadline.unwrap_or_else(|| Instant::now() + FLUSH_AFTER));
    }
    throttle.flush().iter().for_each(&mut emit);
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
