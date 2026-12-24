use std::sync::Arc;
use std::time::{Duration, Instant};

use lapis_launcher_core::updates::{StagedInstaller, UpdateInfo};

use super::super::updates::{found, remind_later};
use super::*;
use crate::engine::{Engine, Job};
use crate::live::Run;
use crate::logic::installers::Installer;

fn until(s: &mut State, done: impl Fn(&State) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        s.take_news();
        if done(s) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

/// The mock engine with its sample download out of the way.
fn quiet_state() -> State {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    s.prefs.hud = false;
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    assert!(until(&mut s, |s| !s.live.jobs.is_empty()));
    s.cancel_job(s.live.jobs[0].id);
    assert!(until(&mut s, |s| s.live.jobs.is_empty()));
    s
}

fn info(version: &str) -> UpdateInfo {
    UpdateInfo {
        version: version.into(),
        current_version: CURRENT_VERSION.into(),
        date: None,
        notes: Some("## New\n- Things".into()),
        html_url: "https://example.test".into(),
        prerelease: true,
        installer_url: None,
        asset_name: None,
        checksum: None,
        checksum_source: None,
        tag_name: Some(format!("gpui-v{version}")),
        checksum_manifest_url: None,
    }
}

fn staged(dir: &Path, version: &str, bytes: &[u8]) -> StagedInstaller {
    let name = format!("lapis-launcher-gpui-v{version}-windows-x64-setup.exe");
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    StagedInstaller {
        version: version.into(),
        path,
        asset_name: None,
        sha256: sha256_hex(b"MZ the installer"),
        size_bytes: bytes.len() as u64,
        verified: true,
        previous_path: None,
        staged_at: String::new(),
    }
}

#[test]
fn a_checked_installer_waits_for_the_engine_to_close() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = quiet_state();
    let ready = staged(dir.path(), "99.0.0", b"MZ the installer");
    s.areas.system.updates.found = Some(info("99.0.0"));
    s.areas.system.updates.staged = Some(ready.clone());
    update(&mut s);
    assert!(until(&mut s, |s| s.areas.system.quit));
    assert_eq!(s.areas.system.after, Some(ready.path));
}

#[test]
fn a_changed_installer_never_runs() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = quiet_state();
    s.areas.system.updates.staged = Some(staged(dir.path(), "99.0.0", b"MZ something else"));
    update(&mut s);
    assert!(until(&mut s, |s| s.areas.system.updates.problem.is_some()));
    assert!(!s.areas.system.quit && s.areas.system.after.is_none());
    assert!(s.areas.system.updates.step.is_none());
}

#[test]
fn games_and_downloads_hold_an_update_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = quiet_state();
    s.areas.system.updates.staged = Some(staged(dir.path(), "99.0.0", b"MZ the installer"));
    s.live.runs.insert("game".into(), Run::Running);
    update(&mut s);
    assert!(s.areas.system.updates.problem.take().is_some());
    s.live.runs.clear();
    let job = |state| Job {
        id: uuid::Uuid::from_u128(1),
        game: "game".into(),
        state,
        done: 0,
        total: None,
        speed: None,
        error: None,
    };
    s.live.jobs.push(job(TransferState::Running));
    update(&mut s);
    assert!(s.areas.system.updates.problem.take().is_some());
    assert!(!s.areas.system.quit);
    // A paused one goes on after the update.
    s.live.jobs[0] = job(TransferState::Paused);
    assert_eq!(blocked(&s), None);
}

#[test]
fn a_game_the_window_does_not_know_of_holds_it_back_too() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = quiet_state();
    let game = s
        .games
        .iter()
        .position(|g| g.installed && uuid::Uuid::parse_str(g.record()).is_ok());
    s.play(game.unwrap());
    assert!(until(&mut s, |s| s
        .live
        .runs
        .values()
        .any(|r| *r == Run::Running)));
    s.live.runs.clear();
    s.areas.system.updates.staged = Some(staged(dir.path(), "99.0.0", b"MZ the installer"));
    update(&mut s);
    assert!(until(&mut s, |s| s.areas.system.updates.problem.is_some()));
    assert!(!s.areas.system.quit);
}

#[test]
fn an_update_shows_once_and_then_only_when_asked() {
    let mut s = State::default();
    found(&mut s, Ok(Some(info("99.0.0"))), false);
    assert!(s.dialog.is_some() && s.areas.system.updates.notes.len() == 2);
    remind_later(&mut s);
    assert!(s.dialog.is_none());
    assert_eq!(s.ui.snoozed_update_version.as_deref(), Some("99.0.0"));
    found(&mut s, Ok(Some(info("99.0.0"))), false);
    assert!(s.dialog.is_none());
    found(&mut s, Ok(Some(info("99.0.1"))), false);
    assert!(s.dialog.is_some());
}

#[test]
fn an_older_version_is_never_downloaded() {
    let mut s = State::default();
    s.ui.update_channel = "pre-release".into();
    s.areas.system.updates.found = Some(info("0.0.1"));
    download(&mut s, true);
    let problem = s.areas.system.updates.problem.take();
    assert!(problem.is_some_and(|p| p.contains("not newer")));
}

#[test]
fn a_failed_check_by_itself_stays_quiet() {
    let mut s = State::default();
    found(&mut s, Err("no network".into()), false);
    assert!(s.live.notice.is_none());
    found(&mut s, Err("no network".into()), true);
    assert!(s.live.notice.is_some_and(|n| n.bad));
}

#[test]
fn going_back_asks_first() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = quiet_state();
    let old = staged(dir.path(), "0.0.1", b"MZ old");
    s.areas.system.updates.back = Some(Installer {
        version: semver::Version::new(0, 0, 1),
        path: old.path.clone(),
    });
    go_back(&mut s);
    assert!(s.dialog.is_some() && !s.areas.system.quit);
    s.answer_yes();
    assert!(until(&mut s, |s| s.areas.system.quit));
    assert_eq!(s.areas.system.after, Some(old.path));
    assert_eq!(
        s.ui.snoozed_update_version.as_deref(),
        Some(CURRENT_VERSION)
    );
}
