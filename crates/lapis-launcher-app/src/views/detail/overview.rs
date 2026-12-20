//! Overview tab: 2-column layout with About, Screenshots, Recent Activity, and At-a-Glance tiles.

use chrono::Utc;
use gpui::{Context, Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
    progress::Progress,
};
use lapis_domain::{EffectiveDetails, GameEntity};

use crate::views::detail::inline_edit::render_inline_edit;
use crate::views::detail::media_carousel::{build_media_items, render_media_tile, render_path_bar};
use crate::views::detail::overview_extra::{
    render_compatibility_card, render_news_card, render_pc_requirements_card, render_ufs_saves_card,
};
use crate::views::detail::processor_card::render_processor_card;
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

    let eff = EffectiveDetails::of(game);
    let short_about = if game.user.description.is_some() {
        eff.description.clone().unwrap_or_default()
    } else {
        view.details
            .as_ref()
            .and_then(|d| d.short_description.clone())
            .or_else(|| game.metadata.short_description.clone())
            .or_else(|| eff.description.clone().filter(|s| !s.trim().is_empty()))
            .unwrap_or_else(|| {
                "No store description cached yet. Refresh metadata to fetch details.".to_string()
            })
    };
    // A user-written description wins over the store's HTML about text.
    let full_about = if game.user.description.is_some() {
        None
    } else {
        view.snapshot
            .as_ref()
            .and_then(|s| s.about_html.clone())
            .or_else(|| view.details.as_ref().and_then(|d| d.about.clone()))
            .or_else(|| game.metadata.description.clone())
            .filter(|s| !s.trim().is_empty() && s.trim() != short_about.trim())
    };
    let about_genres: Vec<String> = if !eff.genres.is_empty() {
        eff.genres.clone()
    } else {
        game.metadata.genres.clone()
    };

    let media_items = view
        .details
        .as_ref()
        .map(build_media_items)
        .unwrap_or_default();
    let install_path = game.install_dir.clone();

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
    let developers = join_or_dash(&eff.developers);
    let publishers = join_or_dash(&eff.publishers);
    let genres = join_or_dash(&eff.genres);
    let release_date = eff
        .released_on
        .map(|d| d.format("%Y-%m-%d").to_string())
        .or_else(|| view.details.as_ref().and_then(|d| d.release_date.clone()))
        .unwrap_or_else(|| "—".to_string());
    let tags_text = eff.tags.join(", ");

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
        .when(view.inline_edit.is_some(), |col| {
            col.child(render_inline_edit(view, cx))
        })
        .when(view.inline_edit.is_none(), |col| {
            col.child(
                detail_card(card_bg, border)
                    .child(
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
                                    .child(
                                        lucide_icon("icons/brand-steam.svg", 15.0)
                                            .text_color(game_accent),
                                    )
                                    .child(div().text_base().text_color(fg).child("About")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        Button::new("ov-artwork-btn")
                                            .ghost()
                                            .xsmall()
                                            .icon(
                                                lucide_icon("icons/image.svg", 12.0)
                                                    .text_color(muted),
                                            )
                                            .label("Artwork")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.open_artwork_dialog(window, cx)
                                            })),
                                    )
                                    .child(
                                        Button::new("ov-edit-details-btn")
                                            .ghost()
                                            .xsmall()
                                            .icon(
                                                lucide_icon("icons/pencil.svg", 12.0)
                                                    .text_color(muted),
                                            )
                                            .label("Edit details")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.open_inline_edit(window, cx)
                                            })),
                                    ),
                            )
                            .when(!about_genres.is_empty(), |r| {
                                r.child(div().flex().flex_wrap().gap(px(6.0)).children(
                                    about_genres.into_iter().take(4).map(|g| {
                                        let icon_path = crate::assets::genre_icon_path(&g);
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(5.0))
                                            .px(px(9.0))
                                            .py(px(3.0))
                                            .rounded_full()
                                            .border_1()
                                            .border_color(border)
                                            .bg(theme.colors.background)
                                            .text_xs()
                                            .text_color(muted)
                                            .child(
                                                lucide_icon(icon_path, 12.0)
                                                    .text_color(game_accent),
                                            )
                                            .child(g)
                                    }),
                                ))
                            }),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(fg.opacity(0.9))
                            .child(short_about),
                    )
                    .when_some(full_about, |card, full| {
                        let expanded = view.about_expanded;
                        card.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(
                                    Button::new("ov-about-toggle")
                                        .ghost()
                                        .xsmall()
                                        .label(if expanded {
                                            "▾ Hide full description"
                                        } else {
                                            "▸ Show full description"
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.about_expanded = !this.about_expanded;
                                            cx.notify();
                                        })),
                                )
                                .when(expanded, |c| {
                                    c.child(
                                        div().w_full().flex().justify_center().pt(px(4.0)).child(
                                            div()
                                                .max_w(px(760.0))
                                                .text_sm()
                                                .text_color(muted)
                                                .child(gpui_kit::component::text::TextView::html(
                                                    "ov-about-html",
                                                    strip_html_imgs(&full),
                                                )),
                                        ),
                                    )
                                }),
                        )
                    }),
            )
        })
        .when(!media_items.is_empty(), |col| {
            col.child(
                detail_card(card_bg, border)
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
                                    .child(
                                        lucide_icon("icons/monitor.svg", 15.0)
                                            .text_color(game_accent),
                                    )
                                    .child(
                                        div()
                                            .text_base()
                                            .text_color(fg)
                                            .child("Trailers & Screenshots"),
                                    ),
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
                                            .child("Videos first · click to expand"),
                                    )
                                    .child(
                                        Button::new("ov-manage-media-btn")
                                            .ghost()
                                            .xsmall()
                                            .icon(
                                                lucide_icon("icons/settings.svg", 12.0)
                                                    .text_color(muted),
                                            )
                                            .label("Manage media")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.open_media_manager_dialog(window, cx)
                                            })),
                                    ),
                            ),
                    )
                    .child(div().flex().flex_row().flex_wrap().gap(px(10.0)).children(
                        media_items.iter().take(6).enumerate().map(|(i, item)| {
                            render_media_tile(
                                item,
                                i,
                                268.0,
                                151.0,
                                view,
                                border,
                                theme.colors.background,
                                muted,
                                game_accent,
                                "ov-media",
                                cx,
                            )
                        }),
                    )),
            )
        })
        .when_some(
            view.snapshot
                .as_ref()
                .and_then(|s| render_news_card(view, s, &theme, game_accent, cx)),
            |col, card| col.child(card),
        )
        .when_some(
            view.snapshot
                .as_ref()
                .and_then(|s| render_pc_requirements_card(s, &theme, game_accent)),
            |col, card| col.child(card),
        )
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
                    "{} snapshot(s) saved locally",
                    view.save_history.len(),
                ))),
        )
        .when_some(view.snapshot.as_ref(), |col, snap| {
            col.child(render_compatibility_card(snap, &theme, fg, muted))
        })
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
                                .child("Protection & Emulator"),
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
                .when(!tags_text.is_empty(), |c| {
                    c.child(fact_row("Tags", tags_text.clone(), fg, muted))
                })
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
                .when_some(install_path.clone(), |c, dir| {
                    let sub = dir.to_string_lossy().to_string();
                    let open_dir = dir;
                    c.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .pt(px(4.0))
                            .child(div().text_xs().text_color(muted).child("Install Directory"))
                            .child(render_path_bar(
                                "ov-install-dir",
                                Some("GameInstall"),
                                &sub,
                                None,
                                game_accent,
                                theme.colors.background,
                                border,
                                fg,
                                muted,
                                move |this, cx| this.open_host_folder(open_dir.clone(), cx),
                                cx,
                            )),
                    )
                })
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
        )
        .child(render_processor_card(view, game, game_accent, cx))
        .when_some(
            view.snapshot
                .as_ref()
                .and_then(|s| render_ufs_saves_card(s, &theme, game_accent, install_path, cx)),
            |col, card| col.child(card),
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

/// Removes `<img ...>` tags (and Steam's `<span class="bb_img_ctn">...</span>` wrappers)
/// so `TextView::html` renders crisp headings, bold text, and bullets without broken image boxes.
fn strip_html_imgs(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(pos) = rest.find('<') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        let lower = after.get(..16).unwrap_or(after).to_ascii_lowercase();
        if lower.starts_with("<img")
            && let Some(end) = after.find('>')
        {
            rest = &after[end + 1..];
            continue;
        }
        if let Some(end) = after.find('>') {
            out.push_str(&after[..=end]);
            rest = &after[end + 1..];
        } else {
            out.push_str(after);
            rest = "";
        }
    }
    out.push_str(rest);
    out.replace("<p class=\"bb_paragraph\"></p>", "")
        .replace("<p></p>", "")
        .replace("<br><br><br>", "<br><br>")
}
