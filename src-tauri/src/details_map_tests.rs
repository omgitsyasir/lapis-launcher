use std::path::{Path, PathBuf};

use lapis_engine::{
    Achievement, ArtworkImage, ArtworkKind, CanonicalId, Compatibility, CompatibilityLevel,
    ControllerSupport, DlcEntry, GameEntity, GameVersion, LaunchAction, LogoPin, LogoPosition, Os,
    Rating, SavePathRule, StreamKind,
};
use serde_json::json;

use super::to_details;

fn root() -> PathBuf {
    Path::new("media").to_path_buf()
}

fn under_root(relative: &str) -> Option<String> {
    let full = relative
        .split('/')
        .fold(root(), |path, part| path.join(part));
    Some(full.to_string_lossy().into_owned())
}

fn image(kind: ArtworkKind, local: &str) -> ArtworkImage {
    ArtworkImage {
        local_path: Some(local.to_owned()),
        ..ArtworkImage::new(kind)
    }
}

fn parse<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
    serde_json::from_value(value).unwrap_or_else(|error| panic!("bad fixture: {error}"))
}

fn game() -> GameEntity {
    let mut game = GameEntity::new(CanonicalId::steam(620), "Portal 2");
    game.artwork.images = vec![
        image(ArtworkKind::Poster, "g/poster.png"),
        image(ArtworkKind::Header, "g/header.png"),
        image(ArtworkKind::Hero, "g/hero.png"),
        image(ArtworkKind::Logo, "g/logo.png"),
        image(ArtworkKind::Icon, "g/../icon.png"),
        ArtworkImage {
            thumb_path: Some("g/s1t.png".into()),
            ..image(ArtworkKind::Screenshot, "g/s1.png")
        },
        image(ArtworkKind::Screenshot, "g/s2.png"),
        ArtworkImage {
            remote_url: Some("https://example.invalid/s3.png".into()),
            ..ArtworkImage::new(ArtworkKind::Screenshot)
        },
        ArtworkImage {
            title: Some("Launch".into()),
            thumb_path: Some("g/v.png".into()),
            local_path: Some("g/v.mp4".into()),
            stream_url: Some("https://example.invalid/v.m3u8".into()),
            stream_kind: Some(StreamKind::Hls),
            ..ArtworkImage::new(ArtworkKind::Video)
        },
        ArtworkImage {
            stream_url: Some("http://example.invalid/v.m3u8".into()),
            stream_kind: Some(StreamKind::Hls),
            ..ArtworkImage::new(ArtworkKind::Video)
        },
    ];
    game.artwork.logo_position = Some(LogoPosition {
        pin: LogoPin::BottomLeft,
        width_pct: 50.5,
        height_pct: 30.0,
    });
    game.metadata.description = Some("About it".into());
    game.metadata.short_description = Some("Short".into());
    game.metadata.developers = vec!["Valve".into()];
    game.metadata.publishers = vec!["Valve".into(), "Other".into()];
    game.metadata.genres = vec!["Puzzle".into()];
    game.metadata.categories = vec!["Co-op".into()];
    game.metadata.released_on = Some(parse(json!("2011-04-19T00:00:00Z")));
    game.metadata.controller_support = Some(ControllerSupport::Full);
    game.metadata.compatibility = vec![Compatibility {
        target: "steamDeck".into(),
        level: CompatibilityLevel::Verified,
    }];
    game.metadata.ratings = vec![
        Rating {
            source: "steam".into(),
            score: Some(9),
            percent: Some(98),
            ..Default::default()
        },
        Rating {
            source: "metacritic".into(),
            score: Some(95),
            ..Default::default()
        },
    ];
    game.version = Some(GameVersion {
        build_id: Some("12345".into()),
        ..Default::default()
    });
    game.dlc = vec![
        DlcEntry {
            canonical_id: Some(CanonicalId::steam(323_180)),
            name: "Soundtrack".into(),
            released_on: Some(parse(json!("2012-01-02T03:04:05Z"))),
            header: Some(image(ArtworkKind::Header, "g/dlc/a.png")),
            ..Default::default()
        },
        DlcEntry {
            name: "Local pack".into(),
            description: Some("Extra".into()),
            ..Default::default()
        },
    ];
    game.actions = vec![
        LaunchAction {
            arguments: vec!["-windowed".into(), "-novid".into()],
            ..LaunchAction::primary("Play", "portal2.exe")
        },
        LaunchAction {
            requires_dlc: Some(CanonicalId::steam(323_180)),
            ..LaunchAction::primary("Bonus", "bonus.exe")
        },
    ];
    game.save_paths = vec![
        SavePathRule {
            include: vec!["*.sav".into(), "*.cfg".into()],
            recursive: true,
            os: vec![Os::Windows, Os::Linux],
            ..SavePathRule::file("{InstallDir}/save", Vec::new())
        },
        SavePathRule::file("{Home}/saves", Vec::new()),
    ];
    game
}

fn achievements() -> Vec<Achievement> {
    parse(json!([
        {
            "apiName": "ACH_ONE", "name": "First", "description": "Do it",
            "hidden": false, "globalPercent": 14.8, "rarity": "Rare",
            "icon": { "kind": "Icon", "localPath": "g/achievements/a.png", "remoteUrl": null },
            "iconLocked": { "kind": "Icon", "localPath": "g/achievements/b.png", "remoteUrl": null },
            "unlockedAt": "2026-01-02T03:04:05Z", "current": null, "max": null
        },
        {
            "apiName": "ACH_TWO", "name": "Secret", "hidden": true, "globalPercent": 2.0,
            "rarity": "UltraRare", "unlockedAt": null, "current": null, "max": null
        },
        {
            "apiName": "ACH_THREE", "name": "Plain", "rarity": null,
            "unlockedAt": null, "current": null, "max": null
        }
    ]))
}

#[test]
fn art_and_logo_position_are_absolute_and_a_climbing_path_is_dropped() {
    let details = to_details(&game(), &[], &root());
    let art = details.art;
    assert_eq!(details.canonical_id, "steam:620");
    assert_eq!(art.cover, under_root("g/poster.png"));
    assert_eq!(art.header, under_root("g/header.png"));
    assert_eq!(art.hero, under_root("g/hero.png"));
    assert_eq!(art.logo, under_root("g/logo.png"));
    assert_eq!(art.icon, None, "`..` is dropped");
    let position = art.logo_position;
    let position = position.as_ref();
    assert_eq!(position.map(|p| p.pinned.as_str()), Some("BottomLeft"));
    assert_eq!(
        position.map(|p| (p.width_pct, p.height_pct)),
        Some((50.5, 30.0))
    );
}

#[test]
fn metadata_ratings_and_version_are_mapped() {
    let details = to_details(&game(), &[], &root());
    assert_eq!(details.short_description.as_deref(), Some("Short"));
    assert_eq!(details.about.as_deref(), Some("About it"));
    assert_eq!(details.developers, ["Valve"]);
    assert_eq!(details.publishers, ["Valve", "Other"]);
    assert_eq!(details.genres, ["Puzzle"]);
    assert_eq!(details.features, ["Co-op"]);
    assert_eq!(details.release_date.as_deref(), Some("2011-04-19"));
    assert_eq!(details.controller_support.as_deref(), Some("full"));
    assert_eq!(details.deck.as_deref(), Some("verified"));
    assert_eq!(details.build_id.as_deref(), Some("12345"));
    let review = details.review.as_ref();
    assert_eq!(
        review.map(|r| (r.score, r.percent)),
        Some((9.0, Some(98.0)))
    );
    assert_eq!(details.metacritic, Some(95.0));
}

#[test]
fn screenshots_and_trailers_keep_only_usable_entries() {
    let details = to_details(&game(), &[], &root());
    let shots: Vec<_> = details
        .screenshots
        .iter()
        .map(|s| (Some(s.thumb.clone()), Some(s.full.clone())))
        .collect();
    assert_eq!(
        shots,
        [
            (under_root("g/s1t.png"), under_root("g/s1.png")),
            (under_root("g/s2.png"), under_root("g/s2.png")),
            (
                Some("https://example.invalid/s3.png".to_owned()),
                Some("https://example.invalid/s3.png".to_owned())
            ),
        ]
    );
    assert_eq!(details.trailers.len(), 2);
    let first = &details.trailers[0];
    assert_eq!(first.name, "Launch");
    assert_eq!(first.poster, under_root("g/v.png"));
    assert_eq!(first.mp4, under_root("g/v.mp4"));
    assert_eq!(first.hls.as_deref(), Some("https://example.invalid/v.m3u8"));
    assert_eq!(
        details.trailers[1].hls.as_deref(),
        Some("http://example.invalid/v.m3u8")
    );
}

#[test]
fn dlc_comes_from_the_game() {
    let details = to_details(&game(), &[], &root());
    assert_eq!(details.dlc.len(), 2);
    let (first, second) = (&details.dlc[0], &details.dlc[1]);
    assert_eq!((first.app_id, first.name.as_str()), (323_180, "Soundtrack"));
    assert_eq!(first.release_date.as_deref(), Some("2012-01-02"));
    assert_eq!(first.header, under_root("g/dlc/a.png"));
    assert_eq!(
        (second.app_id, second.description.as_deref()),
        (0, Some("Extra"))
    );
    assert_eq!((&second.release_date, &second.header), (&None, &None));
}

#[test]
fn achievements_carry_tier_unlock_and_hidden() {
    let details = to_details(&game(), &achievements(), &root());
    assert_eq!(details.progress, "known");
    let [one, two, three] = &details.achievements[..] else {
        panic!("expected three achievements");
    };
    assert_eq!(
        (one.id.as_str(), one.tier.as_deref(), one.unlocked),
        ("ACH_ONE", Some("rare"), true)
    );
    assert_eq!(one.percent, Some(14.8));
    assert_eq!(one.icon, under_root("g/achievements/a.png"));
    assert_eq!(one.icon_gray, under_root("g/achievements/b.png"));
    assert!(two.hidden && two.description.is_none() && !two.unlocked);
    assert_eq!(two.tier.as_deref(), Some("ultra_rare"));
    assert_eq!((three.percent, three.tier.as_deref()), (None, None));
}

#[test]
fn progress_is_unknown_when_nothing_was_reported() {
    let none: Vec<Achievement> = achievements().into_iter().skip(1).collect();
    assert_eq!(to_details(&game(), &none, &root()).progress, "unknown");
}

#[test]
fn launch_profiles_and_save_rules_are_mapped() {
    let details = to_details(&game(), &[], &root());
    let [play, bonus] = &details.launch_profiles[..] else {
        panic!("expected two profiles");
    };
    assert_eq!(play.arguments.as_deref(), Some("-windowed -novid"));
    assert!(!play.requires_dlc && bonus.requires_dlc);
    assert_eq!(
        (bonus.name.as_str(), bonus.arguments.as_deref()),
        ("Bonus", None)
    );
    let [rule, plain] = &details.save_rules[..] else {
        panic!("expected two rules");
    };
    assert_eq!(rule.location, "{InstallDir}/save");
    assert_eq!(rule.pattern, "*.sav, *.cfg");
    assert!(rule.recursive);
    assert_eq!(rule.platforms.as_deref(), Some("windows, linux"));
    assert!(rule.overrides.is_empty());
    assert_eq!(
        (plain.pattern.as_str(), plain.platforms.as_deref()),
        ("*", None)
    );
}
