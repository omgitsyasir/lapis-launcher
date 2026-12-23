use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;

/// The mock library with its engine, as `LAPIS_TRIAL_MOCK=1` starts it.
fn mock_state() -> State {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    s.prefs.hud = false;
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    s
}

fn until(s: &mut State, done: impl Fn(&State) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        for news in s
            .live
            .engine
            .as_ref()
            .map(Engine::news)
            .into_iter()
            .flatten()
        {
            s.hear(news);
        }
        if done(s) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[test]
fn a_game_plays_and_stops() {
    let mut s = mock_state();
    let game = s
        .games
        .iter()
        .position(|g| g.installed && uuid::Uuid::parse_str(g.record()).is_ok())
        .unwrap();
    s.play(game);
    assert!(s.run(&s.games[game]) == Some(Run::Starting));
    assert!(until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running)));
    s.stop(game);
    assert!(until(&mut s, |s| s.run(&s.games[game]).is_none()));
    assert!(s.live.notice.as_ref().is_some_and(|n| !n.bad));
}

#[test]
fn a_failed_start_gives_the_button_back() {
    let mut s = mock_state();
    // An invented game the engine has never heard of.
    let demo = s
        .games
        .iter()
        .position(|g| g.installed && uuid::Uuid::parse_str(g.record()).is_err())
        .unwrap();
    s.play(demo);
    assert!(until(&mut s, |s| s.run(&s.games[demo]).is_none()));
    assert!(s.live.notice.as_ref().is_some_and(|n| n.bad));
}

#[test]
fn an_install_is_offered_started_and_cancelled() {
    let mut s = mock_state();
    // The mock engine opens with one download under way.
    assert!(until(&mut s, |s| !s.live.jobs.is_empty()));
    let record = s.live.jobs[0].game.clone();
    let game = s.find(&record).unwrap();
    s.cancel_job(s.live.jobs[0].id);
    assert!(until(&mut s, |s| s.live.jobs.is_empty()));
    s.ask_install(game);
    assert!(until(&mut s, |s| s.live.offer.is_some()));
    s.install();
    assert!(until(&mut s, |s| s.job(&s.games[game]).is_some()));
    s.cancel_job(s.live.jobs[0].id);
    assert!(until(&mut s, |s| s.live.jobs.is_empty()));
}

#[test]
fn downloads_keep_their_order_and_end_one_by_one() {
    let mut s = State::default();
    let job = |id: u128, state| Job {
        id: uuid::Uuid::from_u128(id),
        game: id.to_string(),
        state,
        done: 0,
        total: None,
        speed: None,
        error: None,
    };
    use lapis_domain::TransferState::{Cancelled, Running};
    for (id, state) in [(1, Running), (2, Running), (1, Running)] {
        s.hear(crate::engine::News::Job(job(id, state)));
    }
    let ids = |s: &State| {
        s.live
            .jobs
            .iter()
            .map(|j| j.id.as_u128())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&s), [1, 2]);
    s.hear(crate::engine::News::Job(job(1, Cancelled)));
    assert_eq!(ids(&s), [2]);
}

/// `LAPIS_DATA_DIR` names a throwaway copy of a library and `LAPIS_TEST_GAME` the folder of
/// a `fakegame.exe` that runs for a few seconds.
#[test]
#[ignore = "opens a real engine on LAPIS_DATA_DIR"]
fn the_real_engine_records_a_session() {
    use lapis_launcher_core::library_edit::AddGameInput;
    use lapis_launcher_core::{Backend, LiveBackendOptions};
    assert!(std::env::var_os("LAPIS_DATA_DIR").is_some());
    let program = std::env::var("LAPIS_TEST_GAME").unwrap();
    // Two games cannot share a folder, so each run brings its own.
    let folder = format!("{program}-{}", std::process::id());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(
        format!("{program}/fakegame.exe"),
        format!("{folder}/fakegame.exe"),
    )
    .unwrap();
    let own = tokio::runtime::Runtime::new().unwrap();
    let title = format!("Fake {}", uuid::Uuid::from_u128(std::process::id().into()));
    let other = own.block_on(async {
        let backend = Backend::open_live(LiveBackendOptions::default()).await;
        let input = AddGameInput {
            title: title.clone(),
            install_dir: folder,
            canonical_id: None,
            executable: Some("fakegame.exe".into()),
        };
        backend.add_local_game(input).await.unwrap();
        backend
    });
    let mut s = State {
        games: crate::data::load().unwrap(),
        ..State::default()
    };
    s.prefs.hud = false;
    s.live.engine = Some(Engine::start(Arc::new(|| {})).unwrap());
    // The library is held by `other`.
    assert!(until(&mut s, |s| s.live.closed.is_some()));
    own.block_on(other.shutdown());
    drop(other);
    let game = s.games.iter().position(|g| g.title == title).unwrap();
    let before = s.games[game].sessions;
    // Playing opens the library again.
    s.play(game);
    assert!(
        until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running)),
        "started"
    );
    assert!(
        until(&mut s, |s| s.run(&s.games[game]).is_none()),
        "ended by itself"
    );
    assert!(
        until(&mut s, |s| s.games[game].sessions > before),
        "recorded"
    );
    s.play(game);
    assert!(
        until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running)),
        "again"
    );
    s.stop(game);
    assert!(
        until(&mut s, |s| s.run(&s.games[game]).is_none()),
        "stopped"
    );
    println!(
        "{} sessions, notice: {}",
        s.games[game].sessions,
        s.live.notice.unwrap().detail
    );
}
