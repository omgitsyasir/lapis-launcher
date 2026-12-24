//! The days of play behind Stats and the small charts of the library's rows.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Days as Span, Local, NaiveDate, TimeZone, Utc};
use lapis_domain::{PlaytimeDay, RemoteState};
use lapis_engine::DeviceDto;

use super::log::Loading;
use crate::state::State;

/// The ranges Stats offers, in days.
pub const RANGES: [(usize, &str); 4] = [(7, "Week"), (30, "Month"), (90, "90 days"), (365, "Year")];
/// How many days the small charts show.
pub const SPARK: usize = 14;

/// One day and the seconds of each game, by record id, the most played first.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub date: NaiveDate,
    pub played: Vec<(String, u64)>,
    pub total: u64,
}

/// One range of days, with its sums.
#[derive(Default, Debug)]
pub struct Series {
    pub days: Vec<Day>,
    /// The seconds of each game over the range, the most played first.
    pub games: Vec<(String, u64)>,
    pub total: u64,
    pub peak: u64,
    pub active: usize,
}

pub struct Days {
    pub range: usize,
    /// One device's play, or every device's.
    pub device: Option<String>,
    pub devices: Vec<DeviceDto>,
    pub series: Arc<Series>,
    pub state: Loading,
    /// How many remotes work, of how many; known once the engine said.
    pub remotes: Option<(usize, usize)>,
    /// The last two weeks of each game, by record id.
    pub sparks: HashMap<String, [u64; SPARK]>,
    /// Counts the questions, so that a late answer to an old one is passed over.
    asked: u64,
}

impl Default for Days {
    fn default() -> Days {
        Days {
            range: 90,
            device: None,
            devices: Vec::new(),
            series: Arc::default(),
            state: Loading::Idle,
            remotes: None,
            sparks: HashMap::new(),
            asked: 0,
        }
    }
}

/// Puts the engine's rows into one entry for each day of the range, today last.
pub fn series(rows: &[PlaytimeDay], today: NaiveDate, range: usize) -> Series {
    let mut by_day: HashMap<NaiveDate, HashMap<String, u64>> = HashMap::new();
    for row in rows {
        let day = by_day.entry(row.date).or_default();
        *day.entry(row.game_id.to_string()).or_default() += row.seconds;
    }
    let first = today - Span::new(range.saturating_sub(1) as u64);
    let days = first.iter_days().take(range);
    gather(
        days.map(|date| (date, by_day.remove(&date).unwrap_or_default()))
            .collect(),
    )
}

fn gather(days: Vec<(NaiveDate, HashMap<String, u64>)>) -> Series {
    let ranked = |played: HashMap<String, u64>| {
        let mut played: Vec<(String, u64)> = played.into_iter().filter(|(_, s)| *s > 0).collect();
        played.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        played
    };
    let mut sums: HashMap<String, u64> = HashMap::new();
    let mut out = Series::default();
    for (date, played) in days {
        let played = ranked(played);
        let total = played.iter().map(|(_, s)| s).sum();
        for (game, seconds) in &played {
            *sums.entry(game.clone()).or_default() += seconds;
        }
        out.total += total;
        out.peak = out.peak.max(total);
        out.active += usize::from(total > 0);
        out.days.push(Day {
            date,
            played,
            total,
        });
    }
    out.games = ranked(sums);
    out
}

/// What the window read from the database itself, until the engine answers.
fn from_activity(s: &State, today: NaiveDate, range: usize) -> Series {
    let known = &s.activity.days;
    let days = (0..range).rev().map(|ago| {
        let played = known
            .len()
            .checked_sub(ago + 1)
            .and_then(|at| known.get(at))
            .map(|day| day.iter().map(|(g, s)| (g.clone(), *s as u64)).collect())
            .unwrap_or_default();
        (today - Span::new(ago as u64), played)
    });
    gather(days.collect())
}

/// Midnight here at the start of a day.
fn midnight(day: NaiveDate) -> DateTime<Utc> {
    let start = day.and_time(chrono::NaiveTime::MIN);
    // A clock change can skip midnight; the day then starts an hour later.
    let local = Local.from_local_datetime(&start).earliest();
    local.map_or_else(|| start.and_utc(), |at| at.with_timezone(&Utc))
}

fn offset_minutes() -> i32 {
    Local::now().offset().local_minus_utc() / 60
}

/// Opens Stats: what is known at once, then the engine's own count.
pub fn enter(s: &mut State) {
    let known =
        s.areas.library.days.state == Loading::Idle && !s.areas.library.days.series.days.is_empty();
    if !known {
        let range = s.areas.library.days.range;
        let first = from_activity(s, Local::now().date_naive(), range);
        s.areas.library.days.series = Arc::new(first);
    }
    load(s);
    if s.live.engine.is_none() {
        return;
    }
    s.ask(
        |backend| async move { Ok((backend.devices().await?, backend.remotes().await?)) },
        |s, found| {
            if let Ok((devices, remotes)) = found {
                let working = |r: &&lapis_engine::RemoteDto| r.status.state == RemoteState::Ok;
                let days = &mut s.areas.library.days;
                days.remotes = Some((remotes.iter().filter(working).count(), remotes.len()));
                days.devices = devices;
            }
        },
    );
}

pub fn load(s: &mut State) {
    if s.live.engine.is_none() {
        return;
    }
    let today = Local::now().date_naive();
    let days = &mut s.areas.library.days;
    days.asked += 1;
    days.state = Loading::Busy;
    let (asked, range, device) = (days.asked, days.range, days.device.clone());
    let from = midnight(today - Span::new(range.saturating_sub(1) as u64));
    let offset = offset_minutes();
    s.ask(
        move |backend| async move {
            let rows = backend.playtime_days(from, Utc::now(), offset, device);
            Ok(series(&rows.await?, today, range))
        },
        move |s, found| {
            let days = &mut s.areas.library.days;
            if days.asked != asked {
                return;
            }
            match found {
                Ok(found) => {
                    days.series = Arc::new(found);
                    days.state = Loading::Idle;
                }
                Err(why) => days.state = Loading::Failed(why),
            }
        },
    );
}

pub fn choose_range(s: &mut State, range: usize) {
    s.areas.library.days.range = range;
    if s.live.engine.is_none() {
        let series = from_activity(s, Local::now().date_naive(), range);
        s.areas.library.days.series = Arc::new(series);
    }
    load(s);
}

pub fn choose_device(s: &mut State, device: Option<String>) {
    s.areas.library.days.device = device;
    load(s);
}

/// Works out the small charts from the days the window read. Called when those change.
pub fn draw_sparks(s: &mut State) {
    let days = &s.activity.days;
    let mut sparks: HashMap<String, [u64; SPARK]> = HashMap::new();
    let from = days.len().saturating_sub(SPARK);
    for (at, day) in days[from..].iter().enumerate() {
        for (game, seconds) in day {
            sparks.entry(game.clone()).or_default()[at] = *seconds as u64;
        }
    }
    s.areas.library.days.sparks = sparks;
}
