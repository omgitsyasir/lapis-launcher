use lapis_engine::{ArtworkImage, ArtworkKind, CanonicalId, GameEntity, StreamKind};
use serde_json::{json, Value};

use super::{logo, screenshots, trailers};

fn local(kind: ArtworkKind, path: &str) -> ArtworkImage {
    ArtworkImage {
        local_path: Some(path.to_owned()),
        ..ArtworkImage::new(kind)
    }
}

fn remote(kind: ArtworkKind, url: &str) -> ArtworkImage {
    ArtworkImage {
        remote_url: Some(url.to_owned()),
        ..ArtworkImage::new(kind)
    }
}

/// The engine does not export its media list types, so lists are built from JSON.
fn list<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap_or_else(|error| panic!("bad fixture: {error}"))
}

fn image_json(image: &ArtworkImage) -> Value {
    serde_json::to_value(image).unwrap_or_default()
}

fn game() -> GameEntity {
    GameEntity::new(CanonicalId::steam(1), "G")
}

#[test]
fn effective_media_wins_over_the_legacy_kinds() {
    let mut game = game();
    game.artwork.images = vec![
        local(ArtworkKind::Logo, "old/logo.png"),
        local(ArtworkKind::Screenshot, "old/s.png"),
        local(ArtworkKind::Video, "old/v.mp4"),
    ];
    game.effective.logo = Some(local(ArtworkKind::Logo, "new/logo.png"));
    let full = image_json(&local(ArtworkKind::Screenshot, "new/s.png"));
    game.effective.screenshots = list(json!([{ "full": full }]));
    game.effective.trailers = list(json!([{ "mp4": "https://example.invalid/t.mp4" }]));
    assert_eq!(logo(&game).as_deref(), Some("new/logo.png"));
    let shots = screenshots(&game);
    assert_eq!(
        (shots[0].full.as_str(), shots[0].thumb.as_str()),
        ("new/s.png", "new/s.png")
    );
    let trailers = trailers(&game);
    assert_eq!(trailers.len(), 1);
    assert_eq!(trailers[0].name, "Trailer");
    assert_eq!(
        trailers[0].mp4.as_deref(),
        Some("https://example.invalid/t.mp4")
    );
}

#[test]
fn legacy_kinds_fill_in_when_effective_is_empty() {
    let mut game = game();
    game.artwork.images = vec![
        local(ArtworkKind::Logo, "old/logo.png"),
        ArtworkImage {
            thumb_path: Some("old/st.png".into()),
            ..local(ArtworkKind::Screenshot, "old/s.png")
        },
        ArtworkImage {
            title: Some("Launch".into()),
            thumb_path: Some("old/p.png".into()),
            local_path: Some("old/v.webm".into()),
            stream_url: Some("https://example.invalid/v.m3u8".into()),
            stream_kind: Some(StreamKind::Hls),
            ..ArtworkImage::new(ArtworkKind::Video)
        },
    ];
    assert_eq!(logo(&game).as_deref(), Some("old/logo.png"));
    assert_eq!(screenshots(&game)[0].thumb, "old/st.png");
    let first = &trailers(&game)[0];
    assert_eq!(first.name, "Launch");
    assert_eq!(first.poster.as_deref(), Some("old/p.png"));
    assert_eq!(first.webm.as_deref(), Some("old/v.webm"));
    assert_eq!(first.mp4, None);
    assert_eq!(first.hls.as_deref(), Some("https://example.invalid/v.m3u8"));
}

#[test]
fn remote_http_urls_are_kept_and_other_values_are_dropped() {
    let mut game = game();
    game.artwork.images = vec![
        remote(ArtworkKind::Screenshot, "https://example.invalid/a.png"),
        remote(ArtworkKind::Screenshot, "http://example.invalid/b.png"),
        remote(ArtworkKind::Screenshot, "ftp://example.invalid/c.png"),
        remote(ArtworkKind::Screenshot, "javascript:alert(1)"),
        ArtworkImage {
            stream_url: Some("file:///x.m3u8".into()),
            stream_kind: Some(StreamKind::Hls),
            ..ArtworkImage::new(ArtworkKind::Video)
        },
    ];
    let full: Vec<_> = screenshots(&game).into_iter().map(|s| s.full).collect();
    assert_eq!(
        full,
        [
            "https://example.invalid/a.png",
            "http://example.invalid/b.png"
        ]
    );
    assert_eq!(trailers(&game)[0].hls, None);
    game.effective.trailers = list(json!([{
        "webm": "data:video/webm;base64,AA", "hls": "http://example.invalid/t.m3u8"
    }]));
    let kept = &trailers(&game)[0];
    assert_eq!(kept.webm, None);
    assert_eq!(kept.hls.as_deref(), Some("http://example.invalid/t.m3u8"));
}

#[test]
fn a_trailer_serializes_as_the_window_shape() {
    let mut game = game();
    game.effective.trailers =
        list(json!([{ "name": "T", "webm": "https://example.invalid/t.webm" }]));
    let value = serde_json::to_value(&trailers(&game)[0]).unwrap_or_default();
    assert_eq!(
        value,
        json!({
            "name": "T", "poster": null, "webm": "https://example.invalid/t.webm",
            "mp4": null, "hls": null
        })
    );
}
