use std::time::Duration;

use lapis_engine::{
    Dataset, EngineEvent, GameSourceKind, IdentityStateKind, ProcessorTrigger, TransferJob,
    TransferKind, TransferState,
};
use serde_json::json;
use tokio::sync::{broadcast, mpsc};
use tokio::time::{Instant, timeout};

use super::*;

fn job() -> TransferJob {
    let mut job = TransferJob::new(
        TransferKind::Depot,
        GameSourceKind::Local,
        "Game",
        Default::default(),
    );
    job.state = TransferState::Running;
    job
}

fn changed(job: &TransferJob, bytes_done: u64) -> EngineEvent {
    let mut job = job.clone();
    job.bytes_done = bytes_done;
    EngineEvent::TransferChanged { job }
}

fn bytes(events: &[EngineEvent]) -> Vec<u64> {
    events
        .iter()
        .filter_map(|event| match event {
            EngineEvent::TransferChanged { job } => Some(job.bytes_done),
            _ => None,
        })
        .collect()
}

#[test]
fn progress_is_held_and_the_latest_wins() {
    let job = job();
    let mut throttle = Throttle::default();
    assert_eq!(bytes(&throttle.push(changed(&job, 1))), [1]);
    assert!(throttle.push(changed(&job, 2)).is_empty());
    assert!(throttle.push(changed(&job, 3)).is_empty());
    assert_eq!(bytes(&throttle.flush()), [3]);
    assert!(!throttle.has_pending());
}

/// Holds a progress update, applies `change`, and expects it to go out at once.
fn assert_urgent(change: impl FnOnce(&mut TransferJob)) {
    let mut job = job();
    job.steps = serde_json::from_value(json!([{"name": "download", "state": "Running"}]))
        .unwrap_or_default();
    let mut throttle = Throttle::default();
    throttle.push(changed(&job, 1));
    assert!(throttle.push(changed(&job, 2)).is_empty());
    change(&mut job);
    assert_eq!(bytes(&throttle.push(changed(&job, 3))), [3]);
    assert!(!throttle.has_pending(), "the held update is dropped");
}

#[test]
fn state_step_error_game_and_attempt_changes_are_emitted_at_once() {
    assert_urgent(|job| job.state = TransferState::Paused);
    assert_urgent(|job| job.attempt += 1);
    assert_urgent(|job| job.game_id = Some(job.id));
    assert_urgent(|job| {
        job.steps
            .iter_mut()
            .for_each(|step| step.state = TransferState::Completed);
    });
    assert_urgent(|job| {
        let error = json!({"code": "x", "message": "y", "retryable": true});
        job.error = serde_json::from_value(error).ok();
    });
}

#[test]
fn step_progress_speed_and_log_lines_are_held() {
    let mut job = job();
    job.steps = serde_json::from_value(json!([{"name": "download", "state": "Running"}]))
        .unwrap_or_default();
    assert_eq!(job.steps.len(), 1);
    let mut throttle = Throttle::default();
    throttle.push(changed(&job, 1));
    job.steps
        .iter_mut()
        .for_each(|step| step.progress = Some(0.5));
    job.bytes_per_second = Some(10.0);
    job.log_tail.push("half way".to_owned());
    assert!(throttle.push(changed(&job, 1)).is_empty());
    assert!(throttle.has_pending());
}

#[test]
fn removal_drops_the_held_update() {
    let job = job();
    let mut throttle = Throttle::default();
    throttle.push(changed(&job, 1));
    throttle.push(changed(&job, 2));
    let out = throttle.push(EngineEvent::TransferRemoved { id: job.id });
    assert_eq!(out, [EngineEvent::TransferRemoved { id: job.id }]);
    assert!(throttle.flush().is_empty());
}

#[test]
fn held_updates_go_out_before_shut_down() {
    let job = job();
    let mut throttle = Throttle::default();
    throttle.push(changed(&job, 1));
    throttle.push(changed(&job, 2));
    let out = throttle.push(EngineEvent::ShutDown);
    assert_eq!(bytes(&out), [2]);
    assert_eq!(out.last(), Some(&EngineEvent::ShutDown));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_held_update_is_flushed_after_200ms() {
    let (events, receiver) = broadcast::channel(16);
    let (out, mut emitted) = mpsc::unbounded_channel();
    let task = tokio::spawn(forward(receiver, move |event| {
        let _ = out.send(event.clone());
    }));
    let job = job();
    let _ = events.send(changed(&job, 1));
    let first = emitted.recv().await;
    assert_eq!(bytes(first.as_slice()), [1]);

    let sent = Instant::now();
    let _ = events.send(changed(&job, 2));
    let _ = events.send(changed(&job, 3));
    let held = timeout(Duration::from_secs(5), emitted.recv()).await;
    assert!(sent.elapsed() >= FLUSH_AFTER);
    assert_eq!(bytes(held.ok().flatten().as_slice()), [3]);

    drop(events);
    assert!(timeout(Duration::from_secs(5), task).await.is_ok());
    assert!(emitted.recv().await.is_none(), "nothing else was emitted");
}

#[tokio::test]
async fn a_lagged_receiver_emits_resync_and_a_closed_one_ends() {
    let (events, receiver) = broadcast::channel(1);
    let _ = events.send(EngineEvent::ExtensionsChanged);
    let _ = events.send(EngineEvent::ConnectivityChanged);
    drop(events);
    let mut out = Vec::new();
    forward(receiver, |event| out.push(event.clone())).await;
    assert_eq!(out, [EngineEvent::Resync, EngineEvent::ConnectivityChanged]);
}

#[test]
fn suspend_and_unlock_events_pass_at_once_with_camel_case_fields() {
    let game_id = Uuid::new_v4();
    let unlocked_at = serde_json::from_value(json!("2026-01-02T03:04:05Z")).ok();
    let mut throttle = Throttle::default();
    throttle.push(changed(&job(), 1));
    throttle.push(changed(&job(), 2));
    let suspended = throttle.push(EngineEvent::GameSuspended { game_id });
    assert_eq!(suspended, [EngineEvent::GameSuspended { game_id }]);
    let unlocked = EngineEvent::AchievementUnlocked {
        game_id,
        api_name: "ACH_ONE".to_owned(),
        unlocked_at: unlocked_at.unwrap_or_default(),
        source: None,
    };
    assert_eq!(
        throttle.push(unlocked.clone()),
        std::slice::from_ref(&unlocked)
    );

    let id = game_id.to_string();
    assert_eq!(
        serde_json::to_value(&suspended[0]).ok(),
        Some(json!({"type": "gameSuspended", "gameId": id}))
    );
    assert_eq!(
        serde_json::to_value(&unlocked).ok(),
        Some(json!({
            "type": "achievementUnlocked", "gameId": id,
            "apiName": "ACH_ONE", "unlockedAt": "2026-01-02T03:04:05Z"
        }))
    );
}

#[test]
fn processor_events_pass_unchanged() {
    let game_id = Uuid::new_v4();
    let mut throttle = Throttle::default();
    throttle.push(changed(&job(), 1));
    let started = EngineEvent::ProcessorStarted {
        game_id,
        tool_id: "tool".to_owned(),
        trigger: ProcessorTrigger::Rerun,
    };
    assert_eq!(
        throttle.push(started.clone()),
        std::slice::from_ref(&started)
    );
    let record = serde_json::from_value(json!({
        "status": "applied", "sourceSha256": "ab", "toolId": "tool",
        "ranAt": "2026-01-02T03:04:05Z"
    }));
    let finished = EngineEvent::ProcessorFinished {
        game_id,
        record: record.unwrap_or_else(|error| panic!("bad fixture: {error}")),
    };
    assert_eq!(
        throttle.push(finished.clone()),
        std::slice::from_ref(&finished)
    );
}

#[test]
fn an_unlock_names_its_file_source_and_omits_it_when_there_is_none() {
    let game_id = Uuid::new_v4();
    let unlocked_at = serde_json::from_value(json!("2026-01-02T03:04:05Z")).unwrap_or_default();
    let event = |source: Option<&str>| EngineEvent::AchievementUnlocked {
        game_id,
        api_name: "ACH_ONE".to_owned(),
        unlocked_at,
        source: source.map(str::to_owned),
    };
    let with = serde_json::to_value(event(Some("file:gse"))).unwrap_or_default();
    assert_eq!(with["source"], "file:gse");
    let without = serde_json::to_value(event(None)).unwrap_or_default();
    assert!(without.get("source").is_none());
}

#[test]
fn p9_identity_events_pass_through_unchanged() {
    let events = [
        EngineEvent::IdentityChanged {
            state: IdentityStateKind::Ready,
        },
        EngineEvent::InitialSyncComplete {
            dataset: Dataset::Identity,
        },
    ];
    let mut throttle = Throttle::default();
    throttle.push(changed(&job(), 1));
    let out: Vec<EngineEvent> = events
        .iter()
        .flat_map(|event| throttle.push(event.clone()))
        .collect();
    assert_eq!(out, events);
    assert_eq!(
        serde_json::to_value(&events[0]).ok(),
        Some(json!({"type": "identityChanged", "state": "ready"}))
    );
}

#[test]
fn event_hub_fans_out_and_prunes_dropped_subscribers() {
    let hub = EventHub::new();
    assert_eq!(hub.subscriber_count(), 0);
    let rx1 = hub.subscribe();
    let rx2 = hub.subscribe();
    assert_eq!(hub.subscriber_count(), 2);

    hub.publish(EngineEvent::Resync);
    assert_eq!(rx1.try_recv().ok(), Some(EngineEvent::Resync));
    assert_eq!(rx2.try_recv().ok(), Some(EngineEvent::Resync));

    drop(rx1);
    assert_eq!(hub.subscriber_count(), 1);

    hub.publish(EngineEvent::ConnectivityChanged);
    assert_eq!(rx2.try_recv().ok(), Some(EngineEvent::ConnectivityChanged));
    drop(rx2);
    hub.publish(EngineEvent::ExtensionsChanged);
    assert_eq!(hub.subscriber_count(), 0);
}
