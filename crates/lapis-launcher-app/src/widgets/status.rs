//! Crisp gaming status pills, sync indicators, and sidebar count badges.

use gpui::{Div, Hsla, IntoElement, ParentElement, SharedString, Styled, div, px};
use gpui_kit::component::{Icon, Sizable, theme::Theme};

use crate::widgets::icons::LapisIcon;

/// Semantic tone for sync & status pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncBadgeTone {
    Ok,
    Syncing,
    Warning,
    Danger,
    Offline,
}

impl SyncBadgeTone {
    /// Resolves the accent color from the active theme.
    pub fn color(self, theme: &Theme) -> Hsla {
        match self {
            Self::Ok => theme.colors.success,
            Self::Syncing => theme.colors.primary,
            Self::Warning => theme.colors.warning,
            Self::Danger => theme.colors.danger,
            Self::Offline => theme.colors.muted_foreground,
        }
    }
}

/// Small solid status dot.
pub fn status_dot(color: Hsla, size: f32) -> Div {
    div()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .bg(color)
        .flex_shrink_0()
}

/// Subtle tinted pill with optional dot and crisp label.
pub fn status_pill(label: impl Into<SharedString>, color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(8.0))
        .py(px(3.0))
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.32))
        .bg(color.opacity(0.12))
        .text_xs()
        .text_color(color)
        .flex_shrink_0()
        .child(status_dot(color, 6.0))
        .child(label.into())
}

/// Compact numeric counter pill used in sidebar navigation items.
pub fn count_pill(count: usize, color: Hsla, active: bool) -> impl IntoElement {
    let fg = if active { color } else { color.opacity(0.95) };
    div()
        .px(px(6.0))
        .py(px(1.0))
        .rounded_full()
        .bg(color.opacity(if active { 0.20 } else { 0.14 }))
        .text_xs()
        .text_color(fg)
        .flex_shrink_0()
        .child(count.to_string())
}

/// Gaming cloud-sync indicator chip with custom Lapis icon.
pub fn sync_indicator(
    tone: SyncBadgeTone,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> impl IntoElement {
    let color = tone.color(theme);
    let icon = match tone {
        SyncBadgeTone::Ok => LapisIcon::CloudSave,
        SyncBadgeTone::Syncing => LapisIcon::CloudSync,
        SyncBadgeTone::Warning | SyncBadgeTone::Danger => LapisIcon::CloudAlert,
        SyncBadgeTone::Offline => LapisIcon::ServerNode,
    };
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(color.opacity(0.28))
        .bg(color.opacity(0.10))
        .text_xs()
        .text_color(color)
        .flex_shrink_0()
        .child(Icon::new(icon).with_size(px(13.0)).text_color(color))
        .child(label.into())
}
