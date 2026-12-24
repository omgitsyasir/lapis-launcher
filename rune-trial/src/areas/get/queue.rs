//! The transfers the engine knows, and what the player asks of them.

use std::collections::{HashMap, HashSet, VecDeque};

use lapis_domain::TransferState;
use lapis_engine::{EngineError, EngineEvent, TransferJob};
use lapis_launcher_core::Backend;
use uuid::Uuid;

use super::queue_rules::{self as rules, active, can_pause, can_resume, loses_files};
use crate::state::State;

/// How many finished ones are listed.
const LISTED: u32 = 60;
/// Points of the speed graph.
const SAMPLES: usize = 90;

#[derive(Default)]
pub struct Queue {
    pub jobs: Vec<TransferJob>,
    pub speeds: HashMap<Uuid, VecDeque<f32>>,
    pub loaded: bool,
    pub error: Option<String>,
    /// Asked about, not answered yet.
    pub busy: HashSet<Uuid>,
    /// Which transfer the details dialog shows.
    pub open: Option<Uuid>,
    pub clearing: bool,
}

impl Queue {
    pub fn job(&self, id: Uuid) -> Option<&TransferJob> {
        self.jobs.iter().find(|j| j.id == id)
    }

    fn take(&mut self, job: TransferJob) {
        if job.state == TransferState::Running {
            let line = self.speeds.entry(job.id).or_default();
            line.push_back(job.bytes_per_second.unwrap_or(0.0) as f32);
            if line.len() > SAMPLES {
                line.pop_front();
            }
        } else if !job.state.is_active() {
            self.speeds.remove(&job.id);
        }
        match self.jobs.iter_mut().find(|j| j.id == job.id) {
            // Answers and events cross; the later state wins.
            Some(known) if known.updated_at > job.updated_at => {}
            Some(known) => *known = job,
            None => self.jobs.push(job),
        }
    }

    fn forget(&mut self, id: Uuid) {
        self.jobs.retain(|j| j.id != id);
        self.speeds.remove(&id);
        self.busy.remove(&id);
    }
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    let queue = &mut s.areas.get.queue;
    match event {
        EngineEvent::TransferChanged { job } => queue.take(job.clone()),
        EngineEvent::TransferRemoved { id } => queue.forget(*id),
        EngineEvent::Resync if queue.loaded => load(s),
        _ => {}
    }
}

pub fn load(s: &mut State) {
    s.ask(
        |backend| async move { backend.list_transfers(LISTED).await },
        |s, answer| {
            let queue = &mut s.areas.get.queue;
            queue.loaded = true;
            queue.error = None;
            match answer {
                Ok(jobs) => {
                    queue.jobs.clear();
                    jobs.into_iter().for_each(|job| queue.take(job));
                    prune(s);
                }
                Err(error) => queue.error = Some(error),
            }
        },
    );
}

/// Forgets the limits and places of transfers that are gone.
fn prune(s: &mut State) {
    let known: HashSet<String> = s
        .areas
        .get
        .queue
        .jobs
        .iter()
        .map(|j| j.id.to_string())
        .collect();
    let (limits, order) = (
        s.ui.transfer_speed_limits.len(),
        s.ui.transfer_priority.len(),
    );
    s.ui.transfer_speed_limits
        .retain(|id, _| known.contains(id));
    s.ui.transfer_priority.retain(|id| known.contains(id));
    let same = limits == s.ui.transfer_speed_limits.len() && order == s.ui.transfer_priority.len();
    if !same {
        s.save_ui();
    }
}

/// Asks one thing about one transfer.
fn command<F>(
    s: &mut State,
    id: Uuid,
    failed: &'static str,
    work: impl FnOnce(Backend) -> F + Send + 'static,
) where
    F: Future<Output = Result<TransferJob, EngineError>> + Send,
{
    if !s.areas.get.queue.busy.insert(id) {
        return;
    }
    s.ask(work, move |s, answer| {
        s.areas.get.queue.busy.remove(&id);
        match answer {
            Ok(job) => s.areas.get.queue.take(job),
            Err(error) => s.toast_bad(failed, error),
        }
    });
}

pub fn pause(s: &mut State, id: Uuid) {
    command(s, id, "It was not paused", move |b| async move {
        b.pause_transfer(id).await
    });
}

pub fn resume(s: &mut State, id: Uuid) {
    // Checked here too: a dialog or a list may be a moment old.
    if s.areas.get.queue.job(id).is_some_and(can_resume) {
        command(s, id, "It did not go on", move |b| async move {
            b.resume_transfer(id).await
        });
    }
}

pub fn cancel(s: &mut State, id: Uuid) {
    command(s, id, "It was not cancelled", move |b| async move {
        b.cancel_transfer(id).await
    });
}

/// Takes a stopped transfer off the list, asking first when files go with it.
pub fn discard(s: &mut State, id: Uuid) {
    let Some(job) = s.areas.get.queue.job(id) else {
        return;
    };
    if !loses_files(job) {
        return remove(s, id);
    }
    let mut detail = format!(
        "The {} it had fetched are deleted and it cannot be resumed. A game that is already \
         installed is not touched.",
        super::bytes(job.bytes_done)
    );
    if job.record_created {
        detail += " This download also added the game, so the game may leave your library.";
    }
    let title = format!("Delete the download of {}?", job.title);
    s.confirm(title, detail, "Delete download", true, move |s| {
        remove(s, id);
    });
}

fn remove(s: &mut State, id: Uuid) {
    if !s.areas.get.queue.busy.insert(id) {
        return;
    }
    s.ask(
        move |backend| async move { backend.discard_transfer(id).await },
        move |s, answer| match answer {
            Ok(()) => s.areas.get.queue.forget(id),
            Err(error) => {
                s.areas.get.queue.busy.remove(&id);
                s.toast_bad("It is still in the list", error);
            }
        },
    );
}

pub fn pause_all(s: &mut State) {
    let queue = &s.areas.get.queue;
    let ids: Vec<Uuid> = queue
        .jobs
        .iter()
        .filter(|j| can_pause(j))
        .map(|j| j.id)
        .collect();
    ids.into_iter().for_each(|id| pause(s, id));
}

/// Resumes the paused ones, one after the other, so that they start in the list's order.
pub fn resume_all(s: &mut State) {
    let queue = &mut s.areas.get.queue;
    let ids: Vec<Uuid> = active(&queue.jobs, &s.ui.transfer_priority)
        .into_iter()
        .filter(|j| j.state == TransferState::Paused && can_resume(j))
        .map(|j| j.id)
        .filter(|id| !queue.busy.contains(id))
        .collect();
    queue.busy.extend(&ids);
    let asked = ids.clone();
    s.ask(
        move |backend| async move {
            let mut failed = Vec::new();
            for id in ids {
                if let Err(error) = backend.resume_transfer(id).await {
                    failed.push(error.message);
                }
            }
            Ok(failed)
        },
        move |s, answer| {
            let busy = &mut s.areas.get.queue.busy;
            asked.iter().for_each(|id| {
                busy.remove(id);
            });
            match answer {
                Ok(failed) if failed.is_empty() => {}
                Ok(failed) => {
                    let title = format!("{} of {} did not go on", failed.len(), asked.len());
                    s.toast_bad(title, failed[0].clone());
                }
                Err(error) => s.toast_bad("They did not go on", error),
            }
        },
    );
}

/// What Clear finished would take off the list, and how many of those lose files.
pub fn finished(jobs: &[TransferJob]) -> (usize, usize) {
    let done = jobs.iter().filter(|j| {
        matches!(
            j.state,
            TransferState::Completed | TransferState::Failed | TransferState::Cancelled
        ) && j.pending_commit.is_none()
    });
    done.fold((0, 0), |(all, losing), job| {
        (all + 1, losing + usize::from(loses_files(job)))
    })
}

pub fn clear_finished(s: &mut State) {
    let (_, losing) = finished(&s.areas.get.queue.jobs);
    if losing == 0 {
        return clear(s);
    }
    let detail = format!(
        "{losing} failed or cancelled {} partly fetched. Those files are deleted and cannot \
         be resumed. Installed games are not touched.",
        if losing == 1 {
            "download is"
        } else {
            "downloads are"
        }
    );
    s.confirm(
        "Clear finished downloads?",
        detail,
        "Clear them",
        true,
        clear,
    );
}

fn clear(s: &mut State) {
    if std::mem::replace(&mut s.areas.get.queue.clearing, true) {
        return;
    }
    s.ask(
        |backend| async move { backend.remove_finished_transfers().await },
        |s, answer| {
            s.areas.get.queue.clearing = false;
            match answer {
                Ok(1) => s.toast("Cleared", "1 download left the list"),
                Ok(count) => s.toast("Cleared", format!("{count} downloads left the list")),
                Err(error) => s.toast_bad("Some could not be cleared", error),
            }
            load(s);
        },
    );
}

pub fn reorder(s: &mut State, id: Uuid, up: bool) {
    let ids = active(&s.areas.get.queue.jobs, &s.ui.transfer_priority)
        .iter()
        .map(|j| j.id.to_string())
        .collect();
    s.ui.transfer_priority = rules::moved(ids, &id.to_string(), up);
    s.save_ui();
}

/// Sets one transfer's own limit in KiB/s; `None` goes back to the shared one.
pub fn limit(s: &mut State, id: Uuid, kbps: Option<u32>) {
    match kbps {
        Some(kbps) => s.ui.transfer_speed_limits.insert(id.to_string(), kbps),
        None => s.ui.transfer_speed_limits.remove(&id.to_string()),
    };
    s.save_ui();
}

pub fn show(s: &mut State, id: Uuid) {
    s.areas.get.queue.open = Some(id);
    s.show(super::details::dialog);
}
