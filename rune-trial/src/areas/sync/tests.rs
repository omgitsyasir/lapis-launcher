//! The sync area against the mock engine.

use std::sync::Arc;
use std::time::{Duration, Instant};

use lapis_domain::{Dataset, RemoteAction, RemoteState};
use lapis_engine::{ConflictChoice, EngineEvent};
use serde_json::json;

use super::light::Light;
use super::setup::Step;
use super::*;
use crate::engine::Engine;

fn mock_state() -> State {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    // Nothing here may write the player's own settings.
    s.prefs.frozen = true;
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    enter(&mut s);
    assert!(until(&mut s, |s| s.areas.sync.status.is_some()));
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

/// Lets everything under way arrive.
fn quiet(s: &mut State) {
    let mut still = 0;
    while still < 10 {
        still = if s.take_news() { 0 } else { still + 1 };
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn notice(s: &State) -> (&str, bool) {
    let notice = s.live.notice.as_ref();
    notice.map_or(("", false), |n| (n.title.as_str(), n.bad))
}

#[test]
fn the_light_says_what_matters_most() {
    let mut s = mock_state();
    quiet(&mut s);
    let store = &mut s.areas.sync;
    store.passing.clear();
    store.status.as_mut().unwrap().state = lapis_engine::SyncStatusState::Idle;
    for remote in &mut store.status.as_mut().unwrap().remotes {
        remote.status.state = RemoteState::Ok;
    }
    assert_eq!(store.light(), Light::Conflict);
    store.passing.insert("x".into());
    assert_eq!(store.light(), Light::Syncing);
    store.passing.clear();
    store.conflicts.clear();
    assert_eq!(store.light(), Light::Synced);
    let first = |store: &mut Store, state| {
        store.status.as_mut().unwrap().remotes[0].status.state = state;
    };
    first(store, RemoteState::Offline);
    assert_eq!(store.light(), Light::Offline);
    first(store, RemoteState::Error);
    assert_eq!(store.light(), Light::Error);
    first(store, RemoteState::Locked);
    assert_eq!(store.light(), Light::Waiting);
    store.status.as_mut().unwrap().remotes.clear();
    store.failures.clear();
    assert_eq!(store.light(), Light::Off);
    store.status = None;
    assert_eq!(store.light(), Light::Unknown);
}

#[test]
fn a_remote_is_connected_changed_and_removed() {
    let mut s = mock_state();
    setup::add(&mut s);
    assert!(until(&mut s, |s| s.areas.sync.setup.loaded));
    let place = s.areas.sync.setup.offers.places[0].clone();
    setup::choose(&mut s, place);
    s.form.set(setup::NAME, "Attic");
    s.form.set(&setup::key("url"), "https://attic.example");
    setup::submit(&mut s);
    assert!(until(&mut s, |s| !s.areas.sync.setup.busy));
    let Step::Finish(id) = &s.areas.sync.setup.step else {
        panic!("{:?}", s.areas.sync.setup.trouble);
    };
    let id = id.clone();
    // What was typed is gone once it was used.
    assert_eq!(s.form.get(&setup::key("url")), "");
    let of = |s: &State| s.areas.sync.remote(&id).cloned();
    assert_eq!(of(&s).unwrap().name, "Attic");

    setup::edit(&mut s, &id);
    assert_eq!(s.form.get(&setup::key("url")), "https://attic.example");
    s.form.set(setup::NAME, "Cellar");
    setup::submit(&mut s);
    assert!(until(&mut s, |s| of(s).is_some_and(|r| r.name == "Cellar")));
    assert!(s.dialog.is_none());

    quiet(&mut s);
    let remote = of(&s).unwrap();
    remote_cards::carry(&mut s, &remote, Dataset::Saves, false);
    let saves = |s: &State| of(s).unwrap().datasets.contains(&Dataset::Saves);
    assert!(until(&mut s, |s| !saves(s)));

    quiet(&mut s);
    remotes::remove(&mut s, &remote);
    assert!(of(&s).is_some(), "asks first");
    s.answer_yes();
    assert!(until(&mut s, |s| of(s).is_none()));
}

#[test]
fn a_remote_keeps_at_least_one_kind_of_data() {
    let mut s = mock_state();
    let mut remote = s.areas.sync.remotes()[0].clone();
    remote.datasets = vec![Dataset::Saves];
    remote_cards::carry(&mut s, &remote, Dataset::Saves, false);
    assert!(notice(&s).1);
    assert!(s.areas.sync.busy.is_empty());
}

#[test]
fn passphrases_are_typed_twice_and_forgotten() {
    let mut s = mock_state();
    let mut remote = s.areas.sync.remotes()[0].clone();
    remote.status.state = RemoteState::Locked;
    remote.status.action = Some(RemoteAction::Create);
    let id = remote.remote_id.clone();
    s.form.set(remotes::PASS, "one");
    s.form.set(remotes::AGAIN, "two");
    remotes::unlock(&mut s, &remote, true);
    assert!(!s.areas.sync.said[&id].0);
    s.form.set(remotes::AGAIN, "one");
    remotes::unlock(&mut s, &remote, true);
    assert_eq!(s.form.get(remotes::PASS), "");
    assert!(until(&mut s, |s| s
        .areas
        .sync
        .said
        .get(&id)
        .is_some_and(|m| m.0)));
    // Closing a dialog forgets what was typed in it too.
    s.form.set(remotes::PASS, "half");
    s.close_dialog();
    assert_eq!(s.form.get(remotes::PASS), "");
}

#[test]
fn the_end_of_a_sign_in_is_noticed() {
    let mut s = mock_state();
    let id = s.areas.sync.remotes()[0].remote_id.clone();
    let told = |ok: bool| EngineEvent::ExtensionNotification {
        id: schema::STORE.into(),
        method: "authorized".into(),
        params: json!({"remoteId": id, "ok": ok, "message": "Access was denied."}),
    };
    s.areas.sync.signing_in.insert(id.clone());
    hear(&mut s, &told(false));
    assert!(s.areas.sync.signing_in.is_empty());
    assert!(notice(&s).1);
    assert!(s.areas.sync.said[&id].1.contains("denied"));
    hear(&mut s, &told(true));
    assert_eq!(notice(&s), ("Signed in", false));
}

#[test]
fn a_conflict_is_settled() {
    let mut s = mock_state();
    let conflict = s.areas.sync.conflicts[0].clone();
    conflicts::settle(&mut s, &conflict, ConflictChoice::KeepBoth);
    assert!(until(&mut s, |s| s.areas.sync.conflicts.is_empty()));
    quiet(&mut s);
    assert!(s.areas.sync.conflicts.is_empty() && s.areas.sync.busy.is_empty());
}

#[test]
fn a_pass_ends_and_says_so() {
    let mut s = mock_state();
    remotes::sync_now(&mut s, None);
    assert_eq!(s.areas.sync.light(), Light::Syncing);
    assert!(until(&mut s, |s| !s.areas.sync.asked));
    assert_eq!(notice(&s), ("Synced", false));
    quiet(&mut s);
    assert!(!s.areas.sync.syncing());
}

#[test]
fn many_events_ask_once_more_only() {
    let mut s = mock_state();
    quiet(&mut s);
    for _ in 0..50 {
        hear(&mut s, &EngineEvent::RemotesChanged);
    }
    assert!(s.areas.sync.reading && s.areas.sync.stale);
    quiet(&mut s);
    assert!(!s.areas.sync.reading && !s.areas.sync.stale);
}

#[test]
fn this_device_is_renamed() {
    let mut s = mock_state();
    s.form.set("sync.device", "Attic PC");
    devices::rename(&mut s);
    let named = |s: &State| s.areas.sync.devices.iter().any(|d| d.name == "Attic PC");
    assert!(until(&mut s, named));
}

#[test]
fn identities_are_kept_switched_and_checked() {
    let mut s = mock_state();
    assert!(until(&mut s, |s| s.areas.sync.identity.now.is_some()));
    let first = s.areas.sync.identity.now.clone().unwrap();
    s.form.set(identity::PROFILE, "Main");
    identity::keep_profile(&mut s);
    assert_eq!(s.ui.active_identity_profile.as_deref(), Some("Main"));

    s.form.set(identity::ID, "12");
    identity::save(&mut s);
    assert!(notice(&s).1 && !s.areas.sync.identity.busy);
    s.form.set(identity::PROFILE, "Broken");
    identity::keep_profile(&mut s);
    assert_eq!(s.ui.identity_profiles.len(), 1);

    s.form.set(identity::ID, first.steam_id64.clone());
    s.form.set(identity::NAME, "Someone");
    // Reading again leaves what is being typed.
    enter(&mut s);
    quiet(&mut s);
    assert_eq!(s.form.get(identity::NAME), "Someone");
    identity::save(&mut s);
    assert!(until(&mut s, |s| !s.areas.sync.identity.busy));
    assert_eq!(s.ui.active_identity_profile, None);

    super::identity::switch_profile(&mut s, "main");
    assert!(until(&mut s, |s| !s.areas.sync.identity.busy));
    let now = s.areas.sync.identity.now.clone().unwrap();
    assert_eq!(now.account_name, first.account_name);
    assert_eq!(s.ui.active_identity_profile.as_deref(), Some("Main"));
}

#[test]
fn a_new_steam_id_keeps_a_half_typed_name() {
    let mut s = mock_state();
    assert!(until(&mut s, |s| s.areas.sync.identity.now.is_some()));
    let before = s.form.get(identity::ID).to_string();
    s.form.set(identity::NAME, "Half");
    identity::regenerate(&mut s);
    s.answer_yes();
    assert!(until(&mut s, |s| !s.areas.sync.identity.busy));
    assert_ne!(s.form.get(identity::ID), before);
    assert_eq!(s.form.get(identity::NAME), "Half");
}

#[test]
fn the_welcome_is_for_an_empty_library_only() {
    let mut s = mock_state();
    welcome::offer(&mut s);
    quiet(&mut s);
    assert!(s.areas.sync.tour.is_none());
    // The page may be empty while the engine still knows games.
    s.games.clear();
    welcome::offer(&mut s);
    quiet(&mut s);
    assert!(s.areas.sync.tour.is_none());
    welcome::answered(&mut s, true, None);
    assert_eq!(s.areas.sync.tour, Some(0));
    s.areas.sync.tour = None;
    open_welcome(&mut s);
    assert_eq!(s.areas.sync.tour, Some(0));
    welcome::step(&mut s, 9);
    assert_eq!(s.areas.sync.tour, Some(3));
    welcome::finish(&mut s);
    assert!(s.areas.sync.tour.is_none() && s.ui.onboarding_complete);
}

#[test]
fn saves_of_a_refreshed_game_are_copied_and_sent() {
    let mut s = mock_state();
    let game = s.games.iter().find(|g| g.installed);
    let game = game.and_then(|g| g.record().parse().ok()).unwrap();
    import_existing_saves(&mut s, game);
    quiet(&mut s);
    assert!(!notice(&s).1);
}
