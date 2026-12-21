//! Achievements tab: progress bar, search, filter chips (including hidden), rarity, unlock
//! dates, icon zoom, and manual metadata refresh.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, Size,
    button::{Button, Toggle, ToggleGroup},
    input::Input,
    progress::Progress,
};

use crate::views::detail::{AchFilter, GameDetailView, lucide_icon};
use crate::widgets::{LapisIcon, status_pill};

pub fn render_achievements(
    view: &GameDetailView,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let card_bg = theme.colors.secondary;
    let border = theme.colors.border;
    let fg = theme.colors.foreground;
    let muted = theme.colors.muted_foreground;
    let primary = view
        .game(cx)
        .map(|g| crate::theme::game_accent_color(&g.title, g.id.as_u64_pair().1))
        .unwrap_or(theme.colors.primary);
    let success = theme.colors.success;
    let warning = theme.colors.warning;

    let all = view
        .details
        .as_ref()
        .map(|d| d.achievements.as_slice())
        .unwrap_or(&[]);
    let total = all.len();
    let unlocked_count = all.iter().filter(|a| a.unlocked).count();
    let pct = if total > 0 {
        (unlocked_count as f32 / total as f32) * 100.0
    } else {
        0.0
    };
    let query = view.ach_search.read(cx).value().trim().to_ascii_lowercase();

    let filtered: Vec<_> = all
        .iter()
        .filter(|a| match view.ach_filter {
            AchFilter::All => true,
            AchFilter::Unlocked => a.unlocked,
            AchFilter::Locked => !a.unlocked,
            AchFilter::Hidden => a.hidden,
        })
        .filter(|a| {
            query.is_empty()
                || a.name.to_ascii_lowercase().contains(&query)
                || a.description
                    .as_deref()
                    .is_some_and(|d| d.to_ascii_lowercase().contains(&query))
                || a.id.to_ascii_lowercase().contains(&query)
        })
        .collect();

    let header_card = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(18.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border)
        .bg(card_bg)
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
                            Icon::new(LapisIcon::Trophy)
                                .with_size(px(18.0))
                                .text_color(primary),
                        )
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
                                .child(format!("{unlocked_count} of {total} Unlocked")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            Button::new("ach-refresh")
                                .outline()
                                .small()
                                .loading(view.loading)
                                .icon(lucide_icon("icons/refresh-cw.svg", 12.0).text_color(fg))
                                .label("Refresh metadata")
                                .on_click(cx.listener(|this, _, _, cx| this.refresh_metadata(cx))),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(primary)
                                .child(format!("{pct:.0}%")),
                        ),
                ),
        )
        .child(
            Progress::new("detail-ach-progress")
                .value(pct)
                .color(primary),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    ToggleGroup::new("ach-filter-group")
                        .segmented()
                        .single()
                        .with_size(Size::Small)
                        .children(AchFilter::ALL.iter().copied().map(|filter| {
                            Toggle::new(("ach-filter", filter as usize))
                                .label(filter.label())
                                .checked(filter == view.ach_filter)
                        }))
                        .on_click(cx.listener(|this, states: &Vec<bool>, _, cx| {
                            if let Some(idx) = states.iter().position(|checked| *checked)
                                && let Some(filter) = AchFilter::ALL.get(idx).copied()
                            {
                                this.ach_filter = filter;
                                cx.notify();
                            }
                        })),
                )
                .child(
                    div()
                        .w(px(230.0))
                        .child(Input::new(&view.ach_search).cleanable(false)),
                ),
        );

    let list = if total == 0 {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .p(px(36.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(border)
            .bg(card_bg)
            .child(
                Icon::new(LapisIcon::TrophyLocked)
                    .with_size(px(28.0))
                    .text_color(muted),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child("No achievements metadata available."),
            )
            .into_any_element()
    } else if filtered.is_empty() {
        div()
            .p(px(24.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(border)
            .bg(card_bg)
            .text_sm()
            .text_color(muted)
            .child("No achievements match the current search or filter.")
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .children(filtered.iter().enumerate().map(|(idx, ach)| {
                let icon = if ach.unlocked {
                    LapisIcon::Trophy
                } else {
                    LapisIcon::TrophyLocked
                };
                let icon_color = if ach.unlocked { primary } else { muted };
                let locked_hidden = ach.hidden && !ach.unlocked;
                let desc = if locked_hidden {
                    "Hidden achievement".to_owned()
                } else {
                    ach.description
                        .clone()
                        .filter(|d| !d.is_empty())
                        .unwrap_or_else(|| "No description provided.".to_owned())
                };
                let display_name = if locked_hidden {
                    "Hidden achievement".to_string()
                } else {
                    ach.name.clone()
                };
                let icon_src = if ach.unlocked {
                    ach.icon.clone().or_else(|| ach.icon_gray.clone())
                } else {
                    ach.icon_gray.clone().or_else(|| ach.icon.clone())
                };
                let cached_icon = icon_src.as_deref().and_then(|s| view.image_cache.get(s));
                let zoom_src = icon_src.clone();
                let icon_el: AnyElement = match cached_icon {
                    Some(crate::image_cache::CachedImage::Ready(r)) => div()
                        .w(px(48.0))
                        .h(px(48.0))
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .bg(icon_color.opacity(0.14))
                        .flex_shrink_0()
                        .cursor_pointer()
                        .child(img(r.clone()).size_full().object_fit(ObjectFit::Cover))
                        .into_any_element(),
                    _ => div()
                        .w(px(48.0))
                        .h(px(48.0))
                        .rounded(px(8.0))
                        .bg(icon_color.opacity(0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .when(zoom_src.is_some(), |d| d.cursor_pointer())
                        .child(Icon::new(icon).with_size(px(22.0)).text_color(icon_color))
                        .into_any_element(),
                };
                let icon_wrap = div()
                    .id(("ach-icon", idx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(src) = zoom_src.as_ref() {
                            this.ach_zoom = Some(src.clone());
                            cx.notify();
                        }
                    }))
                    .child(icon_el);

                let (tier_label, tier_color): (Option<String>, gpui::Hsla) =
                    match ach.tier.as_deref() {
                        Some("common") => (Some("Common".into()), muted),
                        Some("uncommon") => (Some("Uncommon".into()), success),
                        Some("rare") => (Some("Rare".into()), primary),
                        Some("ultra_rare") => (Some("Ultra rare".into()), warning),
                        Some(other) => (Some(other.to_owned()), muted),
                        None => (None, muted),
                    };
                let unlocked_date = ach
                    .unlocked_at
                    .as_deref()
                    .and_then(|raw| chrono::DateTime::parse_from_rfc3339(raw).ok())
                    .map(|dt| dt.format("%Y-%m-%d").to_string());

                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .p(px(14.0))
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(if ach.unlocked {
                        primary.opacity(0.32)
                    } else {
                        border
                    })
                    .bg(card_bg)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .min_w_0()
                            .flex_1()
                            .child(icon_wrap)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .flex_wrap()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(fg)
                                                    .truncate()
                                                    .child(display_name),
                                            )
                                            .when_some(tier_label.clone(), |r, tier| {
                                                r.child(status_pill(tier, tier_color))
                                            })
                                            .when(ach.hidden, |r| {
                                                r.child(
                                                    lucide_icon("icons/eye-off.svg", 12.0)
                                                        .text_color(muted),
                                                )
                                            }),
                                    )
                                    .child(div().text_xs().text_color(muted).child(desc)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(4.0))
                            .flex_shrink_0()
                            .when_some(ach.percent, |c, pct| {
                                c.child(div().text_xs().text_color(muted).child(format!(
                                    "{pct:.1}% of players{}",
                                    if pct < 10.0 { " · rare" } else { "" }
                                )))
                            })
                            .when(ach.unlocked, |c| {
                                c.child(if let Some(date) = unlocked_date.clone() {
                                    status_pill(format!("Unlocked {date}"), success)
                                        .into_any_element()
                                } else {
                                    status_pill("Unlocked", success).into_any_element()
                                })
                            })
                            .when(!ach.unlocked, |c| {
                                c.child(div().text_xs().text_color(muted).child("Locked"))
                            }),
                    )
            }))
            .into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w_full()
        .child(header_card)
        .child(list)
}
