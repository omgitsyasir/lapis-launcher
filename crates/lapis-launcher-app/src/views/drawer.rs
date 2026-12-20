//! Right contextual drawer: active Transfers, recent Saves, and live Activity Logs.

use crate::state::{DrawerTab, LauncherState};
use crate::widgets::{LapisIcon, format_relative, status_pill};
use chrono::Utc;
use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, Size,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};

/// Renders the collapsible right contextual drawer (`320px` wide).
pub fn render_drawer(
    state_entity: &Entity<LauncherState>,
    _window: &mut Window,
    cx: &mut Context<super::shell::ShellView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let active_tab = state_entity.read(cx).drawer_tab;
    let now = Utc::now();

    let tab_btn =
        |tab: DrawerTab, id: &'static str, icon: LapisIcon, entity: Entity<LauncherState>| {
            let selected = active_tab == tab;
            let bg = if selected {
                theme.colors.accent
            } else {
                gpui::transparent_black()
            };
            let fg = if selected {
                theme.colors.foreground
            } else {
                theme.colors.muted_foreground
            };
            div()
                .id(id)
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .py(px(6.0))
                .px(px(8.0))
                .rounded(px(6.0))
                .bg(bg)
                .text_xs()
                .text_color(fg)
                .cursor_pointer()
                .hover(|s| s.bg(theme.colors.accent.opacity(0.7)))
                .child(Icon::new(icon).with_size(px(13.0)).text_color(fg))
                .child(tab.label())
                .on_click(move |_, _, cx| {
                    entity.update(cx, |s, cx| s.set_drawer_tab(tab, cx));
                })
        };

    let body = match active_tab {
        DrawerTab::Transfers => {
            let data = {
                let state = state_entity.read(cx);
                crate::views::transfers::TransferViewData::from_state(state)
            };
            crate::views::transfers::render_transfers_tab(data, state_entity, &theme, cx)
        }
        DrawerTab::Saves => {
            let state = state_entity.read(cx);
            render_saves_tab(state, &theme, now)
        }
        DrawerTab::Logs => {
            let state = state_entity.read(cx);
            render_logs_tab(state, &theme, now)
        }
    };

    let close_entity = state_entity.clone();
    div()
        .w(px(320.0))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .border_l_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.sidebar)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(12.0))
                .py(px(10.0))
                .border_b_1()
                .border_color(theme.colors.border)
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.colors.foreground)
                        .child("Activity"),
                )
                .child(
                    Button::new("drawer-close")
                        .ghost()
                        .with_size(Size::XSmall)
                        .label("×")
                        .on_click(move |_, _, cx| {
                            close_entity.update(cx, |s, cx| s.toggle_drawer(cx));
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(4.0))
                .p(px(8.0))
                .border_b_1()
                .border_color(theme.colors.border)
                .child(tab_btn(
                    DrawerTab::Transfers,
                    "drawer-tab-transfers",
                    LapisIcon::DownloadBolt,
                    state_entity.clone(),
                ))
                .child(tab_btn(
                    DrawerTab::Saves,
                    "drawer-tab-saves",
                    LapisIcon::MemoryCard,
                    state_entity.clone(),
                ))
                .child(tab_btn(
                    DrawerTab::Logs,
                    "drawer-tab-logs",
                    LapisIcon::ServerNode,
                    state_entity.clone(),
                )),
        )
        .child(
            div()
                .id("drawer-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .p(px(12.0))
                .child(body),
        )
}

fn render_saves_tab(
    state: &LauncherState,
    theme: &gpui_kit::component::theme::Theme,
    now: chrono::DateTime<Utc>,
) -> gpui::AnyElement {
    if state.saves.is_empty() {
        return empty_drawer_note("No cloud save snapshots yet.", theme);
    }
    let mut col = div().flex().flex_col().gap(px(8.0));
    for entry in state.saves.iter().take(20) {
        let game_title = state
            .games
            .iter()
            .find(|g| g.id == entry.game_id)
            .map(|g| g.title.clone())
            .unwrap_or_else(|| "Unknown Game".to_string());
        let label = entry
            .label
            .clone()
            .unwrap_or_else(|| entry.provider.clone());
        let tone = if entry.conflict {
            theme.colors.warning
        } else {
            theme.colors.success
        };
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .min_w_0()
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_sm()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme.colors.foreground)
                                .child(game_title),
                        )
                        .child(status_pill(
                            if entry.conflict { "Conflict" } else { "Synced" },
                            tone,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(label)
                        .child(format_relative(entry.saved_at, now)),
                ),
        );
    }
    gpui::IntoElement::into_any_element(col)
}

fn render_logs_tab(
    state: &LauncherState,
    theme: &gpui_kit::component::theme::Theme,
    now: chrono::DateTime<Utc>,
) -> gpui::AnyElement {
    if state.logs.is_empty() {
        return empty_drawer_note("No events recorded yet.", theme);
    }
    let mut col = div().flex().flex_col().gap(px(6.0));
    for entry in &state.logs {
        col = col.child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(8.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(theme.colors.border.opacity(0.6))
                .text_xs()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(theme.colors.foreground)
                        .child(entry.message.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(theme.colors.muted_foreground)
                        .child(format_relative(entry.at, now)),
                ),
        );
    }
    gpui::IntoElement::into_any_element(col)
}

fn empty_drawer_note(
    text: &'static str,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    gpui::IntoElement::into_any_element(
        div()
            .py(px(24.0))
            .flex()
            .justify_center()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(text),
    )
}
