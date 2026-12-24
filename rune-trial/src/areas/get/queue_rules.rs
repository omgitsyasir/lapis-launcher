//! What can be done with a transfer, in which order they show, and how long they take.

use lapis_domain::{GameSourceKind, TransferKind, TransferState};
use lapis_engine::TransferJob;

/// The limits offered, in KiB/s; 0 is none.
pub const LIMITS: [(&str, &str); 7] = [
    ("0", "No limit"),
    ("1024", "1 MiB/s"),
    ("2048", "2 MiB/s"),
    ("5120", "5 MiB/s"),
    ("10240", "10 MiB/s"),
    ("25600", "25 MiB/s"),
    ("51200", "50 MiB/s"),
];

/// Started by the installed launcher's depot extension. It can be stopped and cleared here,
/// never carried on: the depot does not check who owns a game.
pub fn from_depot(job: &TransferJob) -> bool {
    let driver = job.driver_key.split('.').next().unwrap_or_default();
    job.kind == TransferKind::Depot
        || job.source_kind == GameSourceKind::Depot
        || driver.eq_ignore_ascii_case("depot")
}

pub fn can_pause(job: &TransferJob) -> bool {
    matches!(job.state, TransferState::Queued | TransferState::Running)
}

/// Paused ones go on; interrupted, cancelled and failed ones start again from what they have.
pub fn can_resume(job: &TransferJob) -> bool {
    !from_depot(job) && (job.state == TransferState::Paused || job.can_resume())
}

/// Whether removing it from the list also deletes files it had fetched.
pub fn loses_files(job: &TransferJob) -> bool {
    job.state != TransferState::Completed && (job.bytes_done > 0 || job.pending_commit.is_some())
}

pub fn share(job: &TransferJob) -> Option<f32> {
    let total = job.bytes_total.filter(|t| *t > 0)?;
    Some((job.bytes_done as f32 / total as f32).clamp(0.0, 1.0))
}

pub fn left(job: &TransferJob) -> u64 {
    job.bytes_total
        .map_or(0, |total| total.saturating_sub(job.bytes_done))
}

/// `2 h 5 min left`.
pub fn time_left(job: &TransferJob) -> Option<String> {
    let seconds = job.estimated_seconds_remaining()? as u64;
    Some(match seconds {
        s if s < 60 => "Less than a minute left".into(),
        s if s < 3600 => format!("{} min left", s / 60),
        s if s < 172_800 => format!("{} h {} min left", s / 3600, s % 3600 / 60),
        s => format!("{} days left", s / 86_400),
    })
}

/// The unfinished ones first, in the player's order and then as they were queued.
pub fn active<'a>(jobs: &'a [TransferJob], order: &[String]) -> Vec<&'a TransferJob> {
    let mut found: Vec<_> = jobs.iter().filter(|j| j.state.is_active()).collect();
    let rank = |job: &TransferJob| {
        let id = job.id.to_string();
        order.iter().position(|o| *o == id).unwrap_or(usize::MAX)
    };
    found.sort_by_key(|j| (rank(j), j.created_at));
    found
}

/// Everything else, the latest change first.
pub fn past(jobs: &[TransferJob]) -> Vec<&TransferJob> {
    let mut found: Vec<_> = jobs.iter().filter(|j| !j.state.is_active()).collect();
    found.sort_by_key(|j| std::cmp::Reverse(j.ended_at.unwrap_or(j.updated_at)));
    found
}

/// The order of `ids` with `id` moved one place up or down.
pub fn moved(mut ids: Vec<String>, id: &str, up: bool) -> Vec<String> {
    if let Some(from) = ids.iter().position(|i| i == id) {
        let to = if up { from.saturating_sub(1) } else { from + 1 };
        if to < ids.len() {
            ids.swap(from, to);
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};

    fn job(title: &str, state: TransferState, age: i64) -> TransferJob {
        let at = Utc::now() - Duration::minutes(age);
        let mut job = TransferJob::new(
            TransferKind::ServerDownload,
            GameSourceKind::Server,
            title,
            at,
        );
        job.state = state;
        job
    }

    #[test]
    fn the_players_order_comes_before_the_queues() {
        use TransferState::*;
        let jobs = [
            job("a", Running, 9),
            job("b", Queued, 8),
            job("c", Paused, 7),
            job("done", Completed, 6),
            job("later", Failed, 1),
        ];
        let titles =
            |found: Vec<&TransferJob>| found.iter().map(|j| j.title.clone()).collect::<Vec<_>>();
        assert_eq!(titles(active(&jobs, &[])), ["a", "b", "c"]);
        let order = [jobs[2].id.to_string()];
        assert_eq!(titles(active(&jobs, &order)), ["c", "a", "b"]);
        assert_eq!(titles(past(&jobs)), ["later", "done"]);
    }

    #[test]
    fn moving_stops_at_the_ends() {
        let ids = || vec!["a".to_string(), "b".into(), "c".into()];
        assert_eq!(moved(ids(), "b", true), ["b", "a", "c"]);
        assert_eq!(moved(ids(), "b", false), ["a", "c", "b"]);
        assert_eq!(moved(ids(), "a", true), ["a", "b", "c"]);
        assert_eq!(moved(ids(), "c", false), ["a", "b", "c"]);
        assert_eq!(moved(ids(), "x", false), ["a", "b", "c"]);
    }

    #[test]
    fn a_depot_transfer_is_never_carried_on() {
        let mut old = job("a", TransferState::Paused, 1);
        assert!(can_resume(&old));
        old.driver_key = "depot".into();
        assert!(!can_resume(&old));
        let mut kind = job("b", TransferState::Interrupted, 1);
        assert!(can_resume(&kind));
        kind.kind = TransferKind::Depot;
        assert!(!can_resume(&kind));
    }

    #[test]
    fn clearing_warns_only_when_files_go() {
        let mut one = job("a", TransferState::Cancelled, 1);
        assert!(!loses_files(&one));
        one.bytes_done = 5;
        assert!(loses_files(&one));
        one.state = TransferState::Completed;
        assert!(!loses_files(&one));
    }

    #[test]
    fn time_left_is_in_words() {
        let mut one = job("a", TransferState::Running, 1);
        one.bytes_total = Some(1000);
        one.bytes_per_second = Some(1.0);
        assert_eq!(time_left(&one).as_deref(), Some("16 min left"));
        one.bytes_total = Some(7500);
        assert_eq!(time_left(&one).as_deref(), Some("2 h 5 min left"));
        one.bytes_per_second = None;
        assert_eq!(time_left(&one), None);
    }
}
