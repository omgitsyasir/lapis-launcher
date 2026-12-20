//! Media & DLC tab: trailers (external playback), screenshots grid, DLC toggles, and installed version.

use gpui::{
    Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div,
    img, prelude::FluentBuilder, px,
};
use gpui_kit::component::{ActiveTheme, Icon, Sizable, button::Button};
use lapis_domain::GameEntity;

use crate::views::detail::{GameDetailView, local_path_if_exists, lucide_icon};
use crate::widgets::{LapisIcon, format_bytes, status_pill};

pub fn render_media_dlc(
    view: &GameDetailView,
    game: &GameEntity,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let card_bg = theme.colors.secondary;
    let border = theme.colors.border;
    let fg = theme.colors.foreground;
    let muted = theme.colors.muted_foreground;
    let primary = theme.colors.primary;
    let success = theme.colors.success;

    let version_text = game
        .version
        .as_ref()
        .and_then(|v| v.label.clone().or_else(|| v.build_id.clone()))
        .or_else(|| view.details.as_ref().and_then(|d| d.build_id.clone()))
        .unwrap_or_else(|| "Unknown".to_string());
    let branch_text = game
        .version
        .as_ref()
        .and_then(|v| v.branch.clone())
        .unwrap_or_else(|| "default".to_string());

    let version_card = panel(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(lucide_icon("icons/hard-drive.svg", 15.0).text_color(primary))
                        .child(div().text_base().text_color(fg).child("Installed Version")),
                )
                .child(status_pill(format!("Branch: {branch_text}"), primary)),
        )
        .child(
            div()
                .text_sm()
                .text_color(muted)
                .child(format!("Build / Version: {version_text}")),
        );

    let trailers = view
        .details
        .as_ref()
        .map(|d| d.trailers.as_slice())
        .unwrap_or(&[]);
    let trailers_card = panel(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(lucide_icon("icons/video.svg", 15.0).text_color(primary))
                .child(div().text_base().text_color(fg).child("Trailers")),
        )
        .map(|p| {
            if trailers.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No trailers available."),
                )
            } else {
                p.child(div().flex().flex_wrap().gap(px(14.0)).children(
                    trailers.iter().enumerate().map(|(i, tr)| {
                        let url = tr
                            .mp4
                            .clone()
                            .or_else(|| tr.webm.clone())
                            .or_else(|| tr.hls.clone());
                        let poster = local_path_if_exists(tr.poster.as_deref());
                        div()
                            .w(px(260.0))
                            .rounded(px(8.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(border)
                            .bg(theme.colors.background)
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .w_full()
                                    .h(px(142.0))
                                    .bg(card_bg)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .map(|box_el| match poster {
                                        Some(path) => box_el.child(
                                            img(path).size_full().object_fit(ObjectFit::Cover),
                                        ),
                                        None => box_el.child(
                                            lucide_icon("icons/video.svg", 24.0).text_color(muted),
                                        ),
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .p(px(12.0))
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(fg)
                                            .truncate()
                                            .child(tr.name.clone()),
                                    )
                                    .when_some(url, |c, external_url| {
                                        c.child(
                                            Button::new(("media-trailer-btn", i))
                                                .outline()
                                                .small()
                                                .icon(
                                                    lucide_icon("icons/external-link.svg", 12.0)
                                                        .text_color(fg),
                                                )
                                                .label("Watch externally")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.open_external_url(
                                                        external_url.clone(),
                                                        cx,
                                                    );
                                                })),
                                        )
                                    }),
                            )
                    }),
                ))
            }
        });

    let screenshots = view
        .details
        .as_ref()
        .map(|d| d.screenshots.as_slice())
        .unwrap_or(&[]);
    let shots_card = panel(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(lucide_icon("icons/image.svg", 15.0).text_color(primary))
                .child(div().text_base().text_color(fg).child("Screenshots")),
        )
        .map(|p| {
            if screenshots.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No screenshots cached."),
                )
            } else {
                p.child(div().flex().flex_wrap().gap(px(12.0)).children(
                    screenshots.iter().enumerate().map(|(i, shot)| {
                        let cached = view.image_cache.get(shot.thumb.as_str());
                        div()
                            .id(("media-shot", i))
                            .w(px(220.0))
                            .h(px(126.0))
                            .rounded(px(8.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(border)
                            .bg(theme.colors.background)
                            .flex()
                            .items_center()
                            .justify_center()
                            .map(|tile| match cached {
                                Some(crate::image_cache::CachedImage::Ready(r)) => tile
                                    .child(img(r.clone()).size_full().object_fit(ObjectFit::Cover)),
                                _ => tile
                                    .child(lucide_icon("icons/image.svg", 22.0).text_color(muted)),
                            })
                    }),
                ))
            }
        });

    let dlc_card = panel(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    Icon::new(LapisIcon::ModChip)
                        .with_size(px(15.0))
                        .text_color(primary),
                )
                .child(
                    div()
                        .text_base()
                        .text_color(fg)
                        .child(format!("DLC ({})", game.dlc.len())),
                ),
        )
        .map(|p| {
            if game.dlc.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No DLC entries for this title."),
                )
            } else {
                p.children(game.dlc.iter().enumerate().map(|(i, dlc)| {
                    let active = dlc.effective_active();
                    let dlc_id = dlc
                        .canonical_id
                        .as_ref()
                        .map(|c| c.to_string())
                        .unwrap_or_else(|| dlc.name.clone());
                    let meta = format!(
                        "{} · {}",
                        if dlc.installed {
                            "Installed"
                        } else {
                            "Not installed"
                        },
                        dlc.size_bytes
                            .map(format_bytes)
                            .unwrap_or_else(|| "—".to_string())
                    );
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .py(px(8.0))
                        .border_b_1()
                        .border_color(border.opacity(0.6))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(fg)
                                        .truncate()
                                        .child(dlc.name.clone()),
                                )
                                .child(div().text_xs().text_color(muted).child(meta)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(status_pill(
                                    if active { "Active" } else { "Disabled" },
                                    if active { success } else { muted },
                                ))
                                .child(
                                    Button::new(("dlc-toggle", i))
                                        .outline()
                                        .small()
                                        .label(if active { "Disable" } else { "Enable" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_dlc_active(dlc_id.clone(), !active, cx);
                                        })),
                                ),
                        )
                }))
            }
        });

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w_full()
        .child(version_card)
        .child(trailers_card)
        .child(shots_card)
        .child(dlc_card)
}

fn panel(bg: gpui::Hsla, border: gpui::Hsla) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .p(px(18.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border)
        .bg(bg)
}
