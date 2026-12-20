//! Empty, no-match, and engine-error states for the Library view.

use gpui::{Context, Div, ParentElement, Styled, div, px};
use gpui_kit::component::{
    Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};

use super::LibraryView;
use crate::widgets::LapisIcon;

pub fn render_error_state(
    message: String,
    theme: &Theme,
    cx: &mut Context<LibraryView>,
) -> Div {
    div()
        .w_full()
        .py(px(64.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.danger.opacity(0.35))
        .bg(theme.colors.danger.opacity(0.08))
        .child(
            Icon::new(IconName::TriangleAlert)
                .with_size(px(28.0))
                .text_color(theme.colors.danger),
        )
        .child(
            div()
                .text_base()
                .font_semibold()
                .text_color(theme.colors.foreground)
                .child("Could not load library"),
        )
        .child(
            div()
                .max_w(px(460.0))
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child(message),
        )
        .child(
            Button::new("lib-retry")
                .outline()
                .with_size(Size::Small)
                .icon(IconName::RefreshCw)
                .label("Retry")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.update(cx, |s, cx| s.refresh_all(cx));
                })),
        )
}

pub fn render_empty_library(theme: &Theme, cx: &mut Context<LibraryView>) -> Div {
    div()
        .w_full()
        .py(px(72.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.secondary.opacity(0.55))
        .child(
            Icon::new(LapisIcon::Cartridge)
                .with_size(px(36.0))
                .text_color(theme.colors.primary),
        )
        .child(
            div()
                .text_lg()
                .font_semibold()
                .text_color(theme.colors.foreground)
                .child("Your library is empty"),
        )
        .child(
            div()
                .max_w(px(400.0))
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child("Add a game from your disk or discover titles to start syncing saves and tracking playtime."),
        )
        .child(
            Button::new("lib-empty-add-game")
                .primary()
                .with_size(Size::Medium)
                .icon(IconName::Plus)
                .label("Add game")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.request_add_game(cx);
                })),
        )
}

pub fn render_no_matches(theme: &Theme, cx: &mut Context<LibraryView>) -> Div {
    div()
        .w_full()
        .py(px(64.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.secondary.opacity(0.45))
        .child(
            Icon::new(IconName::Search)
                .with_size(px(28.0))
                .text_color(theme.colors.muted_foreground),
        )
        .child(
            div()
                .text_base()
                .font_semibold()
                .text_color(theme.colors.foreground)
                .child("No matching games"),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child("Try adjusting your filter chip or search query."),
        )
        .child(
            Button::new("lib-clear-filters")
                .outline()
                .with_size(Size::Small)
                .icon(IconName::Close)
                .label("Clear filters")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.clear_filters(window, cx);
                })),
        )
}
