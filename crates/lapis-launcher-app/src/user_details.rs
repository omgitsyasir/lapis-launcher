//! Helpers that turn a game's stored user details back into backend inputs, so partial
//! edits (favorite, artwork, media lists, inline fields) preserve every other field.

use lapis_domain::{GameEntity, MediaOverride, ScreenshotOverride, TrailerOverride};
use lapis_engine::{MediaOverrideInput, ScreenshotInput, TrailerInput, UserDetailsInput};

/// Converts a stored media override into an input that keeps the same file or URL.
pub fn override_to_input(media: &MediaOverride) -> MediaOverrideInput {
    match media {
        MediaOverride::Local { path, .. } => MediaOverrideInput::Stored { path: path.clone() },
        MediaOverride::Remote { url } => MediaOverrideInput::Url { url: url.clone() },
    }
}

pub fn shot_override_to_input(shot: &ScreenshotOverride) -> ScreenshotInput {
    ScreenshotInput {
        full: override_to_input(&shot.full),
        thumb: shot.thumb.as_ref().map(override_to_input),
    }
}

pub fn trailer_override_to_input(trailer: &TrailerOverride) -> TrailerInput {
    TrailerInput {
        name: trailer.name.clone(),
        poster: trailer.poster.as_ref().map(override_to_input),
        webm: trailer.webm.clone(),
        mp4: trailer.mp4.clone(),
        hls: trailer.hls.clone(),
    }
}

/// A full [`UserDetailsInput`] mirroring `game.user`: single artwork slots keep their current
/// override and custom screenshot/trailer lists are re-sent, so writing this back changes
/// nothing. Callers then override only the fields they edit.
pub fn user_details_input(game: &GameEntity) -> UserDetailsInput {
    let u = &game.user;
    UserDetailsInput {
        sort_title: u.sort_title.clone(),
        released_on: u.released_on,
        developers: u.developers.clone(),
        publishers: u.publishers.clone(),
        genres: u.genres.clone(),
        tags: u.tags.clone(),
        completion_status: u.completion_status,
        description: u.description.clone(),
        links: u.links.clone(),
        hidden: u.hidden,
        favorite: u.favorite,
        playtime_seconds_override: u.playtime_seconds_override,
        play_count_override: u.play_count_override,
        last_played_override: u.last_played_override,
        icon: Some(MediaOverrideInput::Keep),
        cover: Some(MediaOverrideInput::Keep),
        background: Some(MediaOverrideInput::Keep),
        logo: Some(MediaOverrideInput::Keep),
        header: Some(MediaOverrideInput::Keep),
        screenshots: u
            .screenshots
            .as_ref()
            .map(|list| list.iter().map(shot_override_to_input).collect()),
        trailers: u
            .trailers
            .as_ref()
            .map(|list| list.iter().map(trailer_override_to_input).collect()),
    }
}

/// Splits a comma-separated field into trimmed, non-empty values.
pub fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// True when `raw` looks like an http(s) address rather than a local file path.
pub fn is_web_url(raw: &str) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapis_domain::{CanonicalId, GameLink, ScreenshotOverride, TrailerOverride};

    #[test]
    fn rebuilds_existing_fields_and_media_lists() {
        let mut game = GameEntity::new(CanonicalId::steam(1), "Game");
        game.user.tags = Some(vec!["RPG".into()]);
        game.user.links = vec![GameLink {
            label: "Wiki".into(),
            url: "https://example.test/wiki".into(),
        }];
        game.user.screenshots = Some(vec![ScreenshotOverride {
            full: MediaOverride::Local {
                path: "g/user/a.png".into(),
                size_bytes: Some(5),
            },
            thumb: None,
        }]);
        game.user.trailers = Some(vec![TrailerOverride {
            name: Some("Trailer".into()),
            poster: Some(MediaOverride::Remote {
                url: "https://example.test/p.jpg".into(),
            }),
            ..Default::default()
        }]);
        let input = user_details_input(&game);
        assert_eq!(input.tags, Some(vec!["RPG".to_owned()]));
        assert_eq!(input.links.len(), 1);
        if let Some(shots) = &input.screenshots {
            assert_eq!(shots.len(), 1);
            assert!(matches!(shots[0].full, MediaOverrideInput::Stored { .. }));
        }
        assert!(input.screenshots.is_some());
        if let Some(trailers) = &input.trailers {
            assert_eq!(trailers.len(), 1);
            assert!(matches!(
                trailers[0].poster,
                Some(MediaOverrideInput::Url { .. })
            ));
        }
        assert!(input.trailers.is_some());
    }

    #[test]
    fn splits_lists_and_detects_urls() {
        assert_eq!(
            split_csv(" Action, , Indie ,"),
            vec!["Action".to_owned(), "Indie".to_owned()]
        );
        assert!(is_web_url("https://example.test/a.png"));
        assert!(!is_web_url("C:\\Games\\a.png"));
    }
}
