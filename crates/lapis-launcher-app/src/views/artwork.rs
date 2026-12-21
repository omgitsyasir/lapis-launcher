//! Where a card's or hero's picture comes from: a local copy when one exists on disk, else
//! the remote address that the view decodes into its own image cache.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Img, img};
use lapis_domain::{ArtworkImage, ArtworkKind, GameEntity};

use crate::image_cache::CachedImage;

/// Every artwork slot a card or hero can show.
pub const CARD_KINDS: [ArtworkKind; 5] = [
    ArtworkKind::Poster,
    ArtworkKind::Hero,
    ArtworkKind::Header,
    ArtworkKind::Logo,
    ArtworkKind::Icon,
];

/// A picture on disk, or an http(s) address still to be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtworkSource {
    Local(PathBuf),
    Remote(String),
}

/// The effective artwork slot of `game` for `kind`.
fn effective(game: &GameEntity, kind: ArtworkKind) -> Option<&ArtworkImage> {
    match kind {
        ArtworkKind::Poster => game.effective.cover.as_ref(),
        ArtworkKind::Hero => game.effective.background.as_ref(),
        ArtworkKind::Header => game.effective.header.as_ref(),
        ArtworkKind::Logo => game.effective.logo.as_ref(),
        ArtworkKind::Icon => game.effective.icon.as_ref(),
        _ => None,
    }
}

/// The source of one artwork image: its local file when it is on disk, else its remote URL.
pub fn source(art: Option<&ArtworkImage>, media_root: Option<&Path>) -> Option<ArtworkSource> {
    let art = art?;
    if let Some(rel) = art
        .local_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        let candidate = Path::new(rel);
        let full = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else if let Some(root) = media_root {
            root.join(candidate)
        } else {
            candidate.to_path_buf()
        };
        if full.is_file() {
            return Some(ArtworkSource::Local(full));
        }
    }
    let url = art
        .remote_url
        .as_deref()
        .map(str::trim)
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))?;
    Some(ArtworkSource::Remote(url.to_owned()))
}

/// The first artwork of `kinds` that has a local file, else the first with a remote address.
/// Local copies win even when they come from a later kind, as the library always did.
pub fn resolve(
    game: &GameEntity,
    media_root: Option<&Path>,
    kinds: &[ArtworkKind],
) -> Option<ArtworkSource> {
    let candidates = || {
        kinds.iter().flat_map(move |kind| {
            [effective(game, *kind), game.artwork.first(*kind)]
                .into_iter()
                .flatten()
        })
    };
    candidates()
        .find_map(|art| match source(Some(art), media_root) {
            Some(local @ ArtworkSource::Local(_)) => Some(local),
            _ => None,
        })
        .or_else(|| candidates().find_map(|art| source(Some(art), media_root)))
}

/// A game's logo, preferring the effective override, then the provider's stored logo.
pub fn resolve_logo(game: &GameEntity, media_root: Option<&Path>) -> Option<ArtworkSource> {
    [
        game.effective.logo.as_ref(),
        game.artwork.logo.as_ref(),
        game.artwork.first(ArtworkKind::Logo),
    ]
    .into_iter()
    .find_map(|art| source(art, media_root))
}

/// The decoded image for a remote address, once the view's cache holds it.
pub fn cached(cache: &HashMap<String, CachedImage>, url: &str) -> Option<Arc<gpui::RenderImage>> {
    match cache.get(url) {
        Some(CachedImage::Ready(image)) => Some(image.clone()),
        _ => None,
    }
}

/// An image element for `source`; `None` while a remote address is still loading.
pub fn image(source: &ArtworkSource, cache: &HashMap<String, CachedImage>) -> Option<Img> {
    match source {
        ArtworkSource::Local(path) => Some(img(path.clone())),
        ArtworkSource::Remote(url) => cached(cache, url).map(img),
    }
}

/// The remote addresses among `kinds` that have no local file, for a view to preload.
pub fn remote_urls(
    game: &GameEntity,
    media_root: Option<&Path>,
    kinds: &[ArtworkKind],
) -> Vec<String> {
    let mut urls = Vec::new();
    for kind in kinds {
        for art in [effective(game, *kind), game.artwork.first(*kind)]
            .into_iter()
            .flatten()
        {
            if let Some(ArtworkSource::Remote(url)) = source(Some(art), media_root)
                && !urls.contains(&url)
            {
                urls.push(url);
            }
        }
    }
    urls
}

#[cfg(test)]
#[path = "artwork_tests.rs"]
mod tests;
