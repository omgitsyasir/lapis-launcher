//! The featured card's slideshow: it turns every few seconds and waits while hovered.

use std::time::Duration;

use rune::Tx;

use crate::state::{Page, State};

pub const SLIDE_SECONDS: f64 = 6.0;
/// How many games take turns.
pub const SLIDES: usize = 8;

#[derive(Default)]
pub struct Carousel {
    /// When the current slide appeared, and which it was.
    since: Option<(f64, usize)>,
    pub over_card: bool,
    pub over_list: bool,
}

impl Carousel {
    pub fn hovered(&self) -> bool {
        self.over_card || self.over_list
    }
}

/// Called from `AppSpec::poll`; true when the slide turned.
pub fn tick(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    let showing = state.page == Page::Home && !state.palette_open && state.prefs.carousel;
    if !showing {
        state.carousel = Carousel::default();
        return false;
    }
    let count = state.games.len().min(SLIDES);
    if count < 2 {
        return false;
    }
    let since = match state.carousel.since {
        // A dot or a list row chose another game: its turn starts now.
        Some((since, slide)) if slide == state.focus && !state.carousel.hovered() => since,
        _ => now,
    };
    let due = now - since >= SLIDE_SECONDS;
    if due {
        state.focus = (state.focus + 1) % count;
    }
    let since = if due { now } else { since };
    state.carousel.since = Some((since, state.focus));
    if !state.carousel.hovered() {
        let left = (SLIDE_SECONDS - (now - since)).max(0.05);
        tx.wake_after(Duration::from_secs_f64(left));
    }
    due
}
