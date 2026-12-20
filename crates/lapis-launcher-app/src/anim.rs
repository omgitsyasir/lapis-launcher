//! Quick one-shot enter/exit transitions and shared-value motion helpers.
//!
//! Every helper uses GPUI's `EffectTransition` (a single eased pass triggered when the
//! element key changes) or `motion::transition` (a single keyed value pass), so idle views
//! schedule no animation frames and the launcher keeps its low CPU/GPU footprint.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{App, ElementId, Hsla, IntoElement, ParentElement, Styled, Window, div, px};
use gpui_kit::base::animation::{EffectTransition, ease_out_cubic};
use gpui_kit::base::motion::{Transition, TransitionId, transition};

static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);

/// Honors the Appearance → Reduce Motion preference.
pub fn set_reduce_motion(reduced: bool) {
    REDUCE_MOTION.store(reduced, Ordering::Relaxed);
}

/// Current Reduce Motion preference.
pub fn reduce_motion_enabled() -> bool {
    REDUCE_MOTION.load(Ordering::Relaxed)
}

fn motion(duration_ms: u64) -> (Duration, bool) {
    let reduced = reduce_motion_enabled();
    let d = if reduced {
        Duration::from_millis(1)
    } else {
        Duration::from_millis(duration_ms)
    };
    (d, reduced)
}

/// Fades a block in and lifts it into place whenever `key` changes (300 ms, 18 px).
pub fn enter_up(key: impl Into<ElementId>, child: impl IntoElement + 'static) -> impl IntoElement {
    let (duration, reduced) = motion(300);
    let distance = if reduced { 0.0 } else { 18.0 };
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .slide_y(px(distance), px(0.0))
        .apply(div().relative().child(child), key)
}

/// Full-page route transition (380 ms, 26 px lift, fade + tiny horizontal settle).
pub fn enter_page(
    key: impl Into<ElementId>,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    let (duration, reduced) = motion(380);
    let distance = if reduced { 0.0 } else { 26.0 };
    let drift = if reduced { 0.0 } else { 8.0 };
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .slide_y(px(distance), px(0.0))
        .slide_x(px(drift), px(0.0))
        .apply(div().relative().size_full().child(child), key)
}

/// Slides a block in from the right whenever `key` changes (340 ms, 56 px).
pub fn enter_right(
    key: impl Into<ElementId>,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    let (duration, reduced) = motion(340);
    let distance = if reduced { 0.0 } else { 56.0 };
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .slide_x(px(distance), px(0.0))
        .apply(div().relative().child(child), key)
}

/// Fades/slides a block out to the right (toast exit). Mount under a fresh key to trigger.
pub fn exit_right(
    key: impl Into<ElementId>,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    let (duration, reduced) = motion(200);
    let distance = if reduced { 0.0 } else { 48.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(1.0, 0.0)
        .slide_x(px(0.0), px(distance))
        .apply(div().relative().child(child), key)
}

/// Smoothly interpolates a scalar toward `target` (used for sliding underlines/indicators).
pub fn slide_to(
    id: impl Into<TransitionId>,
    target: f32,
    duration_ms: u64,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    if reduce_motion_enabled() {
        return target;
    }
    transition(
        id,
        target,
        Transition::new(Duration::from_millis(duration_ms)),
        window,
        cx,
    )
}

/// Smoothly interpolates a color toward `target` for animated chip/selection states.
pub fn animate_color(
    id: impl Into<TransitionId>,
    target: Hsla,
    duration_ms: u64,
    window: &mut Window,
    cx: &mut App,
) -> Hsla {
    if reduce_motion_enabled() {
        return target;
    }
    transition(
        id,
        target,
        Transition::new(Duration::from_millis(duration_ms)),
        window,
        cx,
    )
}
