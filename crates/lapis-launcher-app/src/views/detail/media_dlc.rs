//! Media & DLC tab: version & update panel, media gallery, and DLC controls.

use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{ActiveTheme, Sizable, button::Button};
use lapis_domain::GameEntity;

use crate::views::detail::dlc_panel::render_dlc_panel;
use crate::views::detail::media_carousel::{build_media_items, render_media_tile};
use crate::views::detail::version_panel::render_version_panel;
use crate::views::detail::{GameDetailView, detail_card, lucide_icon};

pub fn render_media_dlc(
    view: &GameDetailView,
    game: &GameEntity,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let (card_bg, border, fg, muted) = (
        theme.colors.secondary,
        theme.colors.border,
        theme.colors.foreground,
        theme.colors.muted_foreground,
    );
    let accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);

    let version_card = render_version_panel(view, game, accent, cx);

    let media_items = view
        .details
        .as_ref()
        .map(build_media_items)
        .unwrap_or_default();
    let custom_media = game.user.screenshots.is_some() || game.user.trailers.is_some();
    let mut media_card = detail_card(card_bg, border).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/monitor.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(fg)
                            .child(format!("Trailers & Screenshots ({})", media_items.len())),
                    )
                    .when(custom_media, |r| {
                        r.child(super::status_badge("Custom media", accent, border))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("Videos first · lazy cached · click to zoom"),
                    )
                    .child(
                        Button::new("media-tab-manage")
                            .outline()
                            .small()
                            .icon(lucide_icon("icons/settings.svg", 12.0).text_color(fg))
                            .label("Manage media")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_media_manager_dialog(window, cx)
                            })),
                    )
                    .child(
                        Button::new("media-tab-artwork")
                            .outline()
                            .small()
                            .icon(lucide_icon("icons/image.svg", 12.0).text_color(fg))
                            .label("Artwork…")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_artwork_dialog(window, cx)
                            })),
                    ),
            ),
    );
    media_card = if media_items.is_empty() {
        media_card.child(
            div()
                .text_sm()
                .text_color(muted)
                .child("No trailers or screenshots yet. Use Manage media to add custom screenshots or trailers."),
        )
    } else {
        media_card.child(div().flex().flex_row().flex_wrap().gap(px(12.0)).children(
            media_items.iter().enumerate().map(|(i, item)| {
                render_media_tile(
                    item,
                    i,
                    280.0,
                    158.0,
                    view,
                    border,
                    theme.colors.background,
                    muted,
                    accent,
                    "media-grid-item",
                    cx,
                )
            }),
        ))
    };

    let dlc_card = render_dlc_panel(view, game, accent, cx);

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w_full()
        .child(version_card)
        .child(media_card)
        .child(dlc_card)
}
