//! Previews of pictures from files and web addresses, decoded off the window's thread.

use std::collections::HashMap;
use std::path::Path;

use image::imageops::FilterType;
use lapis_engine::ArtworkImage;
use rune::{El, Pixels, SurfaceFit, el, text};

use crate::media::cache;
use crate::state::State;
use crate::theme::*;

/// The largest preview: sharp enough for a card, small enough to keep fifty of them.
const LARGEST: (u32, u32) = (480, 320);

pub enum Preview {
    Loading,
    Ready(Pixels),
    Failed,
}

/// By source: an absolute path or a web address.
#[derive(Default)]
pub struct Store(HashMap<String, Preview>);

/// Where the picture is: its cached file, or else its address.
pub fn source(image: &ArtworkImage) -> Option<String> {
    let file = image.local_path.as_deref().map(placed);
    let url = image.remote_url.clone().filter(|u| !u.is_empty());
    file.or(url)
}

/// The engine names most files in full, and a few inside its media folder.
pub fn placed(path: &str) -> String {
    if Path::new(path).is_absolute() {
        return path.into();
    }
    let data = crate::extensions::data_dir().unwrap_or_default();
    data.join("media").join(path).display().to_string()
}

fn decode(source: &str) -> Option<Pixels> {
    let img = image::load_from_memory(&cache::read(source)?).ok()?;
    let (w, h) = LARGEST;
    let img = if img.width() > w || img.height() > h {
        img.resize(w, h, FilterType::Triangle)
    } else {
        img
    };
    let img = img.into_rgba8();
    let (w, h) = img.dimensions();
    Some(Pixels::from_rgba(w, h, img.into_raw()))
}

/// Starts decoding the pictures that were not asked for yet.
pub fn want(s: &mut State, sources: impl IntoIterator<Item = String>) {
    for source in sources {
        if s.areas.edit.pictures.0.contains_key(&source) {
            continue;
        }
        let at = source.clone();
        s.areas.edit.pictures.0.insert(at.clone(), Preview::Loading);
        s.aside(
            move || decode(&source),
            move |s, pixels| {
                // The page may have moved on to another game.
                if let Some(preview) = s.areas.edit.pictures.0.get_mut(&at) {
                    *preview = pixels.map_or(Preview::Failed, Preview::Ready);
                }
            },
        );
    }
}

/// The preview in a box of its own, or why there is none.
pub fn show(s: &State, source: Option<&str>, width: f32, height: f32, fit: SurfaceFit) -> El {
    let frame = el()
        .size(width, height)
        .clip_rounded(10.0)
        .center()
        .fill(veil(0.035))
        .border(1.0, edge());
    let found = source.map(|source| s.areas.edit.pictures.0.get(source));
    let words = match found {
        Some(Some(Preview::Ready(pixels))) => {
            return frame.child(el().size(width, height).pixels_fit(pixels, fit));
        }
        Some(Some(Preview::Failed)) => "Could not be opened",
        Some(_) => "Loading…",
        None => "No picture",
    };
    frame.child(text(words).font(LABEL).color(muted()))
}

/// Fetches the player's own web pictures the library wears but has not downloaded yet, then
/// puts them on. Until then the store's stay.
pub fn fetch_missing(s: &mut State) {
    let mut urls: Vec<String> = s
        .games
        .iter()
        .flat_map(|g| g.meta.unfetched.clone())
        .collect();
    urls.sort();
    urls.dedup();
    if urls.is_empty() {
        return;
    }
    s.aside(
        move || urls.iter().filter_map(|url| cache::fetch(url)).count(),
        |s, fetched| {
            if fetched > 0 {
                s.reload_library();
            }
        },
    );
}
