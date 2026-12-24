//! One game's achievements and play sessions, read when its page first needs them.

mod details;

use rune::Pixels;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;

use crate::art;
use crate::extensions::data_dir;
use crate::state::State;

const SESSIONS: u32 = 12;
/// Icons are drawn at 52, so this stays sharp on a denser screen.
const ICON: u32 = 96;

#[derive(Default)]
pub struct Achievement {
    pub name: String,
    pub description: String,
    pub hidden: bool,
    /// Share of all players who have it, in percent.
    pub rarity: Option<f32>,
    pub icon: Option<Pixels>,
    pub unlocked: bool,
    /// The local date and time, when that is known.
    pub unlocked_at: Option<String>,
    /// How far a counted one is: now and in all.
    pub steps: Option<(u32, u32)>,
}

/// Which ones are listed.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Which {
    #[default]
    All,
    Unlocked,
    Locked,
    Hidden,
}

pub struct Session {
    pub started: String,
    pub seconds: u64,
}

#[derive(Default)]
pub struct Records {
    /// The library id these belong to.
    pub game: String,
    /// Something changed since they were read.
    pub stale: bool,
    /// The unlocked ones first, then the commonest.
    pub achievements: Vec<Achievement>,
    pub sessions: Vec<Session>,
    /// Which of them the page lists, and the one shown large.
    pub which: Which,
    pub zoomed: usize,
}

impl Records {
    pub fn of(game: &str) -> Self {
        Self {
            game: game.into(),
            ..Self::default()
        }
    }

    pub fn unlocked(&self) -> usize {
        self.achievements.iter().filter(|a| a.unlocked).count()
    }
}

/// Reads them off the window's thread; an answer for a game no longer shown is dropped.
pub fn read(s: &mut State, game: String) {
    let take = |s: &mut State, records: Records| {
        if s.records.game == records.game {
            // A reread leaves the page as the player set it.
            let (which, zoomed) = (s.records.which, s.records.zoomed);
            s.records = Records {
                which,
                zoomed,
                ..records
            };
        }
    };
    if std::env::var_os("LAPIS_TRIAL_MOCK").is_some() || cfg!(test) {
        details::read(s, game, take);
    } else {
        s.aside(move || load(&game), take);
    }
}

fn icon(path: Option<&std::path::Path>) -> Option<Pixels> {
    let img = art::open(path?)?.thumbnail(ICON, ICON).into_rgba8();
    let (w, h) = img.dimensions();
    Some(Pixels::from_rgba(w, h, img.into_raw()))
}

/// The unlocked ones first, newest first, then the commonest.
fn sort(list: &mut [Achievement]) {
    list.sort_by(|a, b| {
        let newest = b.unlocked_at.cmp(&a.unlocked_at);
        let common = b.rarity.unwrap_or(0.0).total_cmp(&a.rarity.unwrap_or(0.0));
        b.unlocked.cmp(&a.unlocked).then(newest).then(common)
    });
}

fn achievements(con: &Connection, game: &str) -> rusqlite::Result<Vec<Achievement>> {
    // Every device reports for itself: the first unlock and the highest count hold.
    let mut rows = con.prepare(
        "SELECT a.document,
                strftime('%Y-%m-%d  %H:%M', MIN(julianday(u.unlocked_at)), 'localtime'),
                MAX(u.[current]), MAX(u.[max])
         FROM achievements a
         LEFT JOIN achievement_unlocks u ON u.game_id = a.game_id AND u.api_name = a.api_name
         WHERE a.game_id = ?1
         GROUP BY a.game_id, a.api_name
         ORDER BY a.position",
    )?;
    let media = data_dir().map(|d| d.join("media")).unwrap_or_default();
    let found = rows.query_map([game], |r| {
        let steps = r.get::<_, Option<u32>>(2)?.zip(r.get(3)?);
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<String>>(1)?,
            steps,
        ))
    })?;
    let mut list: Vec<Achievement> = found
        .flatten()
        .filter_map(|(text, at, steps)| {
            Some((serde_json::from_str::<Value>(&text).ok()?, at, steps))
        })
        .map(|(d, unlocked_at, steps)| {
            let unlocked = unlocked_at.is_some();
            let path = |key: &str| d[key]["localPath"].as_str().map(|p| media.join(p));
            let picture = if unlocked {
                path("icon")
            } else {
                path("iconLocked").or_else(|| path("icon"))
            };
            Achievement {
                name: d["name"].as_str().unwrap_or_default().into(),
                description: d["description"].as_str().unwrap_or_default().into(),
                hidden: d["hidden"].as_bool().unwrap_or(false),
                rarity: d["globalPercent"].as_f64().map(|p| p as f32),
                icon: icon(picture.as_deref()),
                unlocked,
                unlocked_at,
                steps,
            }
        })
        .collect();
    sort(&mut list);
    Ok(list)
}

fn sessions(con: &Connection, game: &str) -> rusqlite::Result<Vec<Session>> {
    let mut rows = con.prepare(
        "SELECT strftime('%Y-%m-%d  %H:%M', started_at, 'localtime'),
                (julianday(ended_at) - julianday(started_at)) * 86400.0
         FROM play_sessions
         WHERE game_id = ?1 AND ended_at IS NOT NULL
         ORDER BY julianday(started_at) DESC LIMIT ?2",
    )?;
    let found = rows.query_map(rusqlite::params![game, SESSIONS], |r| {
        Ok(Session {
            started: r.get(0)?,
            seconds: r.get::<_, Option<f64>>(1)?.unwrap_or(0.0).max(0.0) as u64,
        })
    })?;
    found.collect()
}

/// Empty when there is no library to read.
fn load(game: &str) -> Records {
    let mut records = Records::of(game);
    let path = data_dir().filter(|_| !crate::mode::mocked());
    let con = path
        .map(|d| d.join("records.db"))
        .and_then(|p| Connection::open_with_flags(p, OpenFlags::SQLITE_OPEN_READ_ONLY).ok());
    // A game id carries the copy number that `LAPIS_TRIAL_COPIES` adds.
    let id = game.rsplit_once('-').map_or(game, |(id, _)| id);
    if let Some(con) = con {
        records.achievements = achievements(&con, id).unwrap_or_default();
        records.sessions = sessions(&con, id).unwrap_or_default();
    }
    records
}

#[cfg(test)]
#[path = "records_tests.rs"]
mod tests;
