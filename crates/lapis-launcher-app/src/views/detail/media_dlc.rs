//! Media & DLC tab: unified videos-first media carousel grid, rich DLC cards, and version.

use gpui::{
    Context, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{ActiveTheme, Icon, Sizable, button::Button};
use lapis_domain::GameEntity;

use crate::image_cache::CachedImage;
use crate::views::detail::media_carousel::{build_media_items, render_media_tile};
use crate::views::detail::{GameDetailView, lucide_icon};
use crate::widgets::{LapisIcon, status_pill};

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
    let success = theme.colors.success;
    let accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);

    let version_text = game
        .version
        .as_ref()
        .and_then(|v| v.label.clone().or_else(|| v.build_id.clone()))
        .or_else(|| game.probe.as_ref().and_then(|p| p.build_id.clone()))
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
                        .child(lucide_icon("icons/hard-drive.svg", 15.0).text_color(accent))
                        .child(div().text_base().text_color(fg).child("Installed Version")),
                )
                .child(status_pill(format!("Branch: {branch_text}"), accent)),
        )
        .child(
            div()
                .text_sm()
                .text_color(muted)
                .child(format!("Build / Version: {version_text}")),
        );

    let media_items = view
        .details
        .as_ref()
        .map(build_media_items)
        .unwrap_or_default();
    let media_card = panel(card_bg, border)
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
                        .child(lucide_icon("icons/monitor.svg", 15.0).text_color(accent))
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
                                .child(format!("Trailers & Screenshots ({})", media_items.len())),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Videos first · CDN links only"),
                ),
        )
        .map(|p| {
            if media_items.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No trailers or screenshots cached."),
                )
            } else {
                p.child(div().flex().flex_wrap().gap(px(12.0)).children(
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
            }
        });

    let rich_dlc = view
        .snapshot
        .as_ref()
        .map(|s| s.dlc.as_slice())
        .unwrap_or(&[]);
    let installed_ids: Vec<String> = game
        .probe
        .as_ref()
        .map(|p| p.detected_dlc_ids.clone())
        .unwrap_or_default();

    let dlc_card = panel(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    Icon::new(LapisIcon::ModChip)
                        .with_size(px(15.0))
                        .text_color(accent),
                )
                .child(div().text_base().text_color(fg).child(format!(
                    "DLC & Add-ons ({})",
                    rich_dlc.len().max(game.dlc.len())
                ))),
        )
        .map(|p| {
            if !rich_dlc.is_empty() {
                p.children(rich_dlc.iter().enumerate().map(|(i, d)| {
                    let installed = installed_ids.iter().any(|id| id == &d.id);
                    let type_color = if d.kind == "Soundtrack" {
                        accent
                    } else {
                        success
                    };
                    let art = d
                        .header_image
                        .as_deref()
                        .and_then(|u| view.image_cache.get(u));
                    let store_url = format!("https://store.steampowered.com/app/{}/", d.id);
                    div()
                        .flex()
                        .flex_row()
                        .items_stretch()
                        .min_h(px(104.0))
                        .gap(px(14.0))
                        .rounded(px(10.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(border)
                        .bg(theme.colors.background)
                        .child(
                            div()
                                .relative()
                                .w(px(230.0))
                                .flex_shrink_0()
                                .overflow_hidden()
                                .bg(card_bg)
                                .flex()
                                .items_center()
                                .justify_center()
                                .map(|b| match art {
                                    Some(CachedImage::Ready(r)) => b.child(
                                        img(r.clone())
                                            .w_full()
                                            .h_full()
                                            .object_fit(ObjectFit::Cover),
                                    ),
                                    _ => b.child(
                                        lucide_icon("icons/package.svg", 22.0).text_color(muted),
                                    ),
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .py(px(10.0))
                                .pr(px(12.0))
                                .flex()
                                .flex_col()
                                .justify_between()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .text_sm()
                                                        .text_color(fg)
                                                        .truncate()
                                                        .child(d.name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(6.0))
                                                        .child(status_pill(
                                                            d.kind.clone(),
                                                            type_color,
                                                        ))
                                                        .child(status_pill(
                                                            if installed {
                                                                "Installed"
                                                            } else {
                                                                "Not installed"
                                                            },
                                                            if installed { success } else { muted },
                                                        )),
                                                ),
                                        )
                                        .when_some(d.release_date.clone(), |c, dt| {
                                            c.child(div().text_xs().text_color(muted).child(dt))
                                        })
                                        .when_some(d.short_description.clone(), |c, desc| {
                                            c.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .truncate()
                                                    .child(desc),
                                            )
                                        }),
                                )
                                .child(
                                    div().flex().justify_end().child(
                                        Button::new(("dlc-store", i))
                                            .outline()
                                            .xsmall()
                                            .icon(
                                                lucide_icon("icons/brand-steam.svg", 11.0)
                                                    .text_color(fg),
                                            )
                                            .label("Store page")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.open_external_url(store_url.clone(), cx)
                                            })),
                                    ),
                                ),
                        )
                }))
            } else if game.dlc.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No DLC entries for this title."),
                )
            } else {
                p.children(game.dlc.iter().map(|dlc| {
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(border)
                        .bg(theme.colors.background)
                        .child(div().text_sm().text_color(fg).child(dlc.name.clone()))
                        .child(status_pill(
                            if dlc.installed {
                                "Installed"
                            } else {
                                "Not installed"
                            },
                            if dlc.installed { success } else { muted },
                        ))
                }))
            }
        });

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w_full()
        .child(version_card)
        .child(media_card)
        .child(dlc_card)
}

fn panel(bg: gpui::Hsla, border: gpui::Hsla) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(18.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border)
        .bg(bg)
}
