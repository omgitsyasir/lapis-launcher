//! Reads the installed launcher's library, read-only: names, playtime and cached art.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};
use serde_json::Value;

use crate::data::Entry;
use crate::extensions::data_dir;
use crate::meta::Meta;
use crate::own_layer;

/// The installed library, most recently played first. `None` when there is none to read.
pub fn library() -> Option<Vec<Entry>> {
    if std::env::var_os("LAPIS_TRIAL_MOCK").is_some() {
        return None;
    }
    let dir = data_dir()?;
    let db = dir.join("records.db");
    let con = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    let mut entries = query(&con, &dir.join("media")).ok()?;
    crate::store::enrich(&mut entries, &dir);
    (!entries.is_empty()).then_some(entries)
}

/// The installed games played most recently: all the tray menu needs.
pub fn recent_titles(count: u32) -> Vec<String> {
    let find = || {
        let db = data_dir()?.join("records.db");
        let con = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        let sql = "SELECT g.title FROM game_records g
                   JOIN device_installs d ON d.game_id = g.id
                   WHERE d.state IN ('Installed', 'Running')
                   ORDER BY (SELECT MAX(last_played) FROM playtime_totals p
                             WHERE p.game_id = g.id) DESC, g.title
                   LIMIT ?1";
        let mut rows = con.prepare(sql).ok()?;
        let found = rows.query_map([count], |r| r.get::<_, String>(0)).ok()?;
        Some(found.flatten().collect::<Vec<_>>())
    };
    if std::env::var_os("LAPIS_TRIAL_MOCK").is_some() {
        return Vec::new();
    }
    find().unwrap_or_default()
}

/// Whether a Google Drive sync remote is set up.
pub fn drive_linked() -> bool {
    let find = || {
        let db = data_dir()?.join("records.db");
        let con = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        let sql = "SELECT COUNT(*) FROM sync_remotes
                   WHERE extension_id LIKE '%drive%' OR extension_id LIKE '%google%'";
        con.query_row(sql, [], |r| r.get::<_, i64>(0)).ok()
    };
    std::env::var_os("LAPIS_TRIAL_MOCK").is_none() && find().is_some_and(|n| n > 0)
}

fn query(con: &Connection, media: &Path) -> rusqlite::Result<Vec<Entry>> {
    let mut games = con.prepare(
        "SELECT g.id, g.title, g.document,
                COALESCE((SELECT state FROM device_installs d WHERE d.game_id = g.id), ''),
                (SELECT install_size_bytes FROM device_installs d WHERE d.game_id = g.id),
                (SELECT SUM(seconds) FROM playtime_totals p WHERE p.game_id = g.id),
                (SELECT SUM(sessions) FROM playtime_totals p WHERE p.game_id = g.id),
                (SELECT date(MAX(last_played), 'localtime')
                   FROM playtime_totals p WHERE p.game_id = g.id),
                (SELECT CAST(julianday('now') - julianday(MAX(last_played)) AS INTEGER)
                   FROM playtime_totals p WHERE p.game_id = g.id),
                (SELECT install_dir FROM device_installs d WHERE d.game_id = g.id)
         FROM game_records g
         ORDER BY (SELECT MAX(last_played) FROM playtime_totals p WHERE p.game_id = g.id) DESC,
                  g.title",
    )?;
    let mut week = con.prepare(
        "SELECT CAST(strftime('%w', i.started_at, 'localtime') AS INTEGER),
                SUM((julianday(i.ended_at) - julianday(i.started_at)) * 24.0)
         FROM play_intervals i JOIN play_sessions s ON s.id = i.session_id
         WHERE s.game_id = ?1 AND julianday(i.started_at) > julianday('now', '-7 days')
         GROUP BY 1",
    )?;
    let rows = games.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Option<i64>>(4)?,
            row.get::<_, Option<i64>>(5)?,
            row.get::<_, Option<i64>>(6)?,
            row.get::<_, Option<String>>(7)?,
            row.get::<_, Option<i64>>(8)?,
            row.get::<_, Option<String>>(9)?,
        ))
    })?;
    let mut entries = Vec::new();
    for row in rows {
        let (id, title, document, state, bytes, seconds, sessions, last_day, days_ago, folder) =
            row?;
        let mut document: Value = serde_json::from_str(&document).unwrap_or_default();
        let unfetched = own_layer::apply(&mut document);
        let [feature, hero] = own_layer::doubles(&media.join(&id));
        let played = own_layer::Played::of(&document["user"]);
        let (days_ago, last_day) = played.last.unwrap_or((days_ago, last_day));
        let meta = &document["metadata"];
        let list = |key: &str, take: usize, gap: &str| {
            let items = meta[key].as_array().into_iter().flatten();
            items
                .filter_map(Value::as_str)
                .take(take)
                .collect::<Vec<_>>()
                .join(gap)
        };
        let picture = |kind: &str| {
            let images = document["artwork"]["images"].as_array()?;
            images.iter().find(|i| i["kind"] == kind)
        };
        // The player's own picture is not in the double size of the store's.
        let own = |kind: &str| picture(kind).is_some_and(|i| i[own_layer::OWN] == true);
        let image = |kind: &str| {
            let found = picture(kind)?;
            Some(media.join(found["localPath"].as_str()?))
        };
        let logo = document["artwork"]["logo"]["localPath"]
            .as_str()
            .map(|p| media.join(p));
        let mut days = [0.0_f32; 7];
        let hours = week.query_map([&id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<f64>>(1)?))
        })?;
        for (sunday_first, hours) in hours.flatten() {
            // Charts start on Monday; SQLite counts from Sunday.
            days[(sunday_first as usize + 6) % 7] = hours.unwrap_or(0.0) as f32;
        }
        let mut details = Meta::read(&document, media);
        details.install_dir = folder.map(PathBuf::from);
        details.unfetched = unfetched;
        entries.push(Entry {
            meta: std::sync::Arc::new(details),
            developer: list("developers", 2, ", "),
            genres: list("genres", 3, "  ·  "),
            description: meta["description"]
                .as_str()
                .or_else(|| meta["shortDescription"].as_str())
                .unwrap_or("No description yet.")
                .into(),
            installed: matches!(state.as_str(), "Installed" | "Running" | "Suspended"),
            size_gb: bytes.map(|b| b as f64 / 1e9),
            seconds: played.seconds.unwrap_or(seconds.unwrap_or(0).max(0) as u64),
            sessions: played
                .sessions
                .unwrap_or(sessions.unwrap_or(0).max(0) as u32),
            days_ago,
            last_day,
            year: meta["releasedOn"]
                .as_str()
                .map_or_else(String::new, |d| d.chars().take(4).collect()),
            week: days,
            card: image("Header"),
            feature: feature.filter(|_| !own("Header")),
            poster: image("Poster"),
            hero: hero.filter(|_| !own("Hero")).or_else(|| image("Hero")),
            logo,
            id,
            title,
        });
    }
    Ok(entries)
}
