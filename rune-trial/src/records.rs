//! One game's achievements and play sessions, read when its page first needs them.

use rune::Pixels;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;

use crate::art;
use crate::extensions::data_dir;

const SESSIONS: u32 = 12;

pub struct Achievement {
    pub name: String,
    pub description: String,
    pub hidden: bool,
    /// Share of all players who have it, in percent.
    pub rarity: Option<f32>,
    pub icon: Option<Pixels>,
}

pub struct Session {
    pub started: String,
    pub seconds: u64,
}

#[derive(Default)]
pub struct Records {
    /// The library id these belong to.
    pub game: String,
    /// The commonest first.
    pub achievements: Vec<Achievement>,
    pub sessions: Vec<Session>,
}

fn achievements(con: &Connection, game: &str) -> rusqlite::Result<Vec<Achievement>> {
    let mut rows =
        con.prepare("SELECT document FROM achievements WHERE game_id = ?1 ORDER BY position")?;
    let media = data_dir().map(|d| d.join("media")).unwrap_or_default();
    let found = rows.query_map([game], |r| r.get::<_, String>(0))?;
    let mut list: Vec<Achievement> = found
        .flatten()
        .filter_map(|document| serde_json::from_str::<Value>(&document).ok())
        .map(|d| Achievement {
            name: d["name"].as_str().unwrap_or_default().into(),
            description: d["description"].as_str().unwrap_or_default().into(),
            hidden: d["hidden"].as_bool().unwrap_or(false),
            rarity: d["globalPercent"].as_f64().map(|p| p as f32),
            icon: d["icon"]["localPath"].as_str().and_then(|path| {
                let img = art::open(&media.join(path))?.thumbnail(64, 64).into_rgba8();
                let (w, h) = img.dimensions();
                Some(Pixels::from_rgba(w, h, img.into_raw()))
            }),
        })
        .collect();
    list.sort_by(|a, b| b.rarity.unwrap_or(0.0).total_cmp(&a.rarity.unwrap_or(0.0)));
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

/// Empty when there is no installed launcher to read.
pub fn load(game: &str) -> Records {
    let mut records = Records {
        game: game.into(),
        ..Records::default()
    };
    let con = data_dir()
        .filter(|_| std::env::var_os("LAPIS_TRIAL_MOCK").is_none())
        .and_then(|d| {
            Connection::open_with_flags(d.join("records.db"), OpenFlags::SQLITE_OPEN_READ_ONLY).ok()
        });
    // A game id carries the copy number that `LAPIS_TRIAL_COPIES` adds.
    let id = game.rsplit_once('-').map_or(game, |(id, _)| id);
    if let Some(con) = con {
        records.achievements = achievements(&con, id).unwrap_or_default();
        records.sessions = sessions(&con, id).unwrap_or_default();
    }
    records
}
