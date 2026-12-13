//! Engine data in, the details the window shows out. Pure: no engine calls, no I/O.

use std::path::Path;

use lapis_engine::{
    Achievement, AchievementRarity, ArtworkImage, ArtworkKind, CompatibilityLevel,
    ControllerSupport, DlcEntry, GameEntity, LaunchAction, LogoPin, Os, SavePathRule, StreamKind,
};
use serde::Serialize;

use crate::artwork_paths::{absolutize, absolutize_achievements};
use crate::details_dto::{self as dto, GameDetails};

/// `f32` values read back the way they were written: 14.8, not 14.800000190734863.
fn number(value: f32) -> f64 {
    value
        .to_string()
        .parse()
        .unwrap_or_else(|_| f64::from(value))
}

/// `YYYY-MM-DD` of an engine timestamp, which serializes as RFC 3339.
fn day(value: &impl Serialize) -> Option<String> {
    let text = serde_json::to_value(value).ok()?;
    text.as_str()?.get(..10).map(str::to_owned)
}

/// The first local file of a kind, by sort order.
fn local(game: &GameEntity, kind: ArtworkKind) -> Option<String> {
    game.artwork
        .images
        .iter()
        .filter(|image| image.kind == kind && image.local_path.is_some())
        .min_by_key(|image| image.sort_order)
        .and_then(|image| image.local_path.clone())
}

/// The window knows five pins; the engine's other four land on the nearest one.
fn pin_name(pin: LogoPin) -> &'static str {
    match pin {
        LogoPin::TopLeft => "UpperLeft",
        LogoPin::TopCenter | LogoPin::TopRight => "UpperCenter",
        LogoPin::CenterLeft | LogoPin::Center | LogoPin::CenterRight => "CenterCenter",
        LogoPin::BottomLeft => "BottomLeft",
        LogoPin::BottomCenter | LogoPin::BottomRight => "BottomCenter",
    }
}

fn art(game: &GameEntity) -> dto::Art {
    dto::Art {
        cover: local(game, ArtworkKind::Poster),
        header: local(game, ArtworkKind::Header),
        hero: local(game, ArtworkKind::Hero),
        logo: local(game, ArtworkKind::Logo),
        icon: local(game, ArtworkKind::Icon),
        logo_position: game
            .artwork
            .logo_position
            .map(|position| dto::LogoPosition {
                pinned: pin_name(position.pin).to_owned(),
                width_pct: number(position.width_pct),
                height_pct: number(position.height_pct),
            }),
    }
}

fn sorted(game: &GameEntity, kind: ArtworkKind) -> Vec<&ArtworkImage> {
    let mut images: Vec<_> = game
        .artwork
        .images
        .iter()
        .filter(|i| i.kind == kind)
        .collect();
    images.sort_by_key(|image| image.sort_order);
    images
}

fn screenshots(game: &GameEntity) -> Vec<dto::Screenshot> {
    sorted(game, ArtworkKind::Screenshot)
        .into_iter()
        .filter_map(|image| {
            let full = image.local_path.clone()?;
            let thumb = image.thumb_path.clone().unwrap_or_else(|| full.clone());
            Some(dto::Screenshot { thumb, full })
        })
        .collect()
}

fn trailers(game: &GameEntity) -> Vec<dto::Trailer> {
    sorted(game, ArtworkKind::Video)
        .into_iter()
        .map(|image| dto::Trailer {
            name: image.title.clone().unwrap_or_else(|| "Trailer".to_owned()),
            thumbnail: image.thumb_path.clone(),
            video: image.local_path.clone(),
            hls_url: image.stream_url.clone().filter(|url| {
                image.stream_kind == Some(StreamKind::Hls) && url.starts_with("https://")
            }),
        })
        .collect()
}

fn dlc(entry: &DlcEntry) -> dto::Dlc {
    let app_id = entry
        .canonical_id
        .as_ref()
        .filter(|id| id.namespace() == "steam")
        .and_then(|id| id.key().parse().ok())
        .unwrap_or(0);
    dto::Dlc {
        app_id,
        name: entry.name.clone(),
        description: entry.description.clone(),
        release_date: entry.released_on.as_ref().and_then(day),
        header: entry.header.as_ref().and_then(|h| h.local_path.clone()),
    }
}

fn tier(rarity: AchievementRarity) -> &'static str {
    match rarity {
        AchievementRarity::Common => "common",
        AchievementRarity::Uncommon => "uncommon",
        AchievementRarity::Rare => "rare",
        AchievementRarity::UltraRare => "ultra_rare",
    }
}

fn achievement(item: &Achievement) -> dto::Achievement {
    let definition = &item.definition;
    let icon = |image: &Option<ArtworkImage>| image.as_ref().and_then(|i| i.local_path.clone());
    dto::Achievement {
        id: definition.api_name.clone(),
        name: definition.name.clone(),
        description: definition.description.clone(),
        hidden: definition.hidden,
        percent: definition.global_percent.map(number),
        tier: item.rarity.map(|rarity| tier(rarity).to_owned()),
        icon: icon(&definition.icon),
        icon_gray: icon(&definition.icon_locked),
        unlocked: item.progress.unlocked_at.is_some(),
    }
}

fn has_progress(item: &Achievement) -> bool {
    let progress = &item.progress;
    progress.unlocked_at.is_some() || progress.current.is_some() || progress.max.is_some()
}

fn launch_profile(action: &LaunchAction) -> dto::LaunchProfile {
    dto::LaunchProfile {
        name: action.name.clone(),
        executable: action.executable.clone(),
        arguments: (!action.arguments.is_empty()).then(|| action.arguments.join(" ")),
        requires_dlc: action.requires_dlc.is_some(),
    }
}

fn os_name(os: Os) -> &'static str {
    match os {
        Os::Windows => "windows",
        Os::Linux => "linux",
        Os::Macos => "macos",
    }
}

fn save_rule(rule: &SavePathRule) -> dto::SaveRule {
    let names: Vec<&str> = rule.os.iter().map(|os| os_name(*os)).collect();
    dto::SaveRule {
        location: rule.path.clone(),
        pattern: if rule.include.is_empty() {
            "*".to_owned()
        } else {
            rule.include.join(", ")
        },
        recursive: rule.recursive,
        platforms: (!names.is_empty()).then(|| names.join(", ")),
        overrides: Vec::new(),
    }
}

fn rating<'a>(game: &'a GameEntity, source: &str) -> Option<&'a lapis_engine::Rating> {
    game.metadata
        .ratings
        .iter()
        .find(|rating| rating.source.eq_ignore_ascii_case(source) && rating.score.is_some())
}

fn deck(game: &GameEntity) -> Option<String> {
    let entry = game.metadata.compatibility.iter().find(|entry| {
        entry.target.eq_ignore_ascii_case("steamDeck") || entry.target.eq_ignore_ascii_case("deck")
    })?;
    match entry.level {
        CompatibilityLevel::Verified => Some("verified"),
        CompatibilityLevel::Playable => Some("playable"),
        CompatibilityLevel::Unsupported => Some("unsupported"),
        CompatibilityLevel::Unknown => None,
    }
    .map(str::to_owned)
}

fn controller(game: &GameEntity) -> Option<String> {
    match game.metadata.controller_support? {
        ControllerSupport::Full => Some("full".to_owned()),
        ControllerSupport::Partial => Some("partial".to_owned()),
        ControllerSupport::Unsupported => None,
    }
}

/// What the window shows of a game; every file path is made absolute under `root`.
pub fn to_details(game: &GameEntity, achievements: &[Achievement], root: &Path) -> GameDetails {
    let mut game = game.clone();
    absolutize(&mut game, root);
    let mut achievements = achievements.to_vec();
    absolutize_achievements(&mut achievements, root);
    let metadata = &game.metadata;
    GameDetails {
        canonical_id: game.canonical_id.to_string(),
        art: art(&game),
        short_description: metadata.short_description.clone(),
        about: metadata.description.clone(),
        developers: metadata.developers.clone(),
        publishers: metadata.publishers.clone(),
        release_date: metadata.released_on.as_ref().and_then(day),
        genres: metadata.genres.clone(),
        features: metadata.categories.clone(),
        controller_support: controller(&game),
        deck: deck(&game),
        build_id: game.version.as_ref().and_then(|v| v.build_id.clone()),
        review: rating(&game, "steam").and_then(|r| {
            Some(dto::Review {
                score: f64::from(r.score?),
                percent: r.percent.map(f64::from),
            })
        }),
        metacritic: rating(&game, "metacritic").and_then(|r| r.score.map(f64::from)),
        screenshots: screenshots(&game),
        trailers: trailers(&game),
        dlc: game.dlc.iter().map(dlc).collect(),
        progress: if achievements.iter().any(has_progress) {
            "known"
        } else {
            "unknown"
        }
        .to_owned(),
        achievements: achievements.iter().map(achievement).collect(),
        launch_profiles: game.actions.iter().map(launch_profile).collect(),
        save_rules: game.save_paths.iter().map(save_rule).collect(),
    }
}

#[cfg(test)]
#[path = "details_map_tests.rs"]
mod tests;
