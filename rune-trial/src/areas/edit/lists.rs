//! The screenshots and trailers as an edited list, and what saving them changes.

use lapis_domain::{GameEntity, MediaOverride};
use lapis_engine::{
    ArtworkImage, ArtworkKind, MediaOverrideInput, ScreenshotInput, TrailerInput, UserDetailsInput,
};

use super::pictures;
use crate::logic::user_details::{is_web_url, shot_override_to_input, trailer_override_to_input};

#[derive(Clone)]
pub struct Shot {
    pub input: ScreenshotInput,
    /// What its preview is read from.
    pub shown: Option<String>,
}

#[derive(Clone)]
pub struct Clip {
    pub input: TrailerInput,
    pub shown: Option<String>,
}

/// What the player did to a list.
#[derive(Clone, Default)]
pub enum List<T> {
    #[default]
    Untouched,
    /// Follow the store again.
    Store,
    Own(Vec<T>),
}

impl<T: Clone> List<T> {
    pub fn touched(&self) -> bool {
        !matches!(self, List::Untouched)
    }

    /// Changes the list, first taken over from what shows now.
    pub fn edit(&mut self, now: Vec<T>, change: impl FnOnce(&mut Vec<T>)) {
        let mut list = match std::mem::take(self) {
            List::Own(list) => list,
            List::Untouched | List::Store => now,
        };
        change(&mut list);
        *self = List::Own(list);
    }
}

impl List<Shot> {
    /// What the edited list shows for `game`.
    pub fn shown(&self, game: &GameEntity) -> Vec<Shot> {
        match self {
            List::Own(list) => list.clone(),
            List::Untouched => shots(game),
            List::Store => store_shots(game),
        }
    }
}

impl List<Clip> {
    pub fn shown(&self, game: &GameEntity) -> Vec<Clip> {
        match self {
            List::Own(list) => list.clone(),
            List::Untouched => clips(game),
            List::Store => store_clips(game),
        }
    }
}

/// The store's own picture by its address, so that no copy is made of it.
fn from_store(image: &ArtworkImage) -> Option<MediaOverrideInput> {
    let url = image.remote_url.clone().filter(|u| is_web_url(u));
    let file = || image.local_path.as_deref().map(pictures::placed);
    url.map(|url| MediaOverrideInput::Url { url })
        .or_else(|| file().map(|f| MediaOverrideInput::File { source: f.into() }))
}

fn store_shots(game: &GameEntity) -> Vec<Shot> {
    let art = &game.artwork;
    let mut pairs: Vec<_> = art
        .screenshots
        .iter()
        .map(|s| (&s.full, s.thumb.as_ref()))
        .collect();
    if pairs.is_empty() {
        let mut older: Vec<_> = art.images.iter().collect();
        older.retain(|i| i.kind == ArtworkKind::Screenshot);
        older.sort_by_key(|i| i.sort_order);
        pairs.extend(older.into_iter().map(|image| (image, None)));
    }
    let made = pairs.into_iter().filter_map(|(full, thumb)| {
        let small = thumb.and_then(pictures::source);
        Some(Shot {
            shown: small.or_else(|| pictures::source(full)),
            input: ScreenshotInput {
                full: from_store(full)?,
                thumb: thumb.and_then(from_store),
            },
        })
    });
    made.collect()
}

fn store_clips(game: &GameEntity) -> Vec<Clip> {
    let made = game.artwork.trailers.iter().map(|trailer| Clip {
        input: TrailerInput {
            name: trailer.name.clone(),
            poster: trailer.poster.as_ref().and_then(from_store),
            webm: trailer.webm.clone(),
            mp4: trailer.mp4.clone(),
            hls: trailer.hls.clone(),
        },
        shown: trailer.poster.as_ref().and_then(pictures::source),
    });
    made.collect()
}

/// The screenshots that show now, as inputs that keep them.
fn shots(game: &GameEntity) -> Vec<Shot> {
    let shown = &game.effective.screenshots;
    match &game.user.screenshots {
        Some(own) => own
            .iter()
            .enumerate()
            .map(|(i, shot)| {
                let small = shown.get(i).and_then(|s| {
                    let thumb = s.thumb.as_ref().and_then(pictures::source);
                    thumb.or_else(|| pictures::source(&s.full))
                });
                Shot {
                    input: shot_override_to_input(shot),
                    shown: small,
                }
            })
            .collect(),
        None => store_shots(game),
    }
}

fn clips(game: &GameEntity) -> Vec<Clip> {
    let shown = &game.effective.trailers;
    let poster = |i: usize| shown.get(i)?.poster.as_ref().and_then(pictures::source);
    match &game.user.trailers {
        Some(own) => own
            .iter()
            .enumerate()
            .map(|(i, trailer)| Clip {
                input: trailer_override_to_input(trailer),
                shown: poster(i),
            })
            .collect(),
        None => store_clips(game),
    }
}

/// Writes the edited lists into `details`; an untouched one stays as it is.
pub fn put(details: &mut UserDetailsInput, shots: &List<Shot>, clips: &List<Clip>) {
    match shots {
        List::Untouched => {}
        List::Store => details.screenshots = None,
        List::Own(list) => {
            details.screenshots = Some(list.iter().map(|s| s.input.clone()).collect());
        }
    }
    match clips {
        List::Untouched => {}
        List::Store => details.trailers = None,
        List::Own(list) => details.trailers = Some(list.iter().map(|c| c.input.clone()).collect()),
    }
}

/// How many of the player's own picture files the library would delete with this save.
pub fn dropped(game: &GameEntity, shots: &List<Shot>, clips: &List<Clip>) -> usize {
    let mut after = crate::logic::user_details::user_details_input(game);
    put(&mut after, shots, clips);
    let shot = after
        .screenshots
        .iter()
        .flatten()
        .flat_map(|s| [Some(&s.full), s.thumb.as_ref()]);
    let poster = after.trailers.iter().flatten().map(|t| t.poster.as_ref());
    let kept: Vec<&str> = shot
        .chain(poster)
        .filter_map(|input| match input {
            Some(MediaOverrideInput::Stored { path }) => Some(path.as_str()),
            _ => None,
        })
        .collect();
    let user = &game.user;
    let shots = user.screenshots.iter().flatten();
    let held = shots
        .flat_map(|s| [Some(&s.full), s.thumb.as_ref()])
        .chain(user.trailers.iter().flatten().map(|t| t.poster.as_ref()));
    held.flatten()
        .filter(|media| match media {
            MediaOverride::Local { path, .. } => !kept.contains(&path.as_str()),
            MediaOverride::Remote { .. } => false,
        })
        .count()
}

/// A trailer from what was typed; at least one stream is needed.
pub fn clip(name: &str, poster: &str, mp4: &str, webm: &str, hls: &str) -> Result<Clip, String> {
    let stream = |text: &str, kind: &str| match text.trim() {
        "" => Ok(None),
        url if is_web_url(url) => Ok(Some(url.to_string())),
        _ => Err(format!(
            "The {kind} address must start with https:// or http://."
        )),
    };
    let (mp4, webm, hls) = (
        stream(mp4, "MP4")?,
        stream(webm, "WebM")?,
        stream(hls, "HLS")?,
    );
    if mp4.is_none() && webm.is_none() && hls.is_none() {
        return Err("A trailer needs at least one video address.".into());
    }
    let text = |t: &str| Some(t.trim().to_string()).filter(|t| !t.is_empty());
    let poster = text(poster);
    Ok(Clip {
        shown: poster.clone(),
        input: TrailerInput {
            name: text(name),
            poster: poster.as_deref().map(super::artwork::input),
            webm,
            mp4,
            hls,
        },
    })
}

/// Moves the item at `at` one place; staying put at either end.
pub fn shift<T>(list: &mut [T], at: usize, later: bool) {
    let to = if later { at + 1 } else { at.wrapping_sub(1) };
    if at < list.len() && to < list.len() {
        list.swap(at, to);
    }
}

#[cfg(test)]
#[path = "lists_tests.rs"]
mod tests;
