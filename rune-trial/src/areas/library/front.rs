//! What Home shows, worked out when the library changes. Hidden games stay out of it.

use std::cmp::Reverse;
use std::rc::Rc;

use super::memo;
use crate::logic::facts::Row;
use crate::state::State;

/// How many games take turns on the featured card.
pub const FEATURED: usize = 10;
/// More than the widest window fits in a row.
const ROW: usize = 12;

/// Indexes into the library.
#[derive(Default)]
pub struct Front {
    /// Every game that is not hidden, in the library's order.
    pub all: Vec<usize>,
    /// Running, then installed, then favourites, then the rest.
    pub featured: Vec<usize>,
    /// Running, then the last played.
    pub recent: Vec<usize>,
    pub pinned: Vec<usize>,
    /// The ones whose details came in last.
    pub new: Vec<usize>,
    pub rated: Vec<usize>,
}

#[derive(PartialEq)]
pub struct Key {
    turn: u64,
    games: usize,
    favourites: usize,
    pinned: Vec<String>,
    running: Vec<String>,
}

pub fn front(s: &State) -> Rc<Front> {
    let memo = &s.areas.library.memo;
    let mut running: Vec<String> = s.live.runs.keys().cloned().collect();
    running.sort_unstable();
    let key = Key {
        turn: memo.turn(),
        games: s.games.len(),
        favourites: s.prefs.favourites.len(),
        pinned: s.ui.pinned_games.clone(),
        running,
    };
    if let Some((old, front)) = memo.front.borrow().as_ref()
        && *old == key
    {
        return front.clone();
    }
    let front = Rc::new(build(s));
    *memo.front.borrow_mut() = Some((key, front.clone()));
    front
}

fn build(s: &State) -> Front {
    let index = memo::index(s);
    let rows: Vec<(usize, Row)> = (0..s.games.len())
        .filter_map(|i| Some((i, memo::row(s, &index, i)?)))
        .filter(|(_, row)| !row.facts.hidden)
        .collect();
    let take = |mut rows: Vec<(usize, Row)>, by: fn(&Row) -> Reverse<i64>, count| {
        rows.sort_by(|(_, a), (_, b)| {
            by(a)
                .cmp(&by(b))
                .then_with(|| a.facts.sort_key.cmp(&b.facts.sort_key))
        });
        rows.truncate(count);
        rows.into_iter().map(|(i, _)| i).collect::<Vec<_>>()
    };
    let only = |keep: fn(&Row) -> bool| -> Vec<(usize, Row)> {
        rows.iter().filter(|(_, row)| keep(row)).copied().collect()
    };
    let played = |row: &Row| {
        if row.running {
            return Reverse(i64::MAX);
        }
        Reverse(row.facts.last_played.map_or(i64::MIN, |at| at.timestamp()))
    };
    let fetched = |row: &Row| {
        let day = row.facts.fetched.map(|at| at.timestamp());
        Reverse(day.unwrap_or(i64::MIN))
    };
    // Each group in turn, the last played first within it.
    let group = |row: &Row| {
        if row.running {
            0
        } else if crate::logic::filter::is_installed_state(row.facts.state) {
            1
        } else if row.favourite {
            2
        } else {
            3
        }
    };
    let mut featured = rows.clone();
    featured.sort_by_key(|(i, row)| (group(row), played(row), *i));
    let mut pinned = only(|row| row.pinned);
    // In the order they were pinned.
    let place = |i: usize| {
        s.ui.pinned_games
            .iter()
            .position(|p| p == s.games[i].record())
    };
    pinned.sort_by_key(|(i, _)| place(*i));
    Front {
        all: rows.iter().map(|(i, _)| *i).collect(),
        featured: featured.iter().take(FEATURED).map(|(i, _)| *i).collect(),
        recent: take(
            only(|row| row.running || row.facts.last_played.is_some()),
            played,
            ROW * 2,
        ),
        pinned: pinned.into_iter().take(ROW).map(|(i, _)| i).collect(),
        new: take(only(|row| row.facts.fetched.is_some()), fetched, ROW),
        rated: take(
            only(|row| row.facts.rating.is_some()),
            |row| Reverse(row.facts.rating.unwrap_or(0).into()),
            ROW,
        ),
    }
}
