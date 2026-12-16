use tokio::time::Instant;

use super::{decide, Tracker, DEBOUNCE};

#[test]
fn visible_only_when_shown_and_not_minimised() {
    assert!(decide(true, false));
    assert!(!decide(true, true));
    assert!(!decide(false, false));
    assert!(!decide(false, true));
}

#[test]
fn an_unchanged_state_sends_nothing() {
    let start = Instant::now();
    let mut tracker = Tracker::new(true);
    assert_eq!(tracker.observe(true, start), None);
    assert_eq!(tracker.observe(true, start + DEBOUNCE * 5), None);
}

#[test]
fn a_change_is_sent_once_it_has_held_for_the_debounce() {
    let start = Instant::now();
    let mut tracker = Tracker::new(true);
    assert_eq!(tracker.observe(false, start), None);
    assert_eq!(tracker.observe(false, start + DEBOUNCE / 2), None);
    assert_eq!(tracker.observe(false, start + DEBOUNCE), Some(false));
    // Sent only on change: the same state again says nothing.
    assert_eq!(tracker.observe(false, start + DEBOUNCE * 3), None);
}

#[test]
fn a_flicker_back_sends_nothing() {
    let start = Instant::now();
    let mut tracker = Tracker::new(true);
    assert_eq!(tracker.observe(false, start), None);
    assert_eq!(tracker.observe(true, start + DEBOUNCE / 2), None);
    assert_eq!(tracker.observe(true, start + DEBOUNCE * 2), None);
    // The wait starts again after the flicker.
    assert_eq!(tracker.observe(false, start + DEBOUNCE * 2), None);
    assert_eq!(
        tracker.observe(false, start + DEBOUNCE * 2 + DEBOUNCE / 2),
        None
    );
    assert_eq!(tracker.observe(false, start + DEBOUNCE * 3), Some(false));
}

#[test]
fn restoring_is_sent_after_hiding() {
    let start = Instant::now();
    let mut tracker = Tracker::new(false);
    assert_eq!(tracker.observe(true, start), None);
    assert_eq!(tracker.observe(true, start + DEBOUNCE), Some(true));
}
