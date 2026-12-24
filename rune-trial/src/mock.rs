//! The mock backend's games and a few invented ones, for machines without a library.

use std::sync::Arc;

use lapis_launcher_core::Backend;

use crate::data::Entry;
use crate::meta::Meta;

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

pub fn mock_library() -> Result<Vec<Entry>, String> {
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let entities = runtime
        .block_on(Backend::mock().list_games())
        .map_err(|e| e.to_string())?;
    let mut entries: Vec<Entry> = entities
        .into_iter()
        .map(|e| {
            let facts = e.metadata.clone();
            let install_dir = e.install_dir.clone();
            let mut entry = sample(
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
            );
            if let Some(meta) = Arc::get_mut(&mut entry.meta) {
                meta.facts = facts;
                meta.install_dir = install_dir;
            }
            entry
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
