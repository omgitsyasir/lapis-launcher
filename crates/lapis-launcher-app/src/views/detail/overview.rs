//! Overview tab: 2-column layout with About, Screenshots, Recent Activity, and At-a-Glance tiles.

use chrono::Utc;
use gpui::{
    Context, Hsla, InteractiveElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage,
    div, img, prelude::FluentBuilder, px,
};
use gpui_kit::component::{ActiveTheme, Icon, Sizable, button::Button, progress::Progress};
use lapis_domain::GameEntity;

use crate::views::detail::{GameDetailView, detail_card, lucide_icon};
use crate::widgets::{LapisIcon, format_bytes, format_relative};

pub fn render_overview(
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
    let (success, warning) = (theme.colors.success, theme.colors.warning);
    let scale = view.state.read(cx).ui_scale;
    let game_accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);

    let about = view
        .details
        .as_ref()
        .and_then(|d| d.about.clone().or_else(|| d.short_description.clone()))
        .or_else(|| {
            game.metadata
                .description
                .clone()
                .or_else(|| game.metadata.short_description.clone())
        })
        .unwrap_or_else(|| {
            "No store description cached yet. Refresh metadata to fetch details.".to_string()
        });

    let shots: Vec<String> = view
        .details
        .as_ref()
        .map(|d| {
            d.screenshots
                .iter()
                .take(4)
                .map(|s| s.thumb.clone())
                .collect()
        })
        .unwrap_or_default();

    let (unlocked, total_ach) = view
        .details
        .as_ref()
        .map(|d| {
            (
                d.achievements.iter().filter(|a| a.unlocked).count(),
                d.achievements.len(),
            )
        })
        .unwrap_or((0, 0));
    let ach_pct = if total_ach > 0 {
        (unlocked as f32 / total_ach as f32) * 100.0
    } else {
        0.0
    };

    let now = Utc::now();
    let developers = join_or_dash(if !game.metadata.developers.is_empty() {
        &game.metadata.developers
    } else {
        view.details
            .as_ref()
            .map(|d| d.developers.as_slice())
            .unwrap_or(&[])
    });
    let publishers = join_or_dash(if !game.metadata.publishers.is_empty() {
        &game.metadata.publishers
    } else {
        view.details
            .as_ref()
            .map(|d| d.publishers.as_slice())
            .unwrap_or(&[])
    });
    let genres = join_or_dash(if !game.metadata.genres.is_empty() {
        &game.metadata.genres
    } else {
        view.details
            .as_ref()
            .map(|d| d.genres.as_slice())
            .unwrap_or(&[])
    });
    let release_date = view
        .details
        .as_ref()
        .and_then(|d| d.release_date.clone())
        .or_else(|| {
            game.metadata
                .released_on
                .map(|d| d.format("%Y-%m-%d").to_string())
        })
        .unwrap_or_else(|| "—".to_string());

    let store_url = game.metadata.store_url.clone();
    let website_url = game.metadata.website.clone();
    let drm_text = join_or_dash(&game.metadata.protection.drm);
    let ac_text = join_or_dash(&game.metadata.protection.anti_cheat);
    let emu_bound = view
        .emulator_status
        .as_ref()
        .and_then(|e| e.binding.as_ref())
        .map(|b| b.extension_id.clone());

    let left_col = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(16.0))
        .child(
            detail_card(card_bg, border)
                .child(div().text_base().text_color(fg).child("About"))
                .child(div().text_sm().text_color(muted).child(about)),
        )
        .when(!shots.is_empty(), |col| {
            col.child(
                detail_card(card_bg, border)
                    .child(div().text_base().text_color(fg).child("Screenshots"))
                    .child(div().flex().flex_row().flex_wrap().gap(px(10.0)).children(
                        shots.into_iter().enumerate().map(|(i, raw)| {
                            let cached = view.image_cache.get(raw.as_str());
                            div()
                                .id(("ov-shot", i))
                                .w(px(180.0))
                                .h(px(104.0))
                                .rounded(px(8.0))
                                .overflow_hidden()
                                .border_1()
                                .border_color(border)
                                .bg(theme.colors.background)
                                .flex()
                                .items_center()
                                .justify_center()
                                .map(|tile| match cached {
                                    Some(crate::image_cache::CachedImage::Ready(r)) => tile.child(
                                        img(r.clone()).size_full().object_fit(ObjectFit::Cover),
                                    ),
                                    _ => tile.child(
                                        lucide_icon("icons/image.svg", 20.0).text_color(muted),
                                    ),
                                })
                        }),
                    )),
            )
        })
        .child(
            detail_card(card_bg, border)
                .child(div().text_base().text_color(fg).child("Recent Activity"))
                .map(|c| {
                    if view.save_history.is_empty() {
                        c.child(
                            div()
                                .text_sm()
                                .text_color(muted)
                                .child("No save snapshots recorded yet for this title."),
                        )
                    } else {
                        c.children(view.save_history.iter().take(4).map(|entry| {
                            let title = entry
                                .label
                                .clone()
                                .or_else(|| entry.reason.clone())
                                .unwrap_or_else(|| "Save snapshot".to_string());
                            let meta = format!(
                                "{} · {}",
                                format_relative(entry.saved_at, now),
                                entry
                                    .size_bytes
                                    .map(format_bytes)
                                    .unwrap_or_else(|| "—".to_string())
                            );
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .py(px(6.0))
                                .border_b_1()
                                .border_color(border.opacity(0.6))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            Icon::new(LapisIcon::MemoryCard)
                                                .with_size(px(14.0 * scale))
                                                .text_color(game_accent),
                                        )
                                        .child(div().text_sm().text_color(fg).child(title)),
                                )
                                .child(div().text_xs().text_color(muted).child(meta))
                        }))
                    }
                }),
        );

    let right_col = div()
        .flex()
        .flex_col()
        .w(px(290.0 * scale))
        .flex_shrink_0()
        .gap(px(16.0 * scale))
        .child(
            detail_card(card_bg, border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_base().text_color(fg).child("Achievements"))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    Icon::new(LapisIcon::Trophy)
                                        .with_size(px(14.0 * scale))
                                        .text_color(game_accent),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!("{unlocked}/{total_ach}")),
                                ),
                        ),
                )
                .child(
                    Progress::new("overview-ach-progress")
                        .value(ach_pct)
                        .color(game_accent),
                ),
        )
        .child(
            detail_card(card_bg, border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Icon::new(LapisIcon::CloudSave)
                                .with_size(px(15.0 * scale))
                                .text_color(success),
                        )
                        .child(div().text_base().text_color(fg).child("Cloud Saves")),
                )
                .child(div().text_sm().text_color(muted).child(format!(
                    "{} snapshot(s) · {} cross-device node(s)",
                    view.save_history.len(),
                    view.save_nodes.len()
                ))),
        )
        .child(
            detail_card(card_bg, border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Icon::new(LapisIcon::EmulatorShield)
                                .with_size(px(15.0 * scale))
                                .text_color(if emu_bound.is_some() {
                                    game_accent
                                } else {
                                    warning
                                }),
                        )
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
                                .child("Compatibility & Shield"),
                        ),
                )
                .child(fact_row("DRM", drm_text, fg, muted))
                .child(fact_row("Anti-Cheat", ac_text, fg, muted))
                .child(fact_row(
                    "Emulator",
                    emu_bound.unwrap_or_else(|| "Not bound".to_string()),
                    fg,
                    muted,
                )),
        )
        .child(
            detail_card(card_bg, border)
                .child(div().text_base().text_color(fg).child("Details"))
                .child(fact_row("Developer", developers, fg, muted))
                .child(fact_row("Publisher", publishers, fg, muted))
                .child(fact_row("Release", release_date, fg, muted))
                .child(fact_row("Genres", genres, fg, muted))
                .when_some(
                    game.probe.as_ref().and_then(|p| p.engine.clone()),
                    |c, eng| c.child(fact_row("Engine", eng, fg, muted)),
                )
                .when_some(
                    game.probe.as_ref().and_then(|p| p.architecture.clone()),
                    |c, arch| c.child(fact_row("Architecture", arch, fg, muted)),
                )
                .when_some(
                    game.probe.as_ref().and_then(|p| p.build_id.clone()),
                    |c, b| c.child(fact_row("Build ID", b, fg, muted)),
                )
                .when_some(
                    game.probe
                        .as_ref()
                        .and_then(|p| p.variant.as_ref())
                        .filter(|v| v.kind != "unknown")
                        .map(|v| v.kind.clone()),
                    |c, kind| c.child(fact_row("Variant", kind, fg, muted)),
                )
                .when(store_url.is_some() || website_url.is_some(), |c| {
                    c.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .pt(px(6.0))
                            .when_some(store_url, |row, url| {
                                row.child(
                                    Button::new("ov-store-link")
                                        .outline()
                                        .small()
                                        .icon(
                                            lucide_icon("icons/external-link.svg", 12.0)
                                                .text_color(fg),
                                        )
                                        .label("Store Page")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_external_url(url.clone(), cx)
                                        })),
                                )
                            })
                            .when_some(website_url, |row, url| {
                                row.child(
                                    Button::new("ov-web-link")
                                        .outline()
                                        .small()
                                        .icon(
                                            lucide_icon("icons/external-link.svg", 12.0)
                                                .text_color(fg),
                                        )
                                        .label("Website")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_external_url(url.clone(), cx)
                                        })),
                                )
                            }),
                    )
                }),
        );

    div()
        .flex()
        .flex_row()
        .items_start()
        .gap(px(20.0))
        .w_full()
        .child(left_col)
        .child(right_col)
}

fn fact_row(label: &'static str, value: String, fg: Hsla, muted: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(div().text_xs().text_color(muted).child(label))
        .child(div().text_xs().text_color(fg).truncate().child(value))
}

fn join_or_dash(items: &[String]) -> String {
    if items.is_empty() {
        "—".to_string()
    } else {
        items.join(", ")
    }
}
