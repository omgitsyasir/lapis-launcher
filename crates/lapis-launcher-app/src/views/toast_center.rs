//! Toast stack with exit transitions plus a notification history center overlay.

use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use gpui_kit::component::{
    ActiveTheme, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};

use crate::anim;
use crate::i18n;
use crate::state::{LauncherState, ToastItem, ToastTone};
use crate::views::shell::ShellView;

fn tone_color(tone: ToastTone, theme: &gpui_kit::component::theme::Theme) -> gpui::Hsla {
    match tone {
        ToastTone::Info => theme.colors.info,
        ToastTone::Success => theme.colors.success,
        ToastTone::Warning => theme.colors.warning,
        ToastTone::Error => theme.colors.danger,
    }
}

/// Renders the transient toast stack with enter and exit transitions.
pub fn render_toasts(
    state_entity: &Entity<LauncherState>,
    cx: &mut Context<ShellView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let toasts = state_entity.read(cx).toasts.clone();
    let mut stack = div()
        .absolute()
        .bottom(px(16.0))
        .right(px(16.0))
        .flex()
        .flex_col()
        .gap(px(8.0));
    for item in toasts {
        let color = tone_color(item.tone, &theme);
        let entity = state_entity.clone();
        let id = item.id;
        let exiting = item.exiting;
        let toast = div()
            .id(("toast", id))
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(12.0))
            .py(px(8.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(color.opacity(0.45))
            .bg(theme.colors.popover)
            .shadow_md()
            .text_xs()
            .text_color(theme.colors.foreground)
            .cursor_pointer()
            .child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(color))
            .child(item.message)
            .on_click(move |_, _, cx| {
                entity.update(cx, |s, cx| s.dismiss_toast(id, cx));
            });
        stack = stack.child(if exiting {
            anim::exit_right(("toast-exit", id), toast).into_any_element()
        } else {
            anim::enter_right(("toast-enter", id), toast).into_any_element()
        });
    }
    stack
}

/// Renders the expandable notification history panel when open.
pub fn render_toast_center(
    state_entity: &Entity<LauncherState>,
    cx: &mut Context<ShellView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let history: Vec<ToastItem> = state_entity
        .read(cx)
        .toast_history
        .iter()
        .rev()
        .cloned()
        .collect();
    let close_e = state_entity.clone();
    let clear_e = state_entity.clone();
    let backdrop_e = state_entity.clone();
    let export_e = state_entity.clone();

    let mut list = div().flex().flex_col().gap(px(6.0));
    if history.is_empty() {
        list = list.child(
            div()
                .py(px(18.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(i18n::tr("toast_center.empty")),
        );
    } else {
        for item in history {
            let color = tone_color(item.tone, &theme);
            list = list.child(
                div()
                    .id(("toast-history", item.id))
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(theme.colors.muted)
                    .child(
                        div()
                            .mt(px(4.0))
                            .w(px(6.0))
                            .h(px(6.0))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(color),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(theme.colors.foreground)
                            .child(item.message),
                    )
                    .child(div().flex_shrink_0().text_xs().text_color(color).child(
                        match item.tone {
                            ToastTone::Info => "Info",
                            ToastTone::Success => "Success",
                            ToastTone::Warning => "Warning",
                            ToastTone::Error => "Error",
                        },
                    )),
            );
        }
    }

    div()
        .id("toast-center-backdrop")
        .absolute()
        .inset(px(0.0))
        .on_click(move |_, _, cx| {
            backdrop_e.update(cx, |s, cx| s.close_toast_center(cx));
        })
        .child(
            div()
                .id("toast-center-panel")
                .absolute()
                .top(px(44.0))
                .right(px(14.0))
                .w(px(360.0))
                .max_h(px(440.0))
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(px(12.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.popover)
                .shadow_lg()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .px(px(12.0))
                        .py(px(10.0))
                        .border_b_1()
                        .border_color(theme.colors.border)
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .child(i18n::tr("toast_center.title")),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    Button::new("toast-center-export")
                                        .ghost()
                                        .with_size(Size::XSmall)
                                        .label("Export diagnostics")
                                        .on_click(move |_, _, cx| {
                                            export_e.update(cx, |s, cx| s.export_diagnostics(cx));
                                        }),
                                )
                                .child(
                                    Button::new("toast-center-clear")
                                        .ghost()
                                        .with_size(Size::XSmall)
                                        .label(i18n::tr("toast_center.clear"))
                                        .on_click(move |_, _, cx| {
                                            clear_e.update(cx, |s, cx| s.clear_toast_history(cx));
                                        }),
                                )
                                .child(
                                    Button::new("toast-center-close")
                                        .ghost()
                                        .with_size(Size::XSmall)
                                        .icon(IconName::Close)
                                        .on_click(move |_, _, cx| {
                                            close_e.update(cx, |s, cx| s.close_toast_center(cx));
                                        }),
                                ),
                        ),
                )
                .child(
                    div()
                        .id("toast-center-list")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .p(px(8.0))
                        .child(list),
                ),
        )
}
