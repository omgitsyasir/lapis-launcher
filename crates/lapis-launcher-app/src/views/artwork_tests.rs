use super::*;
use lapis_domain::{ArtworkImage, CanonicalId, EffectiveDetails, MediaOverride};

fn game(images: Vec<ArtworkImage>) -> Result<GameEntity, Box<dyn std::error::Error>> {
    let canonical = CanonicalId::parse("steam:4150720")?;
    let mut game = GameEntity::new(canonical, "Drunken Goddess Reflux");
    game.artwork.images = images;
    game.effective = EffectiveDetails::of(&game);
    Ok(game)
}

#[test]
fn local_files_win_over_remote_addresses_and_remote_is_the_fallback()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("lapis-artwork-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir)?;
    let local = dir.join("header.jpg");
    std::fs::write(&local, b"jpg")?;
    let poster = ArtworkImage {
        remote_url: Some("https://example.invalid/poster.jpg".into()),
        ..ArtworkImage::new(ArtworkKind::Poster)
    };
    let header = ArtworkImage {
        local_path: Some(local.to_string_lossy().into_owned()),
        ..ArtworkImage::new(ArtworkKind::Header)
    };
    let found = resolve(
        &game(vec![poster.clone(), header])?,
        Some(&dir),
        &[ArtworkKind::Poster, ArtworkKind::Header],
    );
    assert_eq!(found, Some(ArtworkSource::Local(local)));
    let fallback = resolve(&game(vec![poster])?, Some(&dir), &[ArtworkKind::Poster]);
    assert_eq!(
        fallback,
        Some(ArtworkSource::Remote(
            "https://example.invalid/poster.jpg".into()
        ))
    );
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn a_remote_logo_override_is_the_logo_source() -> Result<(), Box<dyn std::error::Error>> {
    let stored = ArtworkImage {
        local_path: Some("/not/used/logo.png".into()),
        ..ArtworkImage::new(ArtworkKind::Logo)
    };
    let mut g = game(vec![stored])?;
    g.user.logo = Some(MediaOverride::Remote {
        url: "https://example.invalid/logo.png".into(),
    });
    g.effective = EffectiveDetails::of(&g);
    assert_eq!(
        resolve_logo(&g, None),
        Some(ArtworkSource::Remote(
            "https://example.invalid/logo.png".into()
        ))
    );
    assert_eq!(
        remote_urls(&g, None, &CARD_KINDS),
        vec!["https://example.invalid/logo.png".to_owned()]
    );
    Ok(())
}
