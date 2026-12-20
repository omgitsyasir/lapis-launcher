//! Quick one-shot enter transitions shared across views.
//!
//! Every helper uses GPUI's `EffectTransition` (a single eased pass triggered when the
//! element key changes), so idle views schedule no animation frames and the launcher keeps
//! its low CPU/GPU footprint.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{ElementId, IntoElement, ParentElement, Styled, div, px};
use gpui_kit::base::animation::{EffectTransition, ease_out_cubic};

static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);

/// Honors the Appearance → Reduce Motion preference.
pub fn set_reduce_motion(reduced: bool) {
    REDUCE_MOTION.store(reduced, Ordering::Relaxed);
}

fn reduce_motion() -> bool {
    REDUCE_MOTION.load(Ordering::Relaxed)
}

fn motion(duration_ms: u64) -> (Duration, bool) {
    let reduced = reduce_motion();
    let d = if reduced {
        Duration::from_millis(1)
    } else {
        Duration::from_millis(duration_ms)
    };
    (d, reduced)
}

/// Fades a block in and lifts it into place whenever `key` changes (260 ms, 14 px).
pub fn enter_up(key: impl Into<ElementId>, child: impl IntoElement + 'static) -> impl IntoElement {
    let (duration, reduced) = motion(260);
    let distance = if reduced { 0.0 } else { 14.0 };
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .slide_y(px(distance), px(0.0))
        .apply(div().relative().child(child), key)
}

/// Full-page route transition (320 ms, 18 px lift, slight fade).
pub fn enter_page(
    key: impl Into<ElementId>,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    let (duration, reduced) = motion(320);
    let distance = if reduced { 0.0 } else { 18.0 };
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .slide_y(px(distance), px(0.0))
        .apply(div().relative().size_full().child(child), key)
}

/// Slides a block in from the right whenever `key` changes (300 ms, 40 px).
pub fn enter_right(
    key: impl Into<ElementId>,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    let (duration, reduced) = motion(300);
    let distance = if reduced { 0.0 } else { 40.0 };
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .slide_x(px(distance), px(0.0))
        .apply(div().relative().child(child), key)
}
