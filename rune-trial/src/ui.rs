//! Small shared pieces.

use rune::{Color, El, el, row, text};

use crate::theme::*;

pub fn button(key: &'static str, label: &'static str, fill: Color) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(36.0)
        .px(16.0)
        .radius(10.0)
        .center()
        .fill(fill)
        .hover(Color::WHITE.alpha(0.1))
        .press_scale(0.96)
        .child(text(label).font(BODY).color(TEXT))
}

/// A vertical fade over the parent, to keep text readable on art.
pub fn shade(top: Color, bottom: Color) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .gradient(top, bottom)
}
