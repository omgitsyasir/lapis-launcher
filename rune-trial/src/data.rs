//! The installed launcher's library, or else the mock one through Tokio plus demo games.

use lapis_launcher_core::Backend;

use std::path::PathBuf;
use std::sync::Arc;

use crate::art::{self, Art};
use crate::installed;
use crate::meta::Meta;

/// Extra copies of the library, to judge scrolling: `LAPIS_TRIAL_COPIES=50`.
const COPIES_VAR: &str = "LAPIS_TRIAL_COPIES";

/// Invented games: the mock backend only has five.
const DEMO: [(&str, &str, &str, bool, f64, &str); 7] = [
    (
        "Neon Orchard",
        "Kiln & Circuit",
        "Puzzle  ·  Cyberpunk",
        true,
        6.4,
        "Grow impossible fruit in a city that never powers down.",
    ),
    (
        "Ember Tide",
        "Harbor Nine",
        "Adventure  ·  Sailing",
        true,
        11.2,
        "Chart a burning sea and keep your lantern lit.",
    ),
    (
        "Glasswing",
        "Soft Static",
        "Exploration  ·  Calm",
        false,
        2.1,
        "Glide between frozen summits and wake what sleeps there.",
    ),
    (
        "Orbit Keepers",
        "Parallax Yard",
        "Strategy  ·  Co-op",
        true,
        18.7,
        "Hold a ringed world together, one station at a time.",
    ),
    (
        "Saltwind",
        "Driftwood Co.",
        "Sim  ·  Fishing",
        false,
        3.5,
        "A small boat, a long coast and no hurry at all.",
    ),
    (
        "Midnight Courier",
        "Lowlight",
        "Action  ·  Driving",
        true,
        24.0,
        "Deliver before dawn. Do not open the package.",
    ),
    (
        "Starfall Diner",
        "Moon Spoon",
        "Management  ·  Cosy",
        false,
        1.3,
        "Serve comets their breakfast before they burn out.",
    ),
];

pub struct Game {
    pub id: String,
    pub title: String,
    pub developer: String,
    pub genres: String,
    pub description: String,
    pub installed: bool,
    pub size_gb: Option<f64>,
    pub seconds: u64,
    pub sessions: u32,
    pub days_ago: Option<i64>,
    /// The last day played, as `YYYY-MM-DD`.
    pub last_day: Option<String>,
    pub year: String,
    /// Hours per weekday, Monday first, over the last seven days.
    pub week: [f32; 7],
    pub art: Arc<Art>,
    pub meta: Arc<Meta>,
}

impl Game {
    pub fn played(&self) -> String {
        match self.seconds {
            0 => "Not played".into(),
            s if s < 3600 => format!("{} min played", (s / 60).max(1)),
            s => format!("{:.1} h played", s as f64 / 3600.0),
        }
    }

    /// The last day played, written out: "9 Dec 2026".
    pub fn last_date(&self) -> String {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let written = || {
            let mut parts = self.last_day.as_deref()?.split('-');
            let year = parts.next()?;
            let month: usize = parts.next()?.parse().ok()?;
            let day: u32 = parts.next()?.parse().ok()?;
            Some(format!(
                "{day} {} {year}",
                MONTHS.get(month.checked_sub(1)?)?
            ))
        };
        written().unwrap_or_else(|| match self.days_ago {
            Some(days) => format!("{days}d ago"),
            None => "Never".into(),
        })
    }

    pub fn last_played(&self) -> String {
        match self.days_ago {
            None => "Never played".into(),
            Some(0) => "Played today".into(),
            Some(days) => format!("Played {days}d ago"),
        }
    }
}

/// A game before its artwork is decoded.
pub struct Entry {
    pub id: String,
    pub title: String,
    pub developer: String,
    pub genres: String,
    pub description: String,
    pub installed: bool,
    pub size_gb: Option<f64>,
    pub seconds: u64,
    pub sessions: u32,
    pub days_ago: Option<i64>,
    pub last_day: Option<String>,
    pub year: String,
    pub week: [f32; 7],
    pub card: Option<PathBuf>,
    pub feature: Option<PathBuf>,
    pub poster: Option<PathBuf>,
    pub hero: Option<PathBuf>,
    pub logo: Option<PathBuf>,
    pub meta: Arc<Meta>,
}

/// Made-up playtime for the mock library.
fn sample_week(title: &str, installed: bool) -> [f32; 7] {
    let seed = title
        .bytes()
        .fold(5_u32, |h, b| h.wrapping_mul(33) ^ u32::from(b));
    std::array::from_fn(|day| {
        let v = seed.rotate_left(day as u32 * 5) % 100;
        if installed { v as f32 / 40.0 } else { 0.0 }
    })
}

fn sample(
    id: String,
    title: String,
    developer: String,
    genres: String,
    description: String,
    installed: bool,
    size_gb: Option<f64>,
) -> Entry {
    let week = sample_week(&title, installed);
    let seconds = (week.iter().sum::<f32>() * 6.0 * 3600.0) as u64;
    let sessions = (seconds / 5400) as u32;
    let days_ago = installed.then_some(i64::from(sessions % 9));
    Entry {
        id,
        title,
        developer,
        genres,
        description,
        installed,
        size_gb,
        seconds,
        sessions,
        days_ago,
        last_day: None,
        year: "2025".into(),
        week,
        card: None,
        feature: None,
        poster: None,
        hero: None,
        logo: None,
        meta: Arc::new(Meta {
            windows: true,
            controller: true,
            ..Meta::default()
        }),
    }
}

fn mock_library() -> Result<Vec<Entry>, String> {
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let entities = runtime
        .block_on(Backend::mock().list_games())
        .map_err(|e| e.to_string())?;
    let mut entries: Vec<Entry> = entities
        .into_iter()
        .map(|e| {
            sample(
                e.id.to_string(),
                e.title,
                e.metadata.developers.join(", "),
                e.metadata.genres.join("  ·  "),
                e.metadata
                    .description
                    .or(e.metadata.short_description)
                    .unwrap_or_default(),
                e.install_dir.is_some(),
                e.install_size_bytes.map(|b| b as f64 / 1e9),
            )
        })
        .collect();
    entries.extend(
        DEMO.iter()
            .map(|&(title, developer, genres, installed, size, blurb)| {
                sample(
                    title.into(),
                    title.into(),
                    developer.into(),
                    genres.into(),
                    blurb.into(),
                    installed,
                    installed.then_some(size),
                )
            }),
    );
    Ok(entries)
}

pub fn load() -> Result<Vec<Game>, String> {
    let entries = match installed::library() {
        Some(entries) => entries,
        None => mock_library()?,
    };
    // Decode or paint the artwork in parallel, one thread per game.
    let art: Vec<_> = std::thread::scope(|scope| {
        let jobs: Vec<_> = entries
            .iter()
            .map(|e| {
                scope.spawn(|| {
                    let mut art = art::load(
                        &e.title,
                        art::Sources {
                            card: e.card.as_deref(),
                            feature: e.feature.as_deref(),
                            poster: e.poster.as_deref(),
                            hero: e.hero.as_deref(),
                            logo: e.logo.as_deref(),
                        },
                    );
                    let posters = e.meta.trailers.iter().take(6);
                    art.stills = posters
                        .filter_map(|t| art::still(t.poster.as_deref()?))
                        .collect();
                    std::sync::Arc::new(art)
                })
            })
            .collect();
        jobs.into_iter().filter_map(|j| j.join().ok()).collect()
    });
    if art.len() != entries.len() {
        return Err("Could not load the artwork.".into());
    }
    let copies: usize = std::env::var(COPIES_VAR)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let mut games = Vec::new();
    for copy in 0..copies.max(1) {
        games.extend(entries.iter().zip(&art).map(|(e, art)| Game {
            id: format!("{}-{copy}", e.id),
            title: e.title.clone(),
            developer: e.developer.clone(),
            genres: e.genres.clone(),
            description: e.description.clone(),
            installed: e.installed,
            size_gb: e.size_gb,
            seconds: e.seconds,
            sessions: e.sessions,
            days_ago: e.days_ago,
            last_day: e.last_day.clone(),
            year: e.year.clone(),
            week: e.week,
            art: art.clone(),
            meta: e.meta.clone(),
        }));
    }
    Ok(games)
}
