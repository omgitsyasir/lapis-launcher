//! Responsive poster-card grid layout for the Library view.

use std::collections::HashSet;
use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, hsla, img, linear_color_stop,
    linear_gradient, px,
};
use gpui_kit::component::{
    Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{GameEntity, GameState, GameSyncKind};
use uuid::Uuid;

use super::filter::{cover_hue, game_has_conflict, game_monogram, resolve_cover_path};
use super::launch_or_stop_game;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::widgets::{LapisIcon, format_bytes, format_playtime};

const CARD_WIDTH: f32 = 178.0;
const POSTER_HEIGHT: f32 = 267.0;

/// Renders the responsive poster-card grid for `games`.
pub fn render_grid(
    games: &[&GameEntity],
    conflict_game_ids: &HashSet<Uuid>,
    media_root: Option<&Path>,
    scale: f32,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> Div {
    let mut grid = div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap(px(16.0 * scale))
        .pb(px(24.0 * scale));

    for game in games {
        let has_conflict = game_has_conflict(game, conflict_game_ids);
        let cover_path = resolve_cover_path(game, media_root);
        grid = grid.child(render_card(
            game,
            has_conflict,
            cover_path,
            scale,
            state_entity,
            theme,
        ));
    }
    grid
}

fn render_card(
    game: &GameEntity,
    has_conflict: bool,
    cover_path: Option<std::path::PathBuf>,
    scale: f32,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> impl IntoElement {
    let game_id = game.id;
    let nav_entity = state_entity.clone();
    let is_running = game.state.is_running();
    let is_installed = matches!(
        game.state,
        GameState::Installed | GameState::Running | GameState::Suspended | GameState::Staged
    );

    let playtime_text = format_playtime(game.playtime.total_seconds());
    let size_text = game
        .install_size_bytes
        .filter(|&b| b > 0)
        .map(format_bytes)
        .unwrap_or_else(|| state_label(game.state).to_string());

    let poster_visual: gpui::AnyElement = if let Some(path) = cover_path {
        img(path)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        render_fallback_poster(game, scale, theme).into_any_element()
    };

    let border_color = if is_running {
        theme.colors.success.opacity(0.65)
    } else {
        theme.colors.border
    };

    let action_entity = state_entity.clone();
    let action_title = game.title.clone();
    let action_label = if is_running {
        "Stop"
    } else if is_installed {
        "Play"
    } else {
        "Open"
    };
    let action_icon = if is_running {
        IconName::Square
    } else {
        IconName::Play
    };

    let id_key = game_id.as_u64_pair().0 ^ game_id.as_u64_pair().1.rotate_left(17);
    let overlay_btn = div()
        .id(("lib-grid-act", id_key))
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            Button::new(("lib-grid-play", id_key))
                .with_size(Size::XSmall)
                .map(|btn| {
                    if is_running {
                        btn.danger()
                    } else if is_installed {
                        btn.primary()
                    } else {
                        btn.outline()
                    }
                })
                .icon(action_icon)
                .label(action_label)
                .on_click(move |_, _, cx: &mut App| {
                    if is_installed {
                        launch_or_stop_game(
                            action_entity.clone(),
                            game_id,
                            action_title.clone(),
                            is_running,
                            cx,
                        );
                    } else {
                        action_entity
                            .update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
                    }
                }),
        );

    div()
        .id(("lib-card", id_key))
        .group("lib-card")
        .w(px(CARD_WIDTH * scale))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(10.0))
        .border_1()
        .border_color(border_color)
        .bg(theme.colors.secondary)
        .cursor_pointer()
        .hover(|s| {
            s.border_color(theme.colors.primary)
                .bg(theme.colors.accent.opacity(0.65))
        })
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(
            div()
                .relative()
                .w_full()
                .h(px(POSTER_HEIGHT * scale))
                .overflow_hidden()
                .bg(theme.colors.muted)
                .child(poster_visual)
                .child(
                    div()
                        .absolute()
                        .top(px(8.0))
                        .right(px(8.0))
                        .child(render_cloud_badge(
                            game.sync.state,
                            has_conflict,
                            is_running,
                            theme,
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .px(px(8.0))
                        .py(px(8.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .bg(linear_gradient(
                            180.0,
                            linear_color_stop(theme.colors.overlay.opacity(0.0), 0.0),
                            linear_color_stop(theme.colors.overlay.opacity(0.82), 1.0),
                        ))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.foreground.opacity(0.92))
                                .child(state_label(game.state)),
                        )
                        .child(overlay_btn),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .px(px(10.0))
                .py(px(9.0))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(theme.colors.foreground)
                        .truncate()
                        .child(game.title.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(div().truncate().child(playtime_text))
                        .child(div().flex_shrink_0().child(size_text)),
                ),
        )
}

pub(super) fn render_fallback_poster(
    game: &GameEntity,
    scale: f32,
    theme: &Theme,
) -> impl IntoElement {
    let hue = cover_hue(game.id);
    let hue_alt = (hue + 0.09) % 1.0;
    let c1 = hsla(hue, 0.42, 0.24, 1.0);
    let c2 = hsla(hue_alt, 0.48, 0.12, 1.0);
    let monogram = game_monogram(&game.title);

    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.0))
        .bg(linear_gradient(
            145.0,
            linear_color_stop(c1, 0.0),
            linear_color_stop(c2, 1.0),
        ))
        .child(
            div()
                .w(px(64.0 * scale))
                .h(px(64.0 * scale))
                .rounded_full()
                .border_1()
                .border_color(theme.colors.foreground.opacity(0.22))
                .bg(theme.colors.overlay.opacity(0.28))
                .flex()
                .items_center()
                .justify_center()
                .text_2xl()
                .font_bold()
                .text_color(theme.colors.foreground.opacity(0.92))
                .child(monogram),
        )
        .child(
            Icon::new(LapisIcon::Gamepad)
                .with_size(px(18.0 * scale))
                .text_color(theme.colors.foreground.opacity(0.55)),
        )
}

pub(super) fn render_cloud_badge(
    sync_state: GameSyncKind,
    has_conflict: bool,
    is_running: bool,
    theme: &Theme,
) -> impl IntoElement {
    let (icon, color) = if has_conflict {
        (LapisIcon::CloudAlert, theme.colors.warning)
    } else if is_running {
        (LapisIcon::Gamepad, theme.colors.success)
    } else {
        match sync_state {
            GameSyncKind::Conflict => (LapisIcon::CloudAlert, theme.colors.warning),
            GameSyncKind::Syncing | GameSyncKind::Pending => {
                (LapisIcon::CloudSync, theme.colors.primary)
            }
            GameSyncKind::Synced => (LapisIcon::CloudSave, theme.colors.success),
            GameSyncKind::NotSynced => (LapisIcon::CloudSave, theme.colors.muted_foreground),
        }
    };

    div()
        .w(px(24.0))
        .h(px(24.0))
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.45))
        .bg(theme.colors.background.opacity(0.78))
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(icon).with_size(px(13.0)).text_color(color))
}

pub(super) fn state_label(state: GameState) -> &'static str {
    match state {
        GameState::Running => "Running",
        GameState::Suspended => "Suspended",
        GameState::Installed => "Installed",
        GameState::Staged => "Staged",
        GameState::Queued => "Queued",
        GameState::Transferring => "Downloading",
        GameState::Broken => "Needs repair",
        GameState::Available => "Available",
        GameState::Catalog => "Catalog",
    }
}
