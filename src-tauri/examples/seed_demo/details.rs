//! `--details <folder>`: store data for the seeded game, written through engine calls.
//!
//! The folder holds `details.json` (the `GameDetails` shape of `src/lib/media-types.ts`)
//! and the assets it names, as written by `pnpm dumps:export`.

use std::error::Error;
use std::path::{Path, PathBuf};

use lapis_engine::{
    AchievementInput, ArtworkInput, ArtworkKind, ArtworkRequest, Compatibility, CompatibilityLevel,
    ControllerSupport, DlcInput, GameMetadata, GameVersion, LapisEngine, LogoPin, LogoPosition,
    Rating, StreamKind,
};
use uuid::Uuid;

use crate::details_file::Details;

/// A details file is text about one game; anything larger is not one.
const MAX_BYTES: u64 = 4 * 1024 * 1024;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// An asset path inside `folder`; absolute and climbing paths are refused.
fn asset(folder: &Path, path: &str) -> Outcome<PathBuf> {
    let mut full = folder.to_path_buf();
    for part in path.split(['/', '\\']) {
        // An empty first part is a leading slash; `:` is a drive or a stream.
        if part.is_empty() || part == "." || part == ".." || part.contains(':') {
            return Err(format!("the asset path `{path}` leaves the folder").into());
        }
        full.push(part);
    }
    Ok(full)
}

/// The file of an optional path, or `None` (with a note) when it is not there.
fn file(folder: &Path, path: Option<&str>) -> Outcome<Option<PathBuf>> {
    let Some(path) = path.filter(|path| !path.is_empty()) else {
        return Ok(None);
    };
    let full = asset(folder, path)?;
    if full.is_file() {
        Ok(Some(full))
    } else {
        eprintln!("skipped {path}: no such file in the details folder");
        Ok(None)
    }
}

fn input(kind: ArtworkKind, source: Option<PathBuf>) -> Option<ArtworkInput> {
    source.map(|source| ArtworkInput {
        kind,
        source: Some(source),
        thumb_source: None,
        remote_url: None,
        thumb_url: None,
        stream_url: None,
        stream_kind: None,
        title: None,
        sort_order: 0,
    })
}

fn pin(name: &str) -> LogoPin {
    match name {
        "BottomCenter" => LogoPin::BottomCenter,
        "CenterCenter" => LogoPin::Center,
        "UpperCenter" => LogoPin::TopCenter,
        "UpperLeft" => LogoPin::TopLeft,
        _ => LogoPin::BottomLeft,
    }
}

fn artwork(folder: &Path, details: &Details) -> Outcome<ArtworkRequest> {
    let art = &details.art;
    let mut images = Vec::new();
    let single = [
        (ArtworkKind::Poster, &art.cover),
        (ArtworkKind::Header, &art.header),
        (ArtworkKind::Hero, &art.hero),
        (ArtworkKind::Logo, &art.logo),
        (ArtworkKind::Icon, &art.icon),
    ];
    for (kind, path) in single {
        images.extend(input(kind, file(folder, path.as_deref())?));
    }
    for (order, shot) in (0..).zip(&details.screenshots) {
        let full = file(folder, Some(&shot.full))?;
        let thumb_source = file(folder, Some(&shot.thumb))?;
        if let Some(mut image) = input(ArtworkKind::Screenshot, full) {
            image.thumb_source = thumb_source;
            image.sort_order = order;
            images.push(image);
        }
    }
    for (order, trailer) in (0..).zip(&details.trailers) {
        let stream = trailer
            .hls_url
            .clone()
            .filter(|url| url.starts_with("https://"));
        let video = file(folder, trailer.video.as_deref())?;
        if video.is_none() && stream.is_none() {
            continue;
        }
        images.push(ArtworkInput {
            kind: ArtworkKind::Video,
            source: video,
            thumb_source: file(folder, trailer.thumbnail.as_deref())?,
            remote_url: None,
            thumb_url: None,
            stream_kind: stream.is_some().then_some(StreamKind::Hls),
            stream_url: stream,
            title: Some(trailer.name.clone()).filter(|title| !title.is_empty()),
            sort_order: order,
        });
    }
    let logo_position = art.logo_position.as_ref().map(|position| LogoPosition {
        pin: pin(&position.pinned),
        width_pct: position.width_pct,
        height_pct: position.height_pct,
    });
    Ok(ArtworkRequest {
        images,
        logo_position,
    })
}

/// `YYYY-MM-DD` as the engine's timestamp type, read through its serde form.
fn day<T: serde::de::DeserializeOwned>(date: Option<&str>) -> Option<T> {
    let date = date?;
    serde_json::from_value(serde_json::json!(format!("{date}T00:00:00Z"))).ok()
}

fn rounded(value: f64) -> Option<u32> {
    (value.is_finite() && (0.0..=1e9).contains(&value)).then(|| value.round() as u32)
}

fn metadata(details: &Details) -> GameMetadata {
    let mut ratings = Vec::new();
    if let Some(review) = &details.review {
        ratings.push(Rating {
            source: "steam".to_owned(),
            score: rounded(review.score),
            percent: review
                .percent
                .and_then(rounded)
                .and_then(|p| u8::try_from(p).ok()),
            ..Default::default()
        });
    }
    if let Some(score) = details.metacritic {
        ratings.push(Rating {
            source: "metacritic".to_owned(),
            score: rounded(score),
            ..Default::default()
        });
    }
    let level = match details.deck.as_deref() {
        Some("verified") => Some(CompatibilityLevel::Verified),
        Some("playable") => Some(CompatibilityLevel::Playable),
        Some("unsupported") => Some(CompatibilityLevel::Unsupported),
        _ => None,
    };
    GameMetadata {
        description: details.about.clone(),
        short_description: details.short_description.clone(),
        developers: details.developers.clone(),
        publishers: details.publishers.clone(),
        genres: details.genres.clone(),
        categories: details.features.clone(),
        released_on: day(details.release_date.as_deref()),
        ratings,
        controller_support: match details.controller_support.as_deref() {
            Some("full") => Some(ControllerSupport::Full),
            Some("partial") => Some(ControllerSupport::Partial),
            _ => None,
        },
        compatibility: level
            .map(|level| Compatibility {
                target: "steamDeck".to_owned(),
                level,
            })
            .into_iter()
            .collect(),
        ..Default::default()
    }
}

fn dlc(folder: &Path, details: &Details) -> Outcome<Vec<DlcInput>> {
    let mut out = Vec::new();
    for item in &details.dlc {
        let header = input(ArtworkKind::Header, file(folder, item.header.as_deref())?);
        out.push(DlcInput {
            canonical_id: lapis_engine::CanonicalId::parse(&format!("steam:{}", item.app_id)).ok(),
            name: item.name.clone(),
            description: item.description.clone(),
            released_on: day(item.release_date.as_deref()),
            header,
            ..Default::default()
        });
    }
    // A repeated id is refused by the engine; keep the first of each.
    let mut seen = std::collections::HashSet::new();
    out.retain(|item| {
        item.canonical_id
            .as_ref()
            .is_none_or(|id| seen.insert(id.clone()))
    });
    Ok(out)
}

fn achievements(folder: &Path, details: &Details) -> Outcome<Vec<AchievementInput>> {
    let mut out = Vec::new();
    for item in &details.achievements {
        out.push(AchievementInput {
            api_name: item.id.clone(),
            name: item.name.clone(),
            description: item.description.clone(),
            hidden: item.hidden,
            global_percent: item.percent,
            icon: input(ArtworkKind::Icon, file(folder, item.icon.as_deref())?),
            icon_locked: input(ArtworkKind::Icon, file(folder, item.icon_gray.as_deref())?),
        });
    }
    Ok(out)
}

/// Reads `<folder>/details.json`.
fn load(folder: &Path) -> Outcome<Details> {
    let path = folder.join("details.json");
    if std::fs::metadata(&path)?.len() > MAX_BYTES {
        return Err("details.json is over 4 MiB".into());
    }
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

/// Gives the game its artwork, metadata, version, DLC and achievements.
pub async fn seed(engine: &LapisEngine, game_id: Uuid, folder: &Path) -> Outcome<()> {
    let details = load(folder)?;
    engine
        .set_artwork(game_id, artwork(folder, &details)?)
        .await?;
    engine.fill_metadata(game_id, metadata(&details)).await?;
    if let Some(build_id) = details.build_id.clone() {
        let version = GameVersion {
            build_id: Some(build_id),
            ..Default::default()
        };
        engine.set_version(game_id, Some(version)).await?;
    }
    engine.set_dlc(game_id, dlc(folder, &details)?).await?;
    engine
        .set_achievements(game_id, achievements(folder, &details)?)
        .await?;
    println!(
        "seeded details: {} screenshots, {} trailers, {} DLC, {} achievements",
        details.screenshots.len(),
        details.trailers.len(),
        details.dlc.len(),
        details.achievements.len()
    );
    Ok(())
}
