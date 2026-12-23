//! Ninety days of play, by day and game, and how many sync remotes are set up.

use std::collections::HashMap;

use rusqlite::{Connection, OpenFlags};

pub const DAYS: usize = 90;

#[derive(Default)]
pub struct Activity {
    /// Seconds per library id on each day, oldest first.
    pub days: Vec<HashMap<String, f32>>,
    /// The first and last days' dates, for the axis.
    pub labels: Vec<String>,
    pub remotes: usize,
}

fn open() -> Option<Connection> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    let db = std::path::PathBuf::from(local).join("dev.lapis.launcher-gpui/records.db");
    Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()
}

fn query(con: &Connection) -> rusqlite::Result<Activity> {
    let mut days = vec![HashMap::new(); DAYS];
    let mut rows = con.prepare(
        "SELECT CAST(julianday(date('now', 'localtime'))
                     - julianday(date(i.started_at, 'localtime')) AS INTEGER),
                s.game_id,
                SUM((julianday(i.ended_at) - julianday(i.started_at)) * 86400.0)
         FROM play_intervals i JOIN play_sessions s ON s.id = i.session_id
         GROUP BY 1, 2",
    )?;
    let found = rows.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<f64>>(2)?,
        ))
    })?;
    for (ago, game, seconds) in found.flatten() {
        if let Ok(ago) = usize::try_from(ago)
            && ago < DAYS
        {
            days[DAYS - 1 - ago].insert(game, seconds.unwrap_or(0.0) as f32);
        }
    }
    let label = |ago: usize| {
        con.query_row(
            "SELECT strftime('%m-%d', 'now', 'localtime', ?1)",
            [format!("-{ago} days")],
            |r| r.get::<_, String>(0),
        )
    };
    let labels = [89, 74, 59, 44, 29, 14, 0]
        .into_iter()
        .map(label)
        .collect::<rusqlite::Result<_>>()?;
    let remotes: i64 = con.query_row("SELECT COUNT(*) FROM sync_remotes", [], |r| r.get(0))?;
    Ok(Activity {
        days,
        labels,
        remotes: remotes.max(0) as usize,
    })
}

/// Empty when there is no installed launcher to read.
pub fn load() -> Activity {
    if std::env::var_os("LAPIS_TRIAL_MOCK").is_some() {
        return Activity::default();
    }
    open().and_then(|c| query(&c).ok()).unwrap_or_default()
}
