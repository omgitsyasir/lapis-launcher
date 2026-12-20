//! Logo, screenshots and trailers of a game's details. Pure: the game's local paths are
//! already absolute. The player's choice (`effective`) wins; records written before
//! lapis-core beta.5 only have the old artwork kinds, which fill in when it is empty.

use lapis_engine::{ArtworkImage, ArtworkKind, GameEntity, StreamKind};

use crate::details_dto::{Screenshot, Trailer};

fn is_web(address: &str) -> bool {
    address.starts_with("https://") || address.starts_with("http://")
}

/// A cached file's absolute path, else its remote address when that is http(s).
fn source(image: &ArtworkImage) -> Option<String> {
    image
        .local_path
        .clone()
        .or_else(|| image.remote_url.clone().filter(|url| is_web(url)))
}

fn web(address: &Option<String>) -> Option<String> {
    address.clone().filter(|url| is_web(url))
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

pub fn logo(game: &GameEntity) -> Option<String> {
    if let Some(logo) = &game.effective.logo {
        return source(logo);
    }
    sorted(game, ArtworkKind::Logo).into_iter().find_map(source)
}

pub fn screenshots(game: &GameEntity) -> Vec<Screenshot> {
    if !game.effective.screenshots.is_empty() {
        return game
            .effective
            .screenshots
            .iter()
            .filter_map(|shot| {
                let full = source(&shot.full)?;
                let thumb = shot.thumb.as_ref().and_then(source);
                Some(Screenshot {
                    thumb: thumb.unwrap_or_else(|| full.clone()),
                    full,
                })
            })
            .collect();
    }
    sorted(game, ArtworkKind::Screenshot)
        .into_iter()
        .filter_map(|image| {
            let full = source(image)?;
            let thumb = image.thumb_path.clone().unwrap_or_else(|| full.clone());
            Some(Screenshot { thumb, full })
        })
        .collect()
}

pub fn trailers(game: &GameEntity) -> Vec<Trailer> {
    if !game.effective.trailers.is_empty() {
        return game
            .effective
            .trailers
            .iter()
            .map(|trailer| Trailer {
                name: trailer.name.clone().unwrap_or_else(|| "Trailer".to_owned()),
                poster: trailer.poster.as_ref().and_then(source),
                webm: web(&trailer.webm),
                mp4: web(&trailer.mp4),
                hls: web(&trailer.hls),
            })
            .collect();
    }
    sorted(game, ArtworkKind::Video)
        .into_iter()
        .map(|image| {
            let video = source(image);
            let webm = video.as_ref().filter(|v| v.ends_with(".webm")).cloned();
            Trailer {
                name: image.title.clone().unwrap_or_else(|| "Trailer".to_owned()),
                poster: image.thumb_path.clone(),
                mp4: video.filter(|v| webm.as_ref() != Some(v)),
                webm,
                hls: web(&image.stream_url).filter(|_| image.stream_kind == Some(StreamKind::Hls)),
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "details_media_tests.rs"]
mod tests;
