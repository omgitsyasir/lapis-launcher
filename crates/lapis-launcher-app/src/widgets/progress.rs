//! Progress bar wrapper adding a subtle shimmer sweep while data is actively transferring.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, ElementId, Hsla, IntoElement, ParentElement, Styled, div,
    ease_in_out, px, relative,
};
use gpui_kit::component::{Sizable, Size, progress::Progress, theme::Theme};

/// Renders a linear progress bar; when `animating` is true and Reduce Motion is off, adds a
/// moving shimmer band over the track.
pub fn progress_with_shimmer(
    id: ElementId,
    value: f32,
    animating: bool,
    color: Option<Hsla>,
    theme: &Theme,
) -> AnyElement {
    let mut progress = Progress::new(id.clone())
        .value(value)
        .with_size(Size::Small);
    if let Some(c) = color {
        progress = progress.color(c);
    }
    let show_shimmer = animating && !crate::anim::reduce_motion_enabled();
    let mut root = div().relative().w_full().child(progress);
    if show_shimmer {
        let shimmer_key = ElementId::NamedChild(std::sync::Arc::new(id), "shimmer".into());
        let band = div()
            .absolute()
            .top(px(0.0))
            .left(relative(0.0))
            .h(px(6.0))
            .w(relative(0.32))
            .rounded_full()
            .bg(theme.colors.foreground.opacity(0.20))
            .with_animation(
                shimmer_key,
                Animation::new(Duration::from_millis(1200))
                    .repeat()
                    .with_easing(ease_in_out),
                |el, delta| el.left(relative((delta * 1.35 - 0.32).max(0.0))),
            );
        root = root.child(band.into_any_element());
    }
    root.into_any_element()
}
