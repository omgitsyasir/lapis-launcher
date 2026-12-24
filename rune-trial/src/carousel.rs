//! The featured card's slideshow: it turns every few seconds and waits while hovered.

use std::time::Duration;

use rune::Tx;

use crate::areas::library::front::front;
use crate::state::{Page, State};

pub const SLIDE_SECONDS: f64 = 6.0;
/// Turns to sit out after the player chose a slide.
const RESTS: u8 = 2;

#[derive(Default)]
pub struct Carousel {
    /// When the current slide appeared, and which it was.
    since: Option<(f64, usize)>,
    rests: u8,
    pub over_card: bool,
    pub over_list: bool,
}

impl Carousel {
    pub fn hovered(&self) -> bool {
        self.over_card || self.over_list
    }
}

/// The game `steps` slides from the one that shows.
fn beside(state: &State, steps: isize) -> Option<usize> {
    let slides = &front(state).featured;
    let count = slides.len() as isize;
    let next = match slides.iter().position(|&g| g == state.focus) {
        Some(now) => (now as isize + steps).rem_euclid(count.max(1)),
        // A game from outside the slides was looked at: start over.
        None => 0,
    };
    slides.get(next as usize).copied()
}

/// Shows the next or the last slide, and lets it stay a while.
pub fn step(state: &mut State, steps: isize) {
    if let Some(game) = beside(state, steps) {
        choose(state, game);
    }
}

pub fn choose(state: &mut State, game: usize) {
    state.focus = game;
    state.carousel.rests = RESTS;
}

/// Called from `AppSpec::poll`; true when the slide turned.
pub fn tick(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    let showing = state.page == Page::Home
        && !state.palette_open
        && state.prefs.carousel
        && !state.ui.reduce_motion;
    if !showing {
        state.carousel = Carousel::default();
        return false;
    }
    if front(state).featured.len() < 2 {
        return false;
    }
    let since = match state.carousel.since {
        // A dot or a list row chose another game: its turn starts now.
        Some((since, slide)) if slide == state.focus && !state.carousel.hovered() => since,
        _ => now,
    };
    let mut due = now - since >= SLIDE_SECONDS;
    let since = if due { now } else { since };
    if due && state.carousel.rests > 0 {
        state.carousel.rests -= 1;
        due = false;
    }
    if due && let Some(next) = beside(state, 1) {
        state.focus = next;
    }
    state.carousel.since = Some((since, state.focus));
    if !state.carousel.hovered() {
        let left = (SLIDE_SECONDS - (now - since)).max(0.05);
        tx.wake_after(Duration::from_secs_f64(left));
    }
    due
}
