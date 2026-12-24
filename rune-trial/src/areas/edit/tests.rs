//! The Edit tab against the mock engine: nothing here touches a real library or folder.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::artwork::Slot;
use super::*;
use crate::engine::Engine;
use crate::form::Dialog;

const HOLLOW: &str = "Hollow Knight";
const CELESTE: &str = "Celeste";

fn mock_state() -> State {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    s.prefs.hud = false;
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    assert!(until(&mut s, |s| !s.entities.is_empty()));
    s
}

fn until(s: &mut State, done: impl Fn(&State) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        let engine = s.live.engine.as_ref();
        for news in engine.map(Engine::news).into_iter().flatten() {
            s.hear(news);
        }
        if done(s) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

fn open(s: &mut State, title: &str, part: Part) -> usize {
    let game = s.games.iter().position(|g| g.title == title).unwrap();
    s.go(Page::Game(game));
    go(s, game, part);
    game
}

fn entity<'a>(s: &'a State, title: &str) -> &'a GameEntity {
    s.entities.values().find(|e| e.title == title).unwrap()
}

fn question(s: &State) -> Option<&crate::form::Question> {
    match &s.dialog {
        Some(Dialog::Question(question)) => Some(question),
        _ => None,
    }
}

fn idle(s: &State) -> bool {
    s.areas.edit.busy.is_empty()
}

#[test]
fn details_are_saved_and_the_untouched_ones_stay_the_stores() {
    let mut s = mock_state();
    let game = open(&mut s, CELESTE, Part::Details);
    s.form.set("edit.description", "Mine");
    details::save_for_tests(&mut s, game);
    assert!(until(&mut s, |s| {
        entity(s, CELESTE).user.description.as_deref() == Some("Mine")
    }));
    assert!(entity(&s, CELESTE).user.developers.is_none());
    assert!(until(&mut s, idle));
    assert!(!details::dirty(&s), "a saved form has nothing left to save");
}

#[test]
fn news_from_the_engine_does_not_wipe_what_is_being_typed() {
    let mut s = mock_state();
    open(&mut s, CELESTE, Part::Details);
    s.form.set("edit.description", "Half a sentence");
    renew(&mut s);
    assert_eq!(s.form.get("edit.description"), "Half a sentence");
}

#[test]
fn a_picture_is_set_and_given_back_to_the_store() {
    let mut s = mock_state();
    let game = open(&mut s, CELESTE, Part::Artwork);
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("cover.png");
    image::RgbaImage::new(4, 6).save(&file).unwrap();
    let source = file.display().to_string();
    artwork::set(&mut s, game, Slot::Cover, Some(source));
    assert!(until(&mut s, |s| entity(s, CELESTE).user.cover.is_some()
        && idle(s)));
    artwork::set(&mut s, game, Slot::Cover, None);
    assert!(until(&mut s, |s| entity(s, CELESTE).user.cover.is_none()
        && idle(s)));
}

#[test]
fn a_file_that_is_no_picture_is_refused() {
    let mut s = mock_state();
    let game = open(&mut s, CELESTE, Part::Artwork);
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("cover.png");
    std::fs::write(&file, "not a picture").unwrap();
    artwork::set(&mut s, game, Slot::Cover, Some(file.display().to_string()));
    assert!(until(&mut s, idle));
    assert!(entity(&s, CELESTE).user.cover.is_none());
    assert!(s.live.notice.as_ref().is_some_and(|n| n.bad));
}

#[test]
fn an_uninstall_shows_its_plan_and_asks_gravely() {
    let mut s = mock_state();
    let game = open(&mut s, CELESTE, Part::Removal);
    removal::ask(&mut s, game);
    assert!(
        question(&s).is_none(),
        "nothing to agree to before the plan is in"
    );
    assert!(until(&mut s, removal::planned));
    removal::ask(&mut s, game);
    let asked = question(&s).expect("a question");
    assert!(asked.grave);
    let folder = entity(&s, CELESTE).install_dir.clone().unwrap();
    assert!(
        asked.detail.contains(&folder.display().to_string()),
        "{}",
        asked.detail
    );
    assert!(
        entity(&s, CELESTE).install_dir.is_some(),
        "asking deletes nothing"
    );
    s.answer_yes();
    assert!(until(&mut s, |s| entity(s, CELESTE).install_dir.is_none()));
}

#[test]
fn a_running_game_is_not_uninstalled() {
    let mut s = mock_state();
    let game = open(&mut s, CELESTE, Part::Removal);
    assert!(until(&mut s, removal::planned));
    removal::ask(&mut s, game);
    // It starts while the question is open.
    let id = entity(&s, CELESTE).id.to_string();
    s.entities.get_mut(&id).unwrap().state = lapis_domain::GameState::Running;
    s.answer_yes();
    assert!(idle(&s), "nothing was sent");
    assert!(s.live.notice.as_ref().is_some_and(|n| n.bad));
    removal::ask(&mut s, game);
    assert!(question(&s).is_none());
}

#[test]
fn removing_everything_never_allows_a_folder_the_player_added() {
    let mut s = mock_state();
    let game = open(&mut s, HOLLOW, Part::Removal);
    let all = removal::everything(entity(&s, HOLLOW));
    assert!(all.files && all.saves && all.remove_record);
    assert!(!all.allow_adopted);
    removal::choose(&mut s, game, all);
    assert!(until(&mut s, removal::planned));
    removal::ask(&mut s, game);
    assert!(question(&s).is_none(), "not before the player allows it");
    let mut allowed = removal::everything(entity(&s, HOLLOW));
    allowed.allow_adopted = true;
    removal::choose(&mut s, game, allowed);
    assert!(until(&mut s, removal::planned));
    removal::ask(&mut s, game);
    assert!(question(&s).is_some());
}

#[test]
fn a_dlc_is_switched_and_follows_its_install_again() {
    let mut s = mock_state();
    let owner = s.entities.values().find(|e| !e.dlc.is_empty()).cloned();
    let owner = owner.expect("a mock game with DLC");
    let game = open(&mut s, &owner.title, Part::Dlc);
    let item = owner.dlc[0].clone();
    let id = item.canonical_id.unwrap().to_string();
    let title = owner.title.clone();
    let turn = !item.active;
    dlc::set(&mut s, game, id.clone(), item.name.clone(), Some(turn));
    assert!(until(&mut s, |s| {
        let now = &entity(s, &title).dlc[0];
        idle(s) && now.active_override == Some(turn) && now.active == turn
    }));
    dlc::set(&mut s, game, id, item.name, None);
    assert!(until(&mut s, |s| {
        idle(s) && entity(s, &title).dlc[0].active_override.is_none()
    }));
}

#[test]
fn an_update_records_the_saves_and_comes_from_the_server() {
    let mut s = mock_state();
    let game = open(&mut s, HOLLOW, Part::Version);
    let mut game_now = entity(&s, HOLLOW).clone();
    let request = update::request(&game_now).unwrap();
    assert_eq!(request.source.kind, lapis_domain::GameSourceKind::Server);
    assert_eq!(Some(request.destination), game_now.install_dir);
    // A depot is never taken, not even when it is the only source left.
    for source in &mut game_now.sources {
        source.kind = lapis_domain::GameSourceKind::Depot;
    }
    assert!(update::request(&game_now).is_err());
    update::start(&mut s, game);
    assert!(until(&mut s, |s| idle(s) && s.job(&s.games[game]).is_some()));
}

#[test]
fn a_running_game_is_not_updated() {
    let s = mock_state();
    let mut game = entity(&s, HOLLOW).clone();
    game.state = lapis_domain::GameState::Running;
    assert!(update::request(&game).is_err());
}

#[test]
fn a_folder_is_unlinked_without_asking_for_its_files() {
    let mut s = mock_state();
    let game = open(&mut s, HOLLOW, Part::Place);
    place::set_folder(&mut s, game, None);
    assert!(until(&mut s, |s| idle(s)
        && entity(s, HOLLOW).install_dir.is_none()));
    assert_eq!(s.form.get("edit.folder"), "");
}

#[test]
fn a_game_is_linked_to_another_store_page() {
    let mut s = mock_state();
    let game = open(&mut s, HOLLOW, Part::Place);
    relink::link(&mut s, game, "steam:1030300".into());
    assert!(until(&mut s, |s| {
        idle(s) && entity(s, HOLLOW).canonical_id.to_string() == "steam:1030300"
    }));
    assert!(question(&s).is_some(), "offers the new page's details");
}

#[test]
fn store_ids_are_read_from_ids_and_addresses() {
    let read = |text: &str| relink::typed_id(text);
    assert_eq!(read(" steam:504230 ").as_deref(), Some("steam:504230"));
    let page = "https://store.steampowered.com/app/504230/Celeste/";
    assert_eq!(read(page).as_deref(), Some("steam:504230"));
    assert_eq!(read("https://store.steampowered.com/app/x"), None);
    assert_eq!(read("Celeste"), None);
    assert_eq!(read("Ratchet & Clank: Rift Apart"), None);
}

#[test]
fn sizes_read_as_people_write_them() {
    assert_eq!(size(0), "0 bytes");
    assert_eq!(size(999), "999 bytes");
    assert_eq!(size(1_500), "1.5 KB");
    assert_eq!(size(9_400_000_000), "9.4 GB");
}

#[test]
fn a_hidden_game_only_turns_up_when_searched_for() {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    let meta = crate::meta::Meta {
        hidden: true,
        ..Default::default()
    };
    s.games[0].meta = Arc::new(meta);
    assert!(!s.visible().contains(&0));
    s.query = rune::TextEdit::new(s.games[0].title.clone());
    assert!(s.visible().contains(&0));
}
