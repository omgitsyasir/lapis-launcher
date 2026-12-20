//! Extra rich Overview cards driven by `SteamSnapshot`: Compatibility, Patch Notes,
//! System Requirements (PC), and recessed UFS Save Location path bars.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use gpui::{
    AnyElement, Context, Div, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    Sizable,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_launcher_core::SteamSnapshot;

use crate::views::detail::media_carousel::{os_icon_pill, render_path_bar};
use crate::views::detail::{GameDetailView, detail_card, lucide_icon};
use crate::widgets::status_pill;

fn fmt_unix(ts: Option<u64>) -> String {
    let Some(secs) = ts else {
        return "—".to_string();
    };
    DateTime::<Utc>::from_timestamp(secs as i64, 0)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "—".to_string())
}

/// Renders the Compatibility card with wrench header, Steam Deck / Controller badges,
/// platform icons only, Review Score, and Metacritic `M` badge.
pub fn render_compatibility_card(
    snap: &SteamSnapshot,
    theme: &Theme,
    fg: Hsla,
    muted: Hsla,
) -> Div {
    let card_bg = theme.colors.secondary;
    let border = theme.colors.border;
    let inset = theme.colors.background;

    let deck_badge: AnyElement = match snap.deck_category {
        Some(3) => badge_with_icon("icons/badge-verified.svg", "Verified", theme.colors.success)
            .into_any_element(),
        Some(2) => badge_with_icon("icons/badge-warning.svg", "Playable", theme.colors.warning)
            .into_any_element(),
        Some(1) => badge_with_icon("icons/badge-ban.svg", "Unsupported", theme.colors.danger)
            .into_any_element(),
        _ => status_pill("Unknown", muted).into_any_element(),
    };

    let ctrl_badge = match snap
        .controller_support
        .as_deref()
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("full") => badge_with_icon("icons/badge-verified.svg", "Full", theme.colors.success),
        Some("partial") => {
            badge_with_icon("icons/shield-alert.svg", "Partial", theme.colors.warning)
        }
        _ => badge_with_icon("icons/shield-alert.svg", "None", theme.colors.danger),
    };

    let mut plat_icons = div().flex().items_center().gap(px(4.0));
    if snap.windows {
        plat_icons = plat_icons.child(os_icon_pill("icons/os-windows.svg", border, inset, fg));
    }
    if snap.linux {
        plat_icons = plat_icons.child(os_icon_pill("icons/os-linux.svg", border, inset, fg));
    }
    if snap.mac {
        plat_icons = plat_icons.child(os_icon_pill("icons/os-apple.svg", border, inset, fg));
    }

    let reviews = match (&snap.review_score_desc, snap.total_reviews) {
        (Some(desc), Some(n)) if n > 0 => format!("{desc} ({n})"),
        _ => "—".to_string(),
    };

    detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(lucide_icon("icons/compat-wrench.svg", 15.0).text_color(fg))
                .child(div().text_base().text_color(fg).child("Compatibility")),
        )
        .child(kv_row(
            "icons/brand-steamdeck.svg",
            "Steam Deck",
            deck_badge.into_any_element(),
            muted,
        ))
        .child(kv_row(
            "icons/gamepad.svg",
            "Controller",
            ctrl_badge.into_any_element(),
            muted,
        ))
        .child(kv_row(
            "icons/emulator-shield.svg",
            "Platforms",
            plat_icons.into_any_element(),
            muted,
        ))
        .child(kv_row(
            "icons/trophy.svg",
            "Reviews",
            div()
                .text_xs()
                .text_color(fg)
                .child(reviews)
                .into_any_element(),
            muted,
        ))
        .when_some(snap.metacritic, |card, score| {
            let color = if score >= 75 {
                theme.colors.success
            } else if score >= 50 {
                theme.colors.warning
            } else {
                theme.colors.danger
            };
            card.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .w(px(17.0))
                                    .h(px(17.0))
                                    .rounded_full()
                                    .bg(theme.colors.warning)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_xs()
                                    .text_color(gpui::black())
                                    .child("M"),
                            )
                            .child(div().text_xs().text_color(muted).child("Metacritic")),
                    )
                    .child(status_pill(score.to_string(), color)),
            )
        })
}

/// Renders the Latest Patch Notes & News card: entries expand inline to the full clean
/// article text, with an explicit external-link button for the original post.
pub fn render_news_card(
    view: &GameDetailView,
    snap: &SteamSnapshot,
    theme: &Theme,
    accent: Hsla,
    cx: &mut Context<GameDetailView>,
) -> Option<Div> {
    if snap.news.is_empty() {
        return None;
    }
    let mut card = detail_card(theme.colors.secondary, theme.colors.border).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/file-text.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(theme.colors.foreground)
                            .child("Latest Patch Notes & News"),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Click an entry to read the full notes"),
            ),
    );

    for (i, item) in snap.news.iter().take(4).enumerate() {
        let url_btn = item.url.clone();
        let expanded = view.expanded_news.contains(&i);
        let meta = format!(
            "{} · {}",
            item.feed_label.as_deref().unwrap_or("News"),
            fmt_unix(item.date)
        );
        let body: AnyElement = if expanded {
            div()
                .max_h(px(320.0))
                .overflow_hidden()
                .child(gpui_kit::component::text::TextView::markdown(
                    ("ov-news-full", i),
                    item.summary.clone(),
                ))
                .into_any_element()
        } else {
            div()
                .text_xs()
                .text_color(theme.colors.foreground.opacity(0.85))
                .child(truncate_chars(&item.summary, 220))
                .into_any_element()
        };
        let toggle_text = if expanded {
            "Show less"
        } else {
            "Read full notes"
        };
        card = card.child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(theme.colors.background)
                .border_1()
                .border_color(if expanded {
                    accent.opacity(0.6)
                } else {
                    theme.colors.border
                })
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .id(("ov-news-title", i))
                        .cursor_pointer()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(div().text_sm().text_color(accent).child(item.title.clone()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(meta),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.expanded_news.remove(&i) {
                                this.expanded_news.insert(i);
                            }
                            cx.notify();
                        })),
                )
                .child(body)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            Button::new(("ov-news-toggle", i))
                                .ghost()
                                .xsmall()
                                .label(toggle_text)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if !this.expanded_news.remove(&i) {
                                        this.expanded_news.insert(i);
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new(("ov-news-open", i))
                                .ghost()
                                .xsmall()
                                .icon(
                                    lucide_icon("icons/external-link.svg", 11.0)
                                        .text_color(theme.colors.muted_foreground),
                                )
                                .label("Open article")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_external_url(url_btn.clone(), cx);
                                })),
                        ),
                ),
        );
    }
    Some(card)
}

/// Renders side-by-side Minimum / Recommended PC System Requirements.
pub fn render_pc_requirements_card(
    snap: &SteamSnapshot,
    theme: &Theme,
    accent: Hsla,
) -> Option<Div> {
    let min = snap.pc_min.as_ref()?;
    let rec = snap.pc_rec.as_deref().unwrap_or("—");
    Some(
        detail_card(theme.colors.secondary, theme.colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/cpu.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(theme.colors.foreground)
                            .child("System Requirements (PC)"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(req_box(min, theme))
                    .child(req_box(rec, theme)),
            ),
    )
}

/// Renders recessed UFS Save Location path bars with variable capsule pills.
pub fn render_ufs_saves_card(
    snap: &SteamSnapshot,
    theme: &Theme,
    accent: Hsla,
    install_dir: Option<PathBuf>,
    cx: &mut Context<GameDetailView>,
) -> Option<Div> {
    if snap.save_rules.is_empty() {
        return None;
    }
    let mut card = detail_card(theme.colors.secondary, theme.colors.border).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/cloud-save.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(theme.colors.foreground)
                            .child("Save Locations (UFS)"),
                    ),
            )
            .child(status_pill(
                format!("{} rule(s)", snap.save_rules.len()),
                accent,
            )),
    );
    for (i, rule) in snap.save_rules.iter().take(3).enumerate() {
        let open_dir = lapis_launcher_core::host_scan::resolve_ufs_path(
            &rule.root,
            &rule.path,
            install_dir.as_deref(),
        )
        .or_else(|| install_dir.clone());
        card = card.child(render_path_bar(
            ("ov-ufs-path", i),
            Some(&rule.root),
            &rule.path,
            Some(&rule.pattern),
            accent,
            theme.colors.background,
            theme.colors.border,
            theme.colors.foreground,
            theme.colors.muted_foreground,
            move |this, cx| {
                if let Some(p) = open_dir.clone() {
                    this.open_host_folder(p, cx);
                }
            },
            cx,
        ));
    }
    Some(card)
}

fn req_box(text: &str, theme: &Theme) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(theme.colors.background)
        .border_1()
        .border_color(theme.colors.border)
        .text_xs()
        .text_color(theme.colors.foreground.opacity(0.88))
        .child(text.to_string())
}

fn badge_with_icon(icon_path: &'static str, label: &'static str, color: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(5.0))
        .px(px(8.0))
        .py(px(3.0))
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.45))
        .bg(color.opacity(0.14))
        .text_xs()
        .text_color(color)
        .child(lucide_icon(icon_path, 13.0).text_color(color))
        .child(label)
}

fn kv_row(icon_path: &'static str, label: &'static str, value: AnyElement, muted: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(lucide_icon(icon_path, 16.0).text_color(muted))
                .child(div().text_xs().text_color(muted).child(label)),
        )
        .child(value)
}

fn truncate_chars(s: &str, max: usize) -> String {
    let mut chars = s.chars();
    let taken: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        format!("{taken}…")
    } else {
        taken
    }
}
