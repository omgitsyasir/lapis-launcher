//! Achievements tab: progress bar, filter chips, and crisp trophy cards.

use gpui::{
    Context, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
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

    let filtered: Vec<_> = all
        .iter()
        .filter(|a| match view.ach_filter {
            AchFilter::All => true,
            AchFilter::Unlocked => a.unlocked,
            AchFilter::Locked => !a.unlocked,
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
                        .text_sm()
                        .text_color(primary)
                        .child(format!("{pct:.0}%")),
                ),
        )
        .child(
            Progress::new("detail-ach-progress")
                .value(pct)
                .color(primary),
        )
        .child(div().flex().items_center().gap(px(8.0)).children(
            AchFilter::ALL.iter().copied().map(|filter| {
                let active = filter == view.ach_filter;
                let btn = Button::new(("ach-filter", filter as usize))
                    .small()
                    .label(filter.label())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ach_filter = filter;
                        cx.notify();
                    }));
                if active { btn.primary() } else { btn.ghost() }
            }),
        ));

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
            .child("No achievements match the selected filter.")
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .children(filtered.into_iter().map(|ach| {
                let icon = if ach.unlocked {
                    LapisIcon::Trophy
                } else {
                    LapisIcon::TrophyLocked
                };
                let icon_color = if ach.unlocked { primary } else { muted };
                let locked_hidden = ach.hidden && !ach.unlocked;
                let desc = if locked_hidden {
                    "Hidden achievement"
                } else {
                    ach.description
                        .as_deref()
                        .filter(|d| !d.is_empty())
                        .unwrap_or("No description provided.")
                };
                let display_name = if locked_hidden {
                    "Hidden achievement".to_string()
                } else {
                    ach.name.clone()
                };

                let icon_src = if ach.unlocked {
                    ach.icon.as_deref().or(ach.icon_gray.as_deref())
                } else {
                    ach.icon_gray.as_deref().or(ach.icon.as_deref())
                };
                let cached_icon = icon_src.and_then(|s| view.image_cache.get(s));
                let icon_el = match cached_icon {
                    Some(crate::image_cache::CachedImage::Ready(r)) => div()
                        .w(px(40.0))
                        .h(px(40.0))
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .bg(icon_color.opacity(0.14))
                        .flex_shrink_0()
                        .child(img(r.clone()).size_full().object_fit(ObjectFit::Cover))
                        .into_any_element(),
                    _ => div()
                        .w(px(40.0))
                        .h(px(40.0))
                        .rounded(px(8.0))
                        .bg(icon_color.opacity(0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .child(Icon::new(icon).with_size(px(20.0)).text_color(icon_color))
                        .into_any_element(),
                };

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
                            .child(icon_el)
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
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(fg)
                                                    .truncate()
                                                    .child(display_name),
                                            )
                                            .when_some(ach.tier.clone(), |r, tier| {
                                                r.child(status_pill(tier, primary))
                                            })
                                            .when(ach.hidden, |r| {
                                                r.child(
                                                    lucide_icon("icons/eye-off.svg", 12.0)
                                                        .text_color(muted),
                                                )
                                            }),
                                    )
                                    .child(
                                        div().text_xs().text_color(muted).child(desc.to_string()),
                                    ),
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
                                c.child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!("{pct:.1}%")),
                                )
                            })
                            .child(if ach.unlocked {
                                status_pill("Unlocked", success).into_any_element()
                            } else {
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("Locked")
                                    .into_any_element()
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
