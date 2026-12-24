//! The area on the mock engine. No test reads a real library or the network.

use std::sync::Arc;
use std::time::{Duration, Instant};

use lapis_domain::{GameSource, GameSourceKind, TransferState};

use super::*;
use crate::engine::Engine;
use crate::state::Page;

fn mock_state() -> State {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    // Settings are not written while frozen.
    s.prefs.frozen = true;
    s.prefs.hud = false;
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    s
}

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

fn record(s: &State, title: &str) -> String {
    let found = s.entities.values().find(|g| g.title == title).unwrap();
    found.id.to_string()
}

fn ready() -> State {
    let mut s = mock_state();
    assert!(until(&mut s, |s| !s.entities.is_empty()));
    s
}

fn first(s: &State, state: TransferState) -> Option<uuid::Uuid> {
    let mut jobs = s.areas.get.queue.jobs.iter();
    jobs.find(|j| j.state == state).map(|j| j.id)
}

#[test]
fn a_download_pauses_resumes_cancels_and_is_cleared() {
    let mut s = ready();
    s.visit(Page::Transfers);
    assert!(until(&mut s, |s| s.areas.get.queue.loaded));
    let id = first(&s, TransferState::Running).unwrap();
    let is = |state| move |s: &State| s.areas.get.queue.job(id).is_some_and(|j| j.state == state);
    queue::pause(&mut s, id);
    assert!(until(&mut s, is(TransferState::Paused)));
    assert!(until(&mut s, |s| s.areas.get.queue.busy.is_empty()));
    queue::resume_all(&mut s);
    assert!(until(&mut s, |s| !is(TransferState::Paused)(s)));
    assert!(until(&mut s, |s| s.areas.get.queue.busy.is_empty()));
    queue::cancel(&mut s, id);
    assert!(until(&mut s, is(TransferState::Cancelled)));
    assert!(until(&mut s, |s| s.areas.get.queue.busy.is_empty()));
    // It had fetched something, so it goes only after a yes.
    queue::clear_finished(&mut s);
    assert!(s.dialog.is_some() && s.areas.get.queue.job(id).is_some());
    s.answer_yes();
    assert!(until(&mut s, |s| s.areas.get.queue.jobs.is_empty()));
}

#[test]
fn discarding_what_was_fetched_asks_first() {
    let mut s = ready();
    s.visit(Page::Transfers);
    assert!(until(&mut s, |s| s.areas.get.queue.loaded));
    let done = first(&s, TransferState::Completed).unwrap();
    queue::discard(&mut s, done);
    assert!(s.dialog.is_none());
    assert!(until(&mut s, |s| s.areas.get.queue.job(done).is_none()));
    let id = first(&s, TransferState::Running).unwrap();
    queue::cancel(&mut s, id);
    assert!(until(&mut s, |s| first(s, TransferState::Cancelled).is_some()));
    queue::discard(&mut s, id);
    assert!(s.dialog.is_some());
    s.close_dialog();
    assert!(s.areas.get.queue.job(id).is_some());
}

#[test]
fn a_depot_transfer_is_not_resumed() {
    let mut s = ready();
    s.visit(Page::Transfers);
    assert!(until(&mut s, |s| s.areas.get.queue.loaded));
    let id = first(&s, TransferState::Running).unwrap();
    queue::pause(&mut s, id);
    assert!(until(&mut s, |s| first(s, TransferState::Paused).is_some()));
    assert!(until(&mut s, |s| s.areas.get.queue.busy.is_empty()));
    for job in &mut s.areas.get.queue.jobs {
        job.driver_key = "depot".into();
    }
    queue::resume(&mut s, id);
    queue::resume_all(&mut s);
    assert!(s.areas.get.queue.busy.is_empty());
}

#[test]
fn the_wizard_offers_servers_and_never_the_depot() {
    let mut s = ready();
    let stardew = record(&s, "Stardew Valley");
    wizard::open(&mut s, &stardew);
    assert!(until(&mut s, |s| s.areas.get.wizard.is_some()));
    // No server has it, whatever the depot extension offers.
    assert!(s.areas.get.wizard.as_ref().unwrap().servers.is_empty());
    wizard::close(&mut s);
    let terraria = record(&s, "Terraria");
    wizard::open(&mut s, &terraria);
    assert!(until(&mut s, |s| s.areas.get.wizard.is_some()));
    let wizard = s.areas.get.wizard.as_ref().unwrap();
    assert!(!wizard.servers.is_empty());
    let server = |g: &GameSource| g.kind == GameSourceKind::Server;
    assert!(wizard.servers.iter().all(server));
}

#[test]
fn the_wizard_stops_at_a_folder_that_holds_something() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("mine.txt"), "keep").unwrap();
    let mut s = ready();
    let terraria = record(&s, "Terraria");
    wizard::open(&mut s, &terraria);
    assert!(until(&mut s, |s| s.areas.get.wizard.is_some()));
    s.areas.get.wizard.as_mut().unwrap().game.install_dir = None;
    let step = |s: &State| s.areas.get.wizard.as_ref().map(|w| (w.step, w.checking));
    wizard::next(&mut s);
    assert!(until(&mut s, |s| step(s) == Some((wizard::Step::Folder, false))));
    s.form.set(wizard::FOLDER, dir.path().display().to_string());
    wizard::next(&mut s);
    assert!(until(&mut s, |s| step(s) == Some((wizard::Step::Folder, false))));
    assert!(s.areas.get.wizard.as_ref().unwrap().blocked().is_some());
    // A new folder inside it is fine.
    wizard::subfolder(&mut s);
    assert!(until(&mut s, |s| {
        let wizard = s.areas.get.wizard.as_ref().unwrap();
        !wizard.checking && wizard.blocked().is_none()
    }));
    wizard::next(&mut s);
    assert!(until(&mut s, |s| {
        step(s) == Some((wizard::Step::Options, false))
    }));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("mine.txt")).unwrap(),
        "keep"
    );
}

#[test]
fn a_folder_becomes_a_game() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("My_Own_Game");
    std::fs::create_dir(&folder).unwrap();
    let mut s = ready();
    add::look(&mut s, folder.clone());
    assert!(until(&mut s, |s| s.areas.get.add.probe.is_some()));
    assert!(until(&mut s, |s| !s.areas.get.add.matching));
    add::unmatch(&mut s);
    s.form.set(add::TITLE, "My Own Game");
    assert!(s.areas.get.add.program.is_some());
    add::save(&mut s);
    assert!(until(&mut s, |s| {
        s.areas.get.add.report.is_some() && !s.areas.get.add.settling
    }));
    let game = record(&s, "My Own Game");
    assert_eq!(s.areas.get.add.report.as_ref().unwrap().game, game);
    // The same folder cannot become a second game.
    add::look(&mut s, folder);
    assert!(until(&mut s, |s| s.areas.get.add.probe.is_some()));
    assert!(add::blocked(&s).unwrap().contains("My Own Game"));
}

#[test]
fn searching_finds_and_adds() {
    let mut s = ready();
    s.visit(Page::Add);
    assert!(until(&mut s, |s| !s.areas.get.search.groups.is_empty()));
    s.form.set(search::QUERY, "silksong");
    search::run(&mut s);
    assert!(until(&mut s, |s| !s.areas.get.search.busy
        && !s.areas.get.search.results.is_empty()));
    let found = s.areas.get.search.results[0].clone();
    assert!(found.in_library.is_none());
    search::look(&mut s, found.clone());
    search::add(&mut s, false);
    assert!(until(&mut s, |s| {
        s.areas.get.search.results[0].in_library.is_some()
    }));
    let title = found.candidate.title;
    assert!(until(&mut s, |s| {
        s.entities.values().any(|g| g.title == title)
    }));
}

#[test]
fn extensions_turn_off_and_on() {
    let mut s = ready();
    s.visit(Page::Extensions);
    assert!(until(&mut s, |s| s.areas.get.ext.loaded));
    let id = "lapis-discord";
    let on = |s: &State| s.areas.get.ext.item(id).unwrap().enabled;
    let was = on(&s);
    ext::actions::flip(&mut s, id, !was);
    assert!(until(&mut s, |s| on(s) != was));
}

#[test]
fn a_package_shows_what_it_asks_for_before_it_is_installed() {
    let dir = tempfile::tempdir().unwrap();
    let words = r#"{ "id": "my-ext", "version": "1.0.0", "displayName": "Mine",
        "kind": "Service", "permissions": ["library"] }"#;
    std::fs::write(dir.path().join("lapis-extension.json"), words).unwrap();
    let mut s = ready();
    s.visit(Page::Extensions);
    assert!(until(&mut s, |s| s.areas.get.ext.loaded));
    let before = s.areas.get.ext.items.len();
    ext::review_path(&mut s, dir.path().into());
    assert!(until(&mut s, |s| s.dialog.is_some()));
    assert_eq!(s.areas.get.ext.items.len(), before);
}

#[test]
fn an_install_goes_through_the_wizard_to_the_queue() {
    let mut s = ready();
    s.visit(Page::Transfers);
    assert!(until(&mut s, |s| s.areas.get.queue.loaded));
    // The mock starts with Terraria on its way.
    let old = first(&s, TransferState::Running).unwrap();
    queue::cancel(&mut s, old);
    assert!(until(&mut s, |s| first(s, TransferState::Cancelled).is_some()));
    let terraria = record(&s, "Terraria");
    wizard::open(&mut s, &terraria);
    assert!(until(&mut s, |s| s.areas.get.wizard.is_some()));
    for step in [
        wizard::Step::Folder,
        wizard::Step::Options,
        wizard::Step::Confirm,
    ] {
        let dir = std::env::temp_dir().join("lapis-get-test-never-made");
        wizard::next(&mut s);
        s.form.set(wizard::FOLDER, dir.display().to_string());
        assert!(until(&mut s, |s| {
            let wizard = s.areas.get.wizard.as_ref().unwrap();
            wizard.step == step && !wizard.checking
        }));
    }
    wizard::next(&mut s);
    assert!(until(&mut s, |s| s.areas.get.wizard.is_none()));
    assert!(s.dialog.is_none());
    assert!(until(&mut s, |s| {
        s.areas.get.queue.jobs.iter().any(|j| j.state.is_active())
    }));
}
