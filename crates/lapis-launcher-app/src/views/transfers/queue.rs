//! Pure queue helpers for the Downloads drawer: ETA, speed limits, priority order, history.

use std::collections::{BTreeMap, HashSet};

use lapis_domain::{TransferJob, TransferState};

/// Selectable speed limits in KiB/s for display (0 = unlimited). The engine has no throttle
/// field yet, so limits are persisted UI preferences and shown on transfers.
pub const SPEED_LIMIT_PRESETS_KBPS: &[u32] = &[0, 1024, 2048, 5120, 10240, 25600, 51200];

/// Human-readable speed limit label (`Unlimited`, `5 MB/s`).
pub fn speed_limit_label(kbps: u32) -> String {
    if kbps == 0 {
        "Unlimited".to_owned()
    } else if kbps.is_multiple_of(1024) {
        format!("{} MB/s", kbps / 1024)
    } else {
        format!("{kbps} KB/s")
    }
}

/// The next preset in the cycle after `current`.
pub fn next_speed_limit(current: u32) -> u32 {
    let index = SPEED_LIMIT_PRESETS_KBPS
        .iter()
        .position(|preset| *preset == current)
        .map(|i| (i + 1) % SPEED_LIMIT_PRESETS_KBPS.len())
        .unwrap_or(1);
    SPEED_LIMIT_PRESETS_KBPS.get(index).copied().unwrap_or(0)
}

/// The effective limit for a job: its own limit, else the global limit.
pub fn effective_limit_kbps(job_id: &str, per_job: &BTreeMap<String, u32>, global: u32) -> u32 {
    per_job
        .get(job_id)
        .copied()
        .filter(|value| *value > 0)
        .unwrap_or(global)
}

/// Formats estimated seconds remaining as `~45s`, `~3m 05s`, or `~1h 12m`.
pub fn format_eta(seconds: Option<f64>) -> String {
    let Some(seconds) = seconds.filter(|s| s.is_finite() && *s > 0.0) else {
        return "—".to_owned();
    };
    let secs = seconds.ceil() as u64;
    if secs < 60 {
        format!("~{secs}s")
    } else if secs < 3600 {
        format!("~{}m {:02}s", secs / 60, secs % 60)
    } else {
        format!("~{}h {:02}m", secs / 3600, (secs % 3600) / 60)
    }
}

/// ETA label for a job, deriving from speed and remaining bytes when the engine exposes it.
pub fn job_eta(job: &TransferJob) -> String {
    if !matches!(job.state, TransferState::Running | TransferState::Queued) {
        return "—".to_owned();
    }
    format_eta(job.estimated_seconds_remaining())
}

/// Terminal jobs shown in the History section.
pub fn is_history_state(state: TransferState) -> bool {
    matches!(
        state,
        TransferState::Completed | TransferState::Failed | TransferState::Cancelled
    )
}

/// Active (running/queued/paused/interrupted) jobs ordered by manual priority then position.
pub fn active_jobs<'a>(jobs: &'a [TransferJob], priority: &[String]) -> Vec<&'a TransferJob> {
    let mut active: Vec<&TransferJob> = jobs
        .iter()
        .filter(|job| !is_history_state(job.state))
        .collect();
    let rank = |job: &TransferJob| {
        priority
            .iter()
            .position(|id| *id == job.id.to_string())
            .unwrap_or(usize::MAX)
    };
    active.sort_by_key(|job| rank(job));
    active
}

/// History jobs, newest first by end/update timestamp.
pub fn history_jobs(jobs: &[TransferJob]) -> Vec<&TransferJob> {
    let mut history: Vec<&TransferJob> = jobs
        .iter()
        .filter(|job| is_history_state(job.state))
        .collect();
    history.sort_by_key(|job| std::cmp::Reverse(job.ended_at.unwrap_or(job.updated_at)));
    history
}

/// Priority order for the active jobs (ids in their current display order).
pub fn current_order(jobs: &[TransferJob], priority: &[String]) -> Vec<String> {
    active_jobs(jobs, priority)
        .into_iter()
        .map(|job| job.id.to_string())
        .collect()
}

/// Moves `id` one slot up (`delta = -1`) or down (`delta = 1`) in the priority order,
/// returning the new order. Jobs not yet in `order` are appended first.
pub fn move_priority(order: &mut [String], id: &str, delta: i32) -> Option<usize> {
    let index = order.iter().position(|entry| entry == id)?;
    let len = order.len() as i32;
    let next = (index as i32 + delta).clamp(0, len - 1) as usize;
    if next == index {
        return None;
    }
    order.swap(index, next);
    Some(next)
}

/// Drops ids from `priority` that are no longer present in `active_ids`.
pub fn prune_priority(priority: &mut Vec<String>, active_ids: &HashSet<String>) {
    priority.retain(|id| active_ids.contains(id));
}

/// Whether any active job can be paused (Queued or Running).
pub fn has_pausable(jobs: &[TransferJob]) -> bool {
    jobs.iter()
        .any(|job| matches!(job.state, TransferState::Queued | TransferState::Running))
}

/// Whether any job can be resumed/retried (Paused, Interrupted, or retryable Failed).
pub fn has_resumable(jobs: &[TransferJob]) -> bool {
    jobs.iter()
        .any(|job| job.can_resume() || job.state == TransferState::Paused)
}

/// Total bytes remaining for active jobs with a known total.
pub fn remaining_bytes(jobs: &[TransferJob]) -> u64 {
    jobs.iter()
        .filter(|job| !is_history_state(job.state))
        .filter_map(|job| {
            let total = job.bytes_total?;
            Some(total.saturating_sub(job.bytes_done))
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_limit_labels_and_cycle() {
        assert_eq!(speed_limit_label(0), "Unlimited");
        assert_eq!(speed_limit_label(1024), "1 MB/s");
        assert_eq!(speed_limit_label(5120), "5 MB/s");
        assert_eq!(speed_limit_label(500), "500 KB/s");
        assert_eq!(next_speed_limit(0), 1024);
        assert_eq!(next_speed_limit(51200), 0);
        assert_eq!(next_speed_limit(777), 1024);
    }

    #[test]
    fn eta_formats_ranges() {
        assert_eq!(format_eta(None), "—");
        assert_eq!(format_eta(Some(0.0)), "—");
        assert_eq!(format_eta(Some(42.2)), "~43s");
        assert_eq!(format_eta(Some(185.0)), "~3m 05s");
        assert_eq!(format_eta(Some(7200.0)), "~2h 00m");
    }

    #[test]
    fn per_job_limit_falls_back_to_global() {
        let mut per_job = BTreeMap::new();
        per_job.insert("a".to_owned(), 2048);
        assert_eq!(effective_limit_kbps("a", &per_job, 10240), 2048);
        assert_eq!(effective_limit_kbps("b", &per_job, 10240), 10240);
        assert_eq!(effective_limit_kbps("a", &per_job, 0), 2048);
    }

    #[test]
    fn priority_moves_and_clamps() {
        let mut order = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        assert_eq!(move_priority(&mut order, "b", -1), Some(0));
        assert_eq!(order, vec!["b", "a", "c"]);
        assert_eq!(move_priority(&mut order, "b", -1), None);
        assert_eq!(move_priority(&mut order, "a", 1), Some(2));
        assert_eq!(order, vec!["b", "c", "a"]);
        assert_eq!(move_priority(&mut order, "zzz", 1), None);
        let mut junk = vec!["b".to_owned(), "gone".to_owned()];
        prune_priority(&mut junk, &HashSet::from(["b".to_owned()]));
        assert_eq!(junk, vec!["b"]);
    }
}
