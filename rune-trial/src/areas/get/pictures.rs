//! Pictures of games that are not in the library, fetched once while something shows them.

use std::collections::HashMap;

use image::imageops::FilterType;
use rune::Pixels;

use crate::state::State;

/// Steam's header shape, at twice the size a card draws it.
const SIZE: (u32, u32) = (460, 215);
/// Enough for a few screens of results.
const KEPT: usize = 200;

#[derive(Default)]
pub struct Pictures {
    /// `None` while it is on its way or when it could not be had.
    seen: HashMap<String, Option<Pixels>>,
}

impl Pictures {
    pub fn of(&self, url: Option<&String>) -> Option<&Pixels> {
        self.seen.get(url?)?.as_ref()
    }
}

fn read(url: &str) -> Option<Pixels> {
    let image = image::load_from_memory(&crate::media::cache::fetch(url)?).ok()?;
    let image = image.resize_to_fill(SIZE.0, SIZE.1, FilterType::Triangle);
    Some(Pixels::from_rgba(
        SIZE.0,
        SIZE.1,
        image.into_rgba8().into_raw(),
    ))
}

/// Fetches what is not there yet. Extensions name these addresses, so only web ones count.
pub fn want(s: &mut State, urls: impl IntoIterator<Item = String>) {
    // Tests and headless renders stay off the network and out of the player's cache.
    if cfg!(test) || s.prefs.frozen {
        return;
    }
    let store = &mut s.areas.get.pictures;
    if store.seen.len() > KEPT {
        store.seen.clear();
    }
    let mut new: Vec<String> = Vec::new();
    for url in urls {
        let web = url.starts_with("https://") || url.starts_with("http://");
        if web && !store.seen.contains_key(&url) {
            store.seen.insert(url.clone(), None);
            new.push(url);
        }
    }
    // A handful of lanes: faster than one, without a flood of connections.
    let lanes = new.len().min(4);
    for lane in 0..lanes {
        let mine: Vec<String> = new.iter().skip(lane).step_by(lanes).cloned().collect();
        fetch(s, mine);
    }
}

/// One picture after the other, each shown as it comes.
fn fetch(s: &mut State, mut urls: Vec<String>) {
    if urls.is_empty() {
        return;
    }
    let url = urls.remove(0);
    s.aside(
        move || {
            let pixels = read(&url);
            (url, pixels)
        },
        move |s, (url, pixels)| {
            s.areas.get.pictures.seen.insert(url, pixels);
            fetch(s, urls);
        },
    );
}
