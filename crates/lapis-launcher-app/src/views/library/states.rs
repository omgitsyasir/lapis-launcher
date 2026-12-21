//! Empty, no-match, and engine-error states for the Library view, built on gpui-kit `Empty`.

use gpui::{Context, Div, ParentElement, Styled, div, px};
use gpui_kit::component::{
    Icon, IconName, Sizable, Size,
    button::{Button, ButtonVariants},
    empty::{
        Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant,
        EmptyTitle,
    },
    theme::Theme,
};

use super::LibraryView;
use crate::widgets::LapisIcon;

pub fn render_error_state(message: String, theme: &Theme, cx: &mut Context<LibraryView>) -> Div {
    div().w_full().py(px(40.0)).child(
        Empty::new()
            .border_color(theme.colors.danger.opacity(0.35))
            .child(
                EmptyHeader::new()
                    .media(
                        EmptyMedia::new()
                            .with_variant(EmptyMediaVariant::Icon)
                            .child(
                                Icon::new(IconName::TriangleAlert)
                                    .with_size(px(18.0))
                                    .text_color(theme.colors.danger),
                            ),
                    )
                    .title(EmptyTitle::new().child("Could not load library"))
                    .description(EmptyDescription::new().child(message)),
            )
            .child(
                EmptyContent::new().child(
                    Button::new("lib-retry")
                        .outline()
                        .with_size(Size::Small)
                        .icon(IconName::RefreshCw)
                        .label("Retry")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.update(cx, |s, cx| s.refresh_all(cx));
                        })),
                ),
            ),
    )
}

pub fn render_empty_library(theme: &Theme, cx: &mut Context<LibraryView>) -> Div {
    div().w_full().py(px(40.0)).child(
        Empty::new().child(
            EmptyHeader::new()
                .media(
                    EmptyMedia::new()
                        .with_variant(EmptyMediaVariant::Icon)
                        .child(
                            Icon::new(LapisIcon::Cartridge)
                                .with_size(px(18.0))
                                .text_color(theme.colors.primary),
                        ),
                )
                .title(EmptyTitle::new().child("Your library is empty"))
                .description(EmptyDescription::new().child(
                    "Add a game from your disk or discover titles to start syncing saves and tracking playtime.",
                )),
        )
        .child(
            EmptyContent::new().child(
                Button::new("lib-empty-add-game")
                    .primary()
                    .with_size(Size::Small)
                    .icon(IconName::Plus)
                    .label("Add game")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.request_add_game(cx);
                    })),
            ),
        ),
    )
}

pub fn render_no_matches(theme: &Theme, cx: &mut Context<LibraryView>) -> Div {
    div().w_full().py(px(40.0)).child(
        Empty::new()
            .child(
                EmptyHeader::new()
                    .media(
                        EmptyMedia::new()
                            .with_variant(EmptyMediaVariant::Icon)
                            .child(
                                Icon::new(IconName::Search)
                                    .with_size(px(18.0))
                                    .text_color(theme.colors.muted_foreground),
                            ),
                    )
                    .title(EmptyTitle::new().child("No matching games"))
                    .description(
                        EmptyDescription::new()
                            .child("Try adjusting your filter chip or search query."),
                    ),
            )
            .child(
                EmptyContent::new().child(
                    Button::new("lib-clear-filters")
                        .outline()
                        .with_size(Size::Small)
                        .icon(IconName::Close)
                        .label("Clear filters")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.clear_filters(window, cx);
                        })),
                ),
            ),
    )
}
