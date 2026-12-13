use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::p2p::supervisor_fakes::*;

type Test = Result<(), Box<dyn std::error::Error>>;

struct Bed {
    clock: FakeClock,
    log: Log,
    spawner: Arc<FakeSpawner>,
    hooks: Arc<FakeHooks>,
    sup: Supervisor,
}

fn target(name: &str) -> Target {
    Target {
        folder: PathBuf::from(name),
        version: "0.1.0".to_owned(),
    }
}

#[rustfmt::skip]
fn bed() -> Bed {
    let log = Log::default();
    let clock = FakeClock::default();
    let spawner = Arc::new(FakeSpawner::new(&log));
    let hooks = Arc::new(FakeHooks::new(&log, &spawner.procs));
    let sup = Supervisor::spawn(Arc::new(clock.clone()), spawner.clone(), hooks.clone());
    Bed { clock, log, spawner, hooks, sup }
}

async fn settle() {
    for _ in 0..80 {
        tokio::task::yield_now().await;
    }
}

impl Bed {
    async fn run(&self) {
        self.sup.reconcile(Some(target("a")));
        settle().await;
    }

    async fn tick(&self, by: Duration) {
        self.clock.advance(by);
        settle().await;
    }

    fn starts(&self) -> usize {
        let all = self.log.all();
        all.iter().filter(|l| l.starts_with("started")).count()
    }

    fn crash(&self, index: usize) {
        if let Ok(mut procs) = self.spawner.procs.lock() {
            if let Some(proc) = procs.get_mut(index) {
                proc.end(1);
            }
        }
    }
}

const SECOND: Duration = Duration::from_secs(1);

#[tokio::test]
async fn start_runs_the_steps_in_order() {
    let bed = bed();
    bed.run().await;
    let expected = [
        "capabilities",
        "started a",
        "connect pipe",
        "call v1.capabilities",
        "call v1.events.subscribe",
        "call v1.status",
        "call v1.config.set transfer.directory",
        "daemon.json written",
        "available true",
        "ready",
    ];
    assert_eq!(bed.log.all(), expected);
    let status = bed.sup.status();
    assert_eq!(status.state, State::Running);
    assert_eq!(status.device_id.as_deref(), Some("DEV-1"));
    assert_eq!(status.device_name.as_deref(), Some("Test PC"));
    assert!(bed.sup.link().is_some());
}

#[tokio::test]
async fn an_incompatible_daemon_is_not_restarted() {
    let bed = bed();
    if let Ok(mut p) = bed.spawner.prepare.lock() {
        *p = Some(StartError::Incompatible("tier core".to_owned()));
    }
    bed.run().await;
    assert_eq!(bed.sup.status().state, State::Incompatible);
    assert_eq!(bed.sup.status().detail.as_deref(), Some("tier core"));
    bed.tick(Duration::from_secs(300)).await;
    assert_eq!((bed.log.count("capabilities"), bed.starts()), (1, 0));
}

#[tokio::test]
async fn crashes_restart_after_1_5_and_30_seconds_then_fail_with_the_last_stderr() {
    let bed = bed();
    bed.run().await;
    for (index, delay) in [1u64, 5, 30].into_iter().enumerate() {
        bed.crash(index);
        settle().await;
        assert_eq!(bed.sup.status().state, State::Starting);
        assert!(bed.sup.link().is_none());
        assert_eq!(bed.starts(), index + 1);
        bed.tick(Duration::from_millis(delay * 1000 - 1)).await;
        assert_eq!(bed.starts(), index + 1, "restarted early (delay {delay})");
        bed.tick(Duration::from_millis(1)).await;
        assert_eq!(bed.starts(), index + 2, "no restart after {delay} s");
        assert_eq!(bed.sup.status().state, State::Running);
    }
    bed.crash(3);
    settle().await;
    let status = bed.sup.status();
    assert_eq!(
        (status.state, status.detail.as_deref()),
        (State::Failed, Some("boom"))
    );
    bed.tick(Duration::from_secs(600)).await;
    assert_eq!(bed.starts(), 4);
    assert_eq!(bed.log.count("available false"), 4);
    // A manual retry starts again.
    bed.sup.retry();
    settle().await;
    assert_eq!((bed.starts(), bed.sup.status().state), (5, State::Running));
}

#[tokio::test]
async fn the_failure_count_resets_after_ten_minutes_running() {
    let bed = bed();
    bed.run().await;
    bed.crash(0);
    settle().await;
    bed.tick(SECOND).await;
    assert_eq!(bed.starts(), 2);
    bed.tick(Duration::from_secs(600)).await;
    bed.crash(1);
    settle().await;
    bed.tick(SECOND).await;
    assert_eq!(bed.starts(), 3, "the delay should be 1 s again, not 5 s");
}

#[tokio::test]
async fn two_failed_health_checks_restart_the_daemon() {
    let bed = bed();
    bed.run().await;
    bed.hooks.link.failing_status.store(2, Ordering::SeqCst);
    bed.tick(Duration::from_secs(30)).await;
    assert_eq!(bed.sup.status().state, State::Running);
    bed.tick(Duration::from_secs(30)).await;
    assert_eq!(bed.sup.status().state, State::Starting);
    assert_eq!(bed.log.count("kill"), 1);
    bed.tick(SECOND).await;
    assert_eq!((bed.starts(), bed.sup.status().state), (2, State::Running));
}

#[tokio::test]
async fn one_failed_health_check_is_forgiven() {
    let bed = bed();
    bed.run().await;
    bed.hooks.link.failing_status.store(1, Ordering::SeqCst);
    bed.tick(Duration::from_secs(30)).await;
    bed.tick(Duration::from_secs(30)).await;
    bed.tick(Duration::from_secs(30)).await;
    assert_eq!((bed.starts(), bed.sup.status().state), (1, State::Running));
}

#[tokio::test]
async fn exit_code_7_shuts_the_orphan_down_and_retries_once() {
    let bed = bed();
    if let Ok(mut s) = bed.spawner.starts.lock() {
        s.push_back(StartError::AlreadyRunning);
    }
    bed.run().await;
    let log = bed.log.all();
    assert!(
        log.contains(&"orphan_address".to_owned()) && log.contains(&"connect orphan".to_owned())
    );
    assert_eq!(bed.starts(), 1);
    bed.tick(Duration::from_secs(5)).await;
    assert_eq!((bed.starts(), bed.sup.status().state), (2, State::Running));
}

#[tokio::test]
async fn exit_code_7_twice_fails_and_exit_8_fails_at_once() {
    let twice = bed();
    if let Ok(mut s) = twice.spawner.starts.lock() {
        s.extend([StartError::AlreadyRunning, StartError::AlreadyRunning]);
    }
    twice.run().await;
    twice.tick(Duration::from_secs(5)).await;
    assert_eq!(twice.sup.status().state, State::Failed);

    let bad = bed();
    if let Ok(mut s) = bad.spawner.starts.lock() {
        s.push_back(StartError::Failed("invalid config".to_owned()));
    }
    bad.run().await;
    bad.tick(Duration::from_secs(60)).await;
    assert_eq!(
        (bad.starts(), bad.sup.status().detail.as_deref()),
        (1, Some("invalid config"))
    );
}

fn position(log: &[String], line: &str) -> Option<usize> {
    log.iter().position(|l| l == line)
}

#[tokio::test]
async fn the_stop_sequence_runs_in_order() {
    let bed = bed();
    bed.run().await;
    bed.sup.reconcile(None);
    settle().await;
    let log = bed.log.all();
    let order = [
        "pause jobs",
        "daemon.json deleted",
        "available false",
        "call v1.daemon.shutdown",
        "gone",
    ];
    let at: Vec<_> = order.iter().filter_map(|l| position(&log, l)).collect();
    assert_eq!(at.len(), order.len(), "{log:?}");
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{log:?}");
    assert_eq!(
        bed.log.count("kill"),
        0,
        "a daemon that exits is not killed"
    );
    assert_eq!(bed.sup.status().state, State::Unavailable);
    assert!(bed.sup.link().is_none());
}

#[tokio::test]
async fn a_daemon_that_ignores_shutdown_is_killed_after_five_seconds() {
    let bed = bed();
    bed.hooks.link.obey_shutdown.store(false, Ordering::SeqCst);
    bed.run().await;
    bed.sup.reconcile(None);
    settle().await;
    bed.tick(Duration::from_millis(4999)).await;
    assert_eq!(bed.log.count("kill"), 0);
    bed.tick(Duration::from_millis(1)).await;
    assert_eq!(bed.log.count("kill"), 1);
    assert_eq!(bed.sup.status().state, State::Unavailable);
}

#[tokio::test]
async fn a_new_version_stops_the_old_daemon_and_starts_from_the_new_folder() {
    let bed = bed();
    bed.run().await;
    bed.sup.reconcile(Some(target("b")));
    settle().await;
    let log = bed.log.all();
    let stopped = position(&log, "call v1.daemon.shutdown");
    let second = position(&log, "started b");
    assert!(
        stopped.is_some() && second.is_some() && stopped < second,
        "{log:?}"
    );
    assert_eq!(bed.sup.status().state, State::Running);
    // The same target again changes nothing.
    bed.sup.reconcile(Some(target("b")));
    settle().await;
    assert_eq!(bed.starts(), 2);
}

#[tokio::test]
async fn shutting_down_from_running_kills_a_stubborn_daemon() -> Test {
    let bed = bed();
    bed.hooks.link.obey_shutdown.store(false, Ordering::SeqCst);
    bed.run().await;
    let sup = bed.sup.clone();
    let done = tokio::spawn(async move { sup.shutdown().await });
    settle().await;
    bed.tick(Duration::from_secs(5)).await;
    done.await?;
    let killed = bed.spawner.procs.lock().map_err(|_| "poisoned")?[0]
        .killed
        .load(Ordering::SeqCst);
    assert!(killed);
    assert_eq!(bed.sup.status().state, State::Unavailable);
    assert!(bed.log.all().contains(&"pause jobs".to_owned()));
    Ok(())
}
