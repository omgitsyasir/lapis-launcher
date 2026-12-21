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

/// Fades a block in place whenever `key` changes (180 ms). Pages "blink" in while the
/// navigation highlight slides underneath, keeping view switches calm and quick.
pub fn fade_in(key: impl Into<ElementId>, child: impl IntoElement + 'static) -> impl IntoElement {
    let (duration, reduced) = motion(180);
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .apply(div().relative().size_full().child(child), key)
}

/// Slides a block in from `from_x` pixels (negative = from the left) with a quick fade.
/// Used by the Home featured carousel when stepping between games.
pub fn slide_in_x(
    key: impl Into<ElementId>,
    from_x: f32,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    let (duration, reduced) = motion(280);
    let distance = if reduced { 0.0 } else { from_x };
    let from = if reduced { 1.0 } else { 0.0 };
    EffectTransition::new(duration)
        .ease(ease_out_cubic)
        .fade(from, 1.0)
        .slide_x(px(distance), px(0.0))
        .apply(div().relative().child(child), key)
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

/// Like [`enter_right`], but the animated wrapper fills its container so it can sit inside a
/// fixed-size resizable panel (the Activity drawer).
pub fn enter_right_fill(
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
        .apply(div().relative().size_full().child(child), key)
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
