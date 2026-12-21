//! Shared launch flow: direct launch, stop, and the "Ask each time" launch option picker.

use std::collections::BTreeMap;

use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{ActiveTheme, Sizable, Size, WindowExt, alert::Alert, tag::Tag};
use lapis_engine::LaunchRequestDto;
use uuid::Uuid;

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};
use crate::views::launch_options::{asks_each_time, launch_options_for};

/// Launches a game directly, or stops it when `is_running`, reporting the result as a toast.
pub(crate) fn launch_or_stop_game(
    state_entity: Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    is_running: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if is_running {
        stop_game_direct(&state_entity, game_id, title, cx);
        return;
    }
    launch_or_ask(state_entity, game_id, title, BTreeMap::new(), window, cx);
}

/// Stops `game_id` and reports the result as a toast.
pub(crate) fn stop_game_direct(
    state_entity: &Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    cx: &mut App,
) {
    let backend = state_entity.read(cx).backend.clone();
    let state = state_entity.clone();
    spawn_with_result(
        cx,
        async move { backend.stop_game(game_id).await.map(|()| "Stopped") },
        move |res, cx| {
            state.update(cx, |s, cx| match res {
                Ok(verb) => {
                    s.log_event(format!("{verb} {title}"));
                    s.push_toast(format!("{verb} {title}"), ToastTone::Success, cx);
                    s.refresh_games(cx);
                }
                Err(err) => {
                    s.log_event(format!("Action failed for {title}: {}", err.message));
                    s.push_toast(format!("{title}: {}", err.message), ToastTone::Error, cx);
                }
            });
        },
    );
}

/// Launches `game_id` without prompting. When `action` is `None` the engine picks the best action.
pub(crate) fn launch_game_direct(
    state_entity: &Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    action: Option<String>,
    attributes: BTreeMap<String, String>,
    cx: &mut App,
) {
    let backend = state_entity.read(cx).backend.clone();
    let state = state_entity.clone();
    spawn_with_result(
        cx,
        async move {
            let req = LaunchRequestDto {
                game_id,
                action,
                attributes,
                ..LaunchRequestDto::default()
            };
            backend.launch_game(req).await.map(|_| "Launched")
        },
        move |res, cx| {
            state.update(cx, |s, cx| match res {
                Ok(verb) => {
                    s.log_event(format!("{verb} {title}"));
                    s.push_toast(format!("{verb} {title}"), ToastTone::Success, cx);
                    s.refresh_games(cx);
                }
                Err(err) => {
                    s.log_event(format!("Action failed for {title}: {}", err.message));
                    s.push_toast(format!("{title}: {}", err.message), ToastTone::Error, cx);
                }
            });
        },
    );
}

/// Launches directly unless the game is in the "Ask each time" list, in which case a picker opens.
pub(crate) fn launch_or_ask(
    state_entity: Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    attributes: BTreeMap<String, String>,
    window: &mut Window,
    cx: &mut App,
) {
    let ask = asks_each_time(&state_entity.read(cx).ask_launch_games, game_id);
    if ask {
        open_launch_picker(state_entity, game_id, title, attributes, window, cx);
    } else {
        launch_game_direct(&state_entity, game_id, title, None, attributes, cx);
    }
}

/// Opens the gpui-kit dialog that lets the player pick a launch action for this session.
pub(crate) fn open_launch_picker(
    state_entity: Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    attributes: BTreeMap<String, String>,
    window: &mut Window,
    cx: &mut App,
) {
    let dialog_title = SharedString::from(format!("Launch {title}"));
    let dlg = cx.new(|cx| LaunchPickerDialog::new(state_entity, game_id, title, attributes, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title(dialog_title.clone())
            .w(px(480.0))
            .child(dlg.clone())
    });
}

/// Dialog content that re-derives the game's launch options from live state on every render, so
/// actions added, accepted, or edited while the picker is open show up immediately.
struct LaunchPickerDialog {
    state: Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    attributes: BTreeMap<String, String>,
    _subscription: Subscription,
}

impl LaunchPickerDialog {
    fn new(
        state: Entity<LauncherState>,
        game_id: Uuid,
        title: String,
        attributes: BTreeMap<String, String>,
        cx: &mut Context<Self>,
    ) -> Self {
        let sub = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            state,
            game_id,
            title,
            attributes,
            _subscription: sub,
        }
    }
}

impl Render for LaunchPickerDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let options = launch_options_for(&self.state.read(cx).games, self.game_id);
        let all_pending = options.iter().all(|option| option.pending);
        let mut list = div().flex().flex_col().gap(px(6.0)).child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Choose a launch action for this session."),
        );
        if all_pending {
            list = list.child(
                Alert::warning(
                    "launch-picker-all-pending",
                    "Every action for this game is pending on this device. Accept or configure actions in the game's Launch tab before launching.",
                )
                .with_size(Size::Small),
            );
        }
        let game_id = self.game_id;
        for (idx, option) in options.iter().enumerate() {
            let state = self.state.clone();
            let title_for_click = self.title.clone();
            let attributes = self.attributes.clone();
            let action = option.action.clone();
            let pending = option.pending;
            let mut row = div()
                .id(("launch-option", idx))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .w_full()
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(if option.is_primary {
                    theme.colors.primary.opacity(0.5)
                } else {
                    theme.colors.border
                })
                .bg(if option.is_primary {
                    theme.colors.primary.opacity(0.10)
                } else {
                    theme.colors.secondary.opacity(0.5)
                })
                .when(!pending, |row| {
                    row.cursor_pointer()
                        .hover(|s| s.bg(theme.colors.accent.opacity(0.7)))
                        .on_click(move |_, window, cx| {
                            window.close_dialog(cx);
                            launch_game_direct(
                                &state,
                                game_id,
                                title_for_click.clone(),
                                action.clone(),
                                attributes.clone(),
                                cx,
                            );
                        })
                })
                .when(pending, |row| row.opacity(0.55))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.colors.foreground)
                                .child(option.label.clone()),
                        )
                        .when(option.is_primary, |row| {
                            row.child(
                                Tag::custom(
                                    theme.colors.primary.opacity(0.14),
                                    theme.colors.primary,
                                    theme.colors.primary.opacity(0.45),
                                )
                                .child("Primary"),
                            )
                        })
                        .when(option.pending, |row| {
                            row.child(
                                Tag::custom(
                                    theme.colors.warning.opacity(0.14),
                                    theme.colors.warning,
                                    theme.colors.warning.opacity(0.45),
                                )
                                .child("Pending"),
                            )
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .truncate()
                        .child(option.detail.clone()),
                );
            if option.pending {
                row = row.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.warning)
                        .child("This action was received from another device and has not been accepted on this one yet."),
                );
            }
            list = list.child(row);
        }
        list
    }
}
