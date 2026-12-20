//! Quick one-shot enter transitions shared across views.
//!
//! Every helper uses GPUI's `EffectTransition` (a single eased pass triggered when the
//! element key changes), so idle views schedule no animation frames and the launcher keeps
//! its low CPU/GPU footprint.

use std::time::Duration;

use gpui::{ElementId, IntoElement, ParentElement, Styled, div, px};
use gpui_kit::base::animation::{EffectTransition, ease_out_cubic};

/// Fast UI motion (150 ms) tuned to feel immediate rather than decorative.
const FAST: Duration = Duration::from_millis(150);

/// Fades a block in and lifts it slightly into place whenever `key` changes.
pub fn enter_up(key: impl Into<ElementId>, child: impl IntoElement + 'static) -> impl IntoElement {
    EffectTransition::new(FAST)
        .ease(ease_out_cubic)
        .fade(0.0, 1.0)
        .slide_y(px(6.0), px(0.0))
        .apply(div().relative().child(child), key)
}

/// Like [`enter_up`], but the wrapper fills its parent so full-size route views animate
/// inside flex containers without collapsing.
pub fn enter_page(
    key: impl Into<ElementId>,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    EffectTransition::new(FAST)
        .ease(ease_out_cubic)
        .fade(0.0, 1.0)
        .slide_y(px(6.0), px(0.0))
        .apply(div().relative().size_full().child(child), key)
}

/// Fades a block in and slides it from the right whenever `key` changes.
pub fn enter_right(
    key: impl Into<ElementId>,
    child: impl IntoElement + 'static,
) -> impl IntoElement {
    EffectTransition::new(FAST)
        .ease(ease_out_cubic)
        .fade(0.0, 1.0)
        .slide_x(px(12.0), px(0.0))
        .apply(div().relative().child(child), key)
}
