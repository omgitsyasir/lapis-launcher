//! The library as the filters see it, and the list they leave. Both are worked out when
//! something they depend on has changed, not each time a page is drawn.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use chrono::{NaiveDate, TimeDelta, Utc};
use lapis_domain::GameState;

use super::{front, palette};
use crate::data::Game;
use crate::logic::facts::{Facts, Row};
use crate::logic::filter::{self, LibraryFilter, LibrarySort};
use crate::logic::query::{LibraryFacets, LibraryQuery};
use crate::logic::search::{SearchScope, score_game};
use crate::logic::shelves::{SmartShelf, collect_tag_shelves};
use crate::state::State;

/// One entry for every game of the pages, in their order.
pub struct Index {
    pub facts: Vec<Rc<Facts>>,
    /// The first place of each record id among the games.
    places: HashMap<String, usize>,
    facets: OnceCell<LibraryFacets>,
    tags: OnceCell<Vec<(String, usize)>>,
}

impl Index {
    pub fn place(&self, record: &str) -> Option<usize> {
        self.places.get(record).copied()
    }

    /// What the filter panel offers.
    pub fn facets(&self) -> &LibraryFacets {
        self.facets
            .get_or_init(|| LibraryFacets::collect(self.facts.iter().map(Rc::as_ref)))
    }

    /// Every tag with its count, the commonest first.
    pub fn tags(&self) -> &[(String, usize)] {
        self.tags
            .get_or_init(|| collect_tag_shelves(self.facts.iter().map(Rc::as_ref)))
    }
}

/// Everything the shown list depends on.
#[derive(PartialEq, Clone)]
pub struct Key {
    turn: u64,
    text: String,
    filter: LibraryFilter,
    shelf: SmartShelf,
    sort: LibrarySort,
    natural: bool,
    scope: SearchScope,
    query: LibraryQuery,
    pinned: Vec<String>,
    favourites: usize,
    running: Vec<String>,
}

#[derive(Default)]
pub struct Memo {
    index: RefCell<Option<Rc<Index>>>,
    shown: RefCell<Option<(Key, Rc<[usize]>)>>,
    pub palette: RefCell<Option<(palette::Key, Rc<[palette::Entry]>)>>,
    pub front: RefCell<Option<(front::Key, Rc<front::Front>)>>,
    /// Counts the times the library changed.
    turn: Cell<u64>,
}

impl Memo {
    pub fn forget(&self) {
        self.index.take();
        self.turn.set(self.turn.get() + 1);
    }

    pub fn turn(&self) -> u64 {
        self.turn.get()
    }
}

/// What a game says of itself, for one the engine has no record of.
fn stand_in(game: &Game) -> Facts {
    let list = |text: &str, by: &str| -> Vec<String> {
        text.split(by)
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(String::from)
            .collect()
    };
    let released = NaiveDate::parse_from_str(&game.meta.released, "%Y-%m-%d").ok();
    let year = || NaiveDate::from_ymd_opt(game.year.parse().ok()?, 1, 1);
    let platforms = [
        (game.meta.windows, "windows"),
        (game.meta.mac, "macos"),
        (game.meta.linux, "linux"),
    ];
    Facts {
        title: game.title.clone(),
        sort_key: game.title.to_lowercase(),
        developers: list(&game.developer, ","),
        publishers: list(&game.meta.publisher, ","),
        genres: list(&game.genres, "·"),
        tags: game.meta.tags.clone(),
        platforms: platforms
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, name)| name.to_string())
            .collect(),
        state: if game.installed {
            GameState::Installed
        } else {
            GameState::Catalog
        },
        seconds: game.seconds,
        last_played: game.days_ago.map(|days| Utc::now() - TimeDelta::days(days)),
        released: released.or_else(year),
        size: game.size_gb.map(|gb| (gb * 1e9) as u64),
        ..Facts::default()
    }
}

pub fn index(s: &State) -> Rc<Index> {
    let memo = &s.areas.library.memo;
    if let Some(index) = memo.index.borrow().as_ref()
        && index.facts.len() == s.games.len()
    {
        return index.clone();
    }
    // `LAPIS_TRIAL_COPIES` shows a record many times; the copies share its facts.
    let mut made: HashMap<&str, Rc<Facts>> = HashMap::with_capacity(s.entities.len());
    let facts = s.games.iter().map(|game| {
        let fresh = || match s.entities.get(game.record()) {
            Some(entity) => {
                let mut facts = Facts::of(entity);
                // Store tags come from the store's page, which the record does not hold.
                for tag in &game.meta.tags {
                    if !facts.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
                        facts.tags.push(tag.clone());
                    }
                }
                Rc::new(facts)
            }
            None => Rc::new(stand_in(game)),
        };
        made.entry(game.record()).or_insert_with(fresh).clone()
    });
    let facts = facts.collect();
    let mut places = HashMap::with_capacity(s.games.len());
    for (at, game) in s.games.iter().enumerate() {
        places.entry(game.record().to_string()).or_insert(at);
    }
    let index = Rc::new(Index {
        facts,
        places,
        facets: OnceCell::new(),
        tags: OnceCell::new(),
    });
    *memo.index.borrow_mut() = Some(index.clone());
    index
}

/// A game's facts with its run, conflict, pin and favourite.
pub fn row<'a>(s: &State, index: &'a Index, game: usize) -> Option<Row<'a>> {
    let facts = index.facts.get(game)?;
    let shown = s.games.get(game)?;
    let conflict = facts
        .id
        .is_some_and(|id| s.areas.library.conflicts.contains(&id));
    Some(Row {
        running: s.live.runs.contains_key(shown.record()) || facts.state.is_running(),
        conflict: conflict || facts.sync == lapis_domain::GameSyncKind::Conflict,
        pinned: s.ui.pinned_games.iter().any(|p| p == shown.record()),
        favourite: facts.favourite || s.prefs.favourites.contains(&shown.id),
        facts,
    })
}

fn key(s: &State) -> Key {
    let store = &s.areas.library;
    let mut running: Vec<String> = s.live.runs.keys().cloned().collect();
    running.sort_unstable();
    Key {
        turn: store.memo.turn.get(),
        text: s.query.text.trim().to_string(),
        filter: s.library_filter(),
        shelf: store.shelf.clone(),
        sort: LibrarySort::from_pref(&s.ui.library_sort),
        natural: s.ui.library_sort_asc,
        scope: SearchScope::from_pref(&s.ui.library_search_scope),
        query: s.ui.library_query.clone(),
        pinned: s.ui.pinned_games.clone(),
        favourites: s.prefs.favourites.len(),
        running,
    }
}

/// The games the library page shows, in order.
pub fn shown(s: &State) -> Rc<[usize]> {
    let memo = &s.areas.library.memo;
    let index = index(s);
    let key = key(s);
    if let Some((old, list)) = memo.shown.borrow().as_ref()
        && *old == key
    {
        return list.clone();
    }
    let list = select(s, &index, &key);
    *memo.shown.borrow_mut() = Some((key, list.clone()));
    list
}

fn select(s: &State, index: &Index, key: &Key) -> Rc<[usize]> {
    let now = Utc::now();
    let hidden_too = key.filter == LibraryFilter::Hidden || key.shelf == SmartShelf::Hidden;
    let mut list: Vec<usize> = (0..index.facts.len())
        .filter(|&i| {
            let Some(row) = row(s, index, i) else {
                return false;
            };
            (hidden_too || !row.facts.hidden)
                && filter::admits(key.filter, &row)
                && key.shelf.matches(&row, now)
                && key.query.matches(&row)
                && (key.text.is_empty() || score_game(row.facts, &key.text, key.scope).is_some())
        })
        .collect();
    let facts = |i: usize| &index.facts[i];
    list.sort_by(|&a, &b| filter::compare(facts(a), facts(b), key.sort, key.natural));
    list.into()
}
