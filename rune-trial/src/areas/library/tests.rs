use std::sync::Arc;
use std::time::{Duration, Instant};

use super::details::Change;
use super::{bulk, choose, details, front, keys, memo, palette};
use crate::engine::Engine;
use crate::logic::filter::{LibraryFilter, LibrarySort};
use crate::logic::shelves::SmartShelf;
use crate::state::{Page, State};

/// The mock library with its engine, once the engine has said what it holds.
fn ready() -> State {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    assert!(until(&mut s, |s| !s.entities.is_empty()));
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

/// Places of the games the engine has a record of.
fn known(s: &State) -> Vec<usize> {
    let has = |i: &usize| s.entities.contains_key(s.games[*i].record());
    (0..s.games.len()).filter(has).collect()
}

#[test]
fn a_favourite_lives_with_the_engine() {
    let mut s = ready();
    let game = known(&s)[0];
    let was = s.favourite(game);
    s.toggle_favourite(game);
    assert!(until(&mut s, |s| s.favourite(game) != was));
    let entity = s.entity(game).unwrap();
    let input = crate::logic::user_details::user_details_input(entity);
    assert_eq!(input.favorite, !was);
    assert!(s.prefs.favourites.is_empty());
    s.toggle_favourite(game);
    assert!(until(&mut s, |s| s.favourite(game) == was));
}

#[test]
fn old_favourites_move_to_the_engine_once() {
    let mut s = ready();
    let game = *known(&s).iter().find(|&&i| !s.favourite(i)).unwrap();
    let id = s.games[game].id.clone();
    s.prefs.favourites = [id, "demo-0".to_string()].into();
    details::move_favourites(&mut s);
    assert!(until(&mut s, |s| s.prefs.favourites.len() == 1));
    // What the engine has no record of stays in the old list.
    assert!(s.prefs.favourites.contains("demo-0"));
    assert!(s.favourite(game));
}

#[test]
fn a_change_to_many_games_keeps_their_other_details() {
    let mut s = ready();
    let games = known(&s);
    let records: Vec<String> = games
        .iter()
        .map(|&i| s.games[i].record().to_string())
        .collect();
    let tag = Change::Tag("couch".into());
    details::change(&mut s, records.clone(), tag, false);
    let tagged = |s: &State| {
        let index = memo::index(s);
        let has = |i: &usize| index.facts[*i].tags.iter().any(|t| t == "couch");
        known(s).iter().all(has)
    };
    assert!(until(&mut s, tagged));
    details::change(&mut s, records, Change::Hidden(true), false);
    assert!(until(&mut s, |s| known(s)
        .iter()
        .all(|&i| memo::index(s).facts[i].hidden)));
    assert!(tagged(&s));
    // Hidden games leave the library and Home, and the Hidden filter has them.
    let hidden = known(&s).len();
    assert_eq!(memo::shown(&s).len(), s.games.len() - hidden);
    assert_eq!(front::front(&s).all.len(), s.games.len() - hidden);
    choose::filter(&mut s, LibraryFilter::Hidden);
    assert_eq!(memo::shown(&s).len(), hidden);
}

#[test]
fn what_shows_is_worked_out_again_only_when_something_changed() {
    let mut s = ready();
    let first = memo::shown(&s);
    assert!(std::rc::Rc::ptr_eq(&first, &memo::shown(&s)));
    s.query = rune::TextEdit::new("neon".to_string());
    let found = memo::shown(&s);
    assert_eq!(found.len(), 1);
    assert_eq!(s.games[found[0]].title, "Neon Orchard");
    choose::reset(&mut s);
    assert_eq!(memo::shown(&s).len(), first.len());
}

#[test]
fn a_saved_filter_brings_everything_back() {
    let mut s = ready();
    choose::filter(&mut s, LibraryFilter::Installed);
    choose::sort(&mut s, LibrarySort::OnDisk);
    choose::shelf(&mut s, SmartShelf::Unplayed);
    choose::query(&mut s, |q| q.favorites_only = true);
    s.query = rune::TextEdit::new("tide".to_string());
    s.form.set(choose::NAME_FIELD, "Small ones");
    choose::save_filter(&mut s);
    assert_eq!(s.ui.library_saved_filters.len(), 1);
    let id = s.ui.library_saved_filters[0].id.clone();
    choose::reset(&mut s);
    choose::sort(&mut s, LibrarySort::Title);
    choose::apply_filter(&mut s, &id);
    assert!(s.library_filter() == LibraryFilter::Installed);
    assert_eq!(s.ui.library_sort, LibrarySort::OnDisk.as_str());
    assert!(s.areas.library.shelf == SmartShelf::Unplayed);
    assert!(s.ui.library_query.favorites_only);
    assert_eq!(s.query.text, "tide");
    choose::drop_filter(&mut s, &id);
    assert!(s.ui.library_saved_filters.is_empty());
}

#[test]
fn the_rails_installed_page_leaves_the_stored_filter_alone() {
    let mut s = ready();
    choose::filter(&mut s, LibraryFilter::Favorites);
    s.open_library(true);
    assert!(s.library_filter() == LibraryFilter::Installed);
    assert!(memo::shown(&s).iter().all(|&i| s.games[i].installed));
    s.open_library(false);
    assert!(s.library_filter() == LibraryFilter::Favorites);
}

#[test]
fn shift_chooses_a_range_and_ctrl_single_games() {
    let mut s = ready();
    let shown = memo::shown(&s);
    bulk::toggle(&mut s, shown[1]);
    bulk::extend(&mut s, shown[4]);
    assert_eq!(s.areas.library.selected.len(), 4);
    bulk::toggle(&mut s, shown[2]);
    assert_eq!(s.areas.library.selected.len(), 3);
    bulk::everything(&mut s);
    assert_eq!(s.areas.library.selected.len(), shown.len());
    bulk::clear(&mut s);
    assert!(s.areas.library.selected.is_empty());
}

#[test]
fn the_cursor_stays_among_the_games_shown() {
    let mut s = ready();
    let last = memo::shown(&s).len() - 1;
    s.areas.library.columns.set(4);
    assert_eq!(keys::move_cursor(&mut s, 1), Some(0));
    assert_eq!(keys::move_cursor(&mut s, 4), Some(4));
    assert_eq!(keys::move_cursor(&mut s, -1), Some(3));
    // Up from the first row stays in its column.
    assert_eq!(keys::move_cursor(&mut s, -4), Some(3));
    assert_eq!(keys::move_cursor(&mut s, isize::MAX), Some(last));
    assert_eq!(keys::move_cursor(&mut s, 4), Some(last));
    s.query = rune::TextEdit::new("no such game at all".to_string());
    assert_eq!(keys::move_cursor(&mut s, 1), None);
    assert!(keys::cursor(&s).is_none());
}

#[test]
fn pins_keep_their_order_and_show_on_home() {
    let mut s = ready();
    let records: Vec<String> = [3, 1]
        .iter()
        .map(|&i: &usize| s.games[i].record().to_string())
        .collect();
    choose::pin(&mut s, &records[..1], true);
    choose::pin(&mut s, &records, true);
    assert_eq!(s.ui.pinned_games, records);
    assert_eq!(front::front(&s).pinned, [3, 1]);
    choose::pin(&mut s, &records[..1], false);
    assert_eq!(front::front(&s).pinned, [1]);
}

#[test]
fn an_uninstall_of_many_asks_first_and_says_what_goes() {
    let mut s = ready();
    bulk::everything(&mut s);
    let before = s.entities.len();
    bulk::uninstall(&mut s);
    assert!(s.dialog.is_some());
    s.close_dialog();
    assert_eq!(s.entities.len(), before);
    assert!(!s.areas.library.selected.is_empty());
}

#[test]
fn the_palette_finds_games_pages_and_settings() {
    let mut s = ready();
    let labels = |s: &mut State, words: &str| -> Vec<String> {
        s.palette_query = rune::TextEdit::new(words.to_string());
        palette::entries(s)
            .iter()
            .map(|e| e.label.clone())
            .collect()
    };
    assert!(!labels(&mut s, "").is_empty());
    let found = labels(&mut s, "ember");
    assert!(found.iter().any(|l| l == "Ember Tide"), "{found:?}");
    assert!(labels(&mut s, "zzqqxx").is_empty());
    labels(&mut s, "discord");
    let first = palette::entries(&s)[0].command;
    palette::run(&mut s, first);
    assert!(s.page != Page::Home);
}

#[test]
fn a_thousand_games_filter_quickly() {
    let mut s = ready();
    let some = std::mem::take(&mut s.games);
    s.games = (0..200).flat_map(|_| some.iter().cloned()).collect();
    s.areas.library.memo.forget();
    memo::index(&s);
    let start = Instant::now();
    for words in ["n", "ne", "neo", "neon", "neon o"] {
        s.query = rune::TextEdit::new(words.to_string());
        memo::shown(&s);
    }
    let each = start.elapsed() / 5;
    println!("{} games: {each:?} a letter", s.games.len());
    // A debug build on a busy machine; it only has to be nowhere near a stall.
    assert!(each < Duration::from_millis(250), "{each:?}");
}
