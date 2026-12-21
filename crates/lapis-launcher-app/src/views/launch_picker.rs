//! Shared launch flow: direct launch, stop, and the "Ask each time" launch option picker.

use std::collections::BTreeMap;

use gpui::{
    App, Entity, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{ActiveTheme, WindowExt, tag::Tag};
use lapis_domain::GameEntity;
use lapis_engine::LaunchRequestDto;
use uuid::Uuid;

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};

/// One selectable launch action shown in the "Ask each time" picker.
#[derive(Debug, Clone)]
pub(crate) struct LaunchOption {
    pub label: String,
    pub detail: String,
    pub action: Option<String>,
    pub is_primary: bool,
    pub pending: bool,
}

/// Builds the list of explicit launch actions available for `game`.
pub(crate) fn launch_options(game: &GameEntity) -> Vec<LaunchOption> {
    let mut options: Vec<LaunchOption> = game
        .actions
        .iter()
        .map(|action| {
            let mut detail = action.executable.clone();
            if !action.arguments.is_empty() {
                detail.push(' ');
                detail.push_str(&action.arguments.join(" "));
            }
            LaunchOption {
                label: action.name.clone(),
                detail,
                action: Some(if action.id.is_empty() {
                    action.name.clone()
                } else {
                    action.id.clone()
                }),
                is_primary: action.is_primary,
                pending: action.pending,
            }
        })
        .collect();
    if options.is_empty() {
        options.push(LaunchOption {
            label: "Default launch".to_owned(),
            detail: "Let Lapis choose the launch action automatically".to_owned(),
            action: None,
            is_primary: true,
            pending: false,
        });
    } else {
        // Primary first, keep the rest in list order.
        options.sort_by_key(|option| !option.is_primary);
    }
    options
}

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
    let (ask, options) = {
        let state = state_entity.read(cx);
        let ask = state.ask_launch_games.contains(&game_id.to_string());
        let options = state
            .games
            .iter()
            .find(|game| game.id == game_id)
            .map(launch_options)
            .unwrap_or_else(|| {
                vec![LaunchOption {
                    label: "Default launch".to_owned(),
                    detail: "Let Lapis choose the launch action automatically".to_owned(),
                    action: None,
                    is_primary: true,
                    pending: false,
                }]
            });
        (ask, options)
    };
    if ask {
        open_launch_picker(
            state_entity,
            game_id,
            title,
            options,
            attributes,
            window,
            cx,
        );
    } else {
        launch_game_direct(&state_entity, game_id, title, None, attributes, cx);
    }
}

/// Opens the gpui-kit dialog that lets the player pick a launch action for this session.
pub(crate) fn open_launch_picker(
    state_entity: Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    options: Vec<LaunchOption>,
    attributes: BTreeMap<String, String>,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let theme = cx.theme().clone();
        let state = state_entity.clone();
        let title_text = title.clone();
        let attributes = attributes.clone();
        let mut list = div().flex().flex_col().gap(px(6.0)).child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Choose a launch action for this session."),
        );
        for (idx, option) in options.iter().enumerate() {
            let state = state.clone();
            let title_for_click = title_text.clone();
            let attributes = attributes.clone();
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
        dialog
            .title(SharedString::from(format!("Launch {title_text}")))
            .w(px(480.0))
            .child(list)
    });
}
