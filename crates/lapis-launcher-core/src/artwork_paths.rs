//! Artwork paths come from the engine relative to its media folder, with `/`.
//! The window needs absolute ones. Anything that could leave the folder is dropped.

use std::path::Path;

use lapis_engine::{Achievement, ArtworkImage, GameEntity};

/// `root` plus `relative`, or `None` for an empty, absolute or climbing path.
pub fn absolute(root: &Path, relative: &str) -> Option<String> {
    let mut full = root.to_path_buf();
    for part in relative.split(['/', '\\']) {
        // An empty first part is a leading slash; `:` is a drive or a stream.
        if part.is_empty() || part == "." || part == ".." || part.contains(':') {
            return None;
        }
        full.push(part);
    }
    full.into_os_string().into_string().ok()
}

fn fix(path: &mut Option<String>, root: &Path) {
    *path = path.as_deref().and_then(|path| absolute(root, path));
}

fn image(image: &mut ArtworkImage, root: &Path) {
    fix(&mut image.local_path, root);
    fix(&mut image.thumb_path, root);
}

fn optional(art: &mut Option<ArtworkImage>, root: &Path) {
    if let Some(art) = art {
        image(art, root);
    }
}

/// Screenshots and trailer posters of artwork or effective details (their list types are
/// not exported by the engine, hence a macro).
macro_rules! media {
    ($details:expr, $root:expr) => {
        for shot in &mut $details.screenshots {
            image(&mut shot.full, $root);
            optional(&mut shot.thumb, $root);
        }
        for trailer in &mut $details.trailers {
            optional(&mut trailer.poster, $root);
        }
    };
}

/// Makes every local path of the game's artwork and DLC headers absolute.
pub fn absolutize(game: &mut GameEntity, root: &Path) {
    game.artwork.images.iter_mut().for_each(|i| image(i, root));
    optional(&mut game.artwork.logo, root);
    media!(game.artwork, root);
    for dlc in &mut game.dlc {
        if let Some(header) = &mut dlc.header {
            image(header, root);
        }
    }
    let effective = &mut game.effective;
    for art in [
        &mut effective.icon,
        &mut effective.cover,
        &mut effective.background,
    ]
    .into_iter()
    .flatten()
    {
        image(art, root);
    }
    optional(&mut effective.logo, root);
    media!(effective, root);
}

/// Makes every local icon path of the achievements absolute.
pub fn absolutize_achievements(achievements: &mut [Achievement], root: &Path) {
    for definition in achievements.iter_mut().map(|a| &mut a.definition) {
        for icon in [&mut definition.icon, &mut definition.icon_locked]
            .into_iter()
            .flatten()
        {
            image(icon, root);
        }
    }
}

#[cfg(test)]
mod tests {
    use lapis_engine::{ArtworkKind, CanonicalId};

    use super::*;

    #[test]
    fn relative_paths_go_under_the_root_and_others_are_dropped() {
        let root = Path::new("media");
        assert_eq!(
            absolute(root, "id/poster.png"),
            Some(
                root.join("id")
                    .join("poster.png")
                    .to_string_lossy()
                    .into_owned()
            )
        );
        for bad in ["", "/a.png", "../a.png", "a/../b", "C:/a.png", "a\\..\\b"] {
            assert_eq!(absolute(root, bad), None, "{bad}");
        }
    }

    #[test]
    fn a_game_is_rewritten_in_place() {
        let mut game = GameEntity::new(CanonicalId::steam(1), "G");
        let mut poster = ArtworkImage::new(ArtworkKind::Poster);
        poster.local_path = Some("g/p.png".into());
        poster.thumb_path = Some("../t.png".into());
        game.artwork.images.push(poster);
        absolutize(&mut game, Path::new("media"));
        let poster = &game.artwork.images[0];
        assert!(
            poster
                .local_path
                .as_deref()
                .is_some_and(|p| p.starts_with("media"))
        );
        assert_eq!(poster.thumb_path, None);
    }

    #[test]
    fn effective_artwork_is_rewritten_too() {
        let mut game = GameEntity::new(CanonicalId::steam(1), "G");
        let mut cover = ArtworkImage::new(ArtworkKind::Poster);
        cover.local_path = Some("g/user/x.png".into());
        let mut bad = ArtworkImage::new(ArtworkKind::Poster);
        bad.local_path = Some("../x.png".into());
        game.effective.cover = Some(cover);
        game.effective.background = Some(bad);
        absolutize(&mut game, Path::new("media"));
        let cover = game
            .effective
            .cover
            .as_ref()
            .and_then(|c| c.local_path.as_deref());
        assert!(cover.is_some_and(|p| p.starts_with("media")));
        let bad = game
            .effective
            .background
            .as_ref()
            .map(|b| b.local_path.clone());
        assert_eq!(bad, Some(None));
    }

    fn parse<T: serde::de::DeserializeOwned + Default>(value: serde_json::Value) -> T {
        serde_json::from_value(value).unwrap_or_default()
    }

    #[test]
    fn media_overrides_are_rewritten_in_artwork_and_effective() {
        let local = |path: &str| {
            let mut art = ArtworkImage::new(ArtworkKind::Screenshot);
            art.local_path = Some(path.to_owned());
            art
        };
        let media = || {
            (
                serde_json::json!([{"full": local("g/s.png"), "thumb": local("../t.png")}]),
                serde_json::json!([{"poster": local("g/p.png")}]),
            )
        };
        let mut game = GameEntity::new(CanonicalId::steam(1), "G");
        game.artwork.logo = Some(local("g/l.png"));
        game.artwork.screenshots = parse(media().0);
        game.artwork.trailers = parse(media().1);
        game.effective.logo = Some(local("g/l.png"));
        game.effective.screenshots = parse(media().0);
        game.effective.trailers = parse(media().1);
        absolutize(&mut game, Path::new("media"));
        let rooted = |art: Option<&ArtworkImage>| {
            art.and_then(|a| a.local_path.as_deref())
                .is_some_and(|p| p.starts_with("media"))
        };
        assert!(rooted(game.artwork.logo.as_ref()));
        assert!(rooted(game.effective.logo.as_ref()));
        assert_eq!(game.artwork.screenshots.len(), 1);
        assert_eq!(game.effective.trailers.len(), 1);
        for (shot, trailer) in [
            (&game.artwork.screenshots[0], &game.artwork.trailers[0]),
            (&game.effective.screenshots[0], &game.effective.trailers[0]),
        ] {
            assert!(rooted(Some(&shot.full)));
            let thumb = shot.thumb.as_ref().map(|t| t.local_path.clone());
            assert_eq!(thumb, Some(None));
            assert!(rooted(trailer.poster.as_ref()));
        }
    }
}
