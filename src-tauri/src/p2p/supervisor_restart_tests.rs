//! `Supervisor::restart`: stop the daemon in order and start a new one.

use std::path::PathBuf;
use std::sync::Arc;

use super::checks::Target;
use super::supervisor::Supervisor;
use super::supervisor_fakes::*;
use super::supervisor_types::State;

struct Bed {
    log: Log,
    sup: Supervisor,
}

fn bed() -> Bed {
    let log = Log::default();
    let spawner = Arc::new(FakeSpawner::new(&log));
    let hooks = Arc::new(FakeHooks::new(&log, &spawner.procs));
    let sup = Supervisor::spawn(Arc::new(FakeClock::default()), spawner, hooks);
    Bed { log, sup }
}

fn target() -> Target {
    Target {
        folder: PathBuf::from("a"),
        version: "0.1.0".to_owned(),
    }
}

async fn settle() {
    for _ in 0..80 {
        tokio::task::yield_now().await;
    }
}

fn starts(log: &Log) -> usize {
    log.all()
        .iter()
        .filter(|l| l.starts_with("started"))
        .count()
}

#[tokio::test]
async fn a_restart_stops_the_process_and_starts_a_new_one() {
    let bed = bed();
    bed.sup.reconcile(Some(target()));
    settle().await;
    assert_eq!(starts(&bed.log), 1);
    bed.sup.restart();
    settle().await;
    assert_eq!(starts(&bed.log), 2);
    assert_eq!(bed.log.count("call v1.daemon.shutdown"), 1);
    assert_eq!(bed.log.count("pause jobs"), 1);
    assert_eq!(bed.sup.status().state, State::Running);
    assert!(bed.sup.link().is_some());
}

#[tokio::test]
async fn a_restart_with_no_target_does_nothing() {
    let bed = bed();
    bed.sup.restart();
    settle().await;
    assert_eq!(starts(&bed.log), 0);
    assert_eq!(bed.sup.status().state, State::Unavailable);
    assert!(bed.log.all().is_empty());
}

#[tokio::test]
async fn a_restart_during_starting_leaves_one_running_daemon() {
    let bed = bed();
    bed.sup.reconcile(Some(target()));
    bed.sup.restart();
    settle().await;
    assert_eq!(bed.sup.status().state, State::Running);
    assert_eq!(bed.log.count("ready"), 1, "{:?}", bed.log.all());
}
