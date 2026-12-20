//! Steam-style cover wall for the Library view: art-only tiles that reveal actions on hover.

use std::collections::HashSet;
use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, linear_color_stop, linear_gradient,
    px,
};
use gpui_kit::component::{
    IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{GameEntity, GameState};
use uuid::Uuid;

use super::filter::{game_has_conflict, resolve_cover_path};
use super::grid::{render_cloud_badge, render_fallback_poster, state_label};
use super::launch_or_stop_game;
use crate::routes::Route;
use crate::state::LauncherState;

const TILE_WIDTH: f32 = 156.0;
const TILE_HEIGHT: f32 = 234.0;

/// Renders the dense art-first grid for `games`, scaled by `scale` (`0.65..=1.60`).
pub(super) fn render_steam_grid(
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
        .gap(px((10.0 * scale).max(6.0)))
        .pb(px(24.0));

    for game in games {
        let has_conflict = game_has_conflict(game, conflict_game_ids);
        let cover_path = resolve_cover_path(game, media_root);
        grid = grid.child(render_tile(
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

fn render_tile(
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
    let width = (TILE_WIDTH * scale).max(92.0);
    let height = (TILE_HEIGHT * scale).max(138.0);

    let poster_visual: gpui::AnyElement = if let Some(path) = cover_path {
        img(path)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        render_fallback_poster(game, scale, theme).into_any_element()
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
        .id(("steam-grid-act", id_key))
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            Button::new(("steam-grid-play", id_key))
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
        .id(("steam-tile", id_key))
        .group("steam-tile")
        .w(px(width))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(8.0))
        .border_1()
        .border_color(if is_running {
            theme.colors.success.opacity(0.7)
        } else {
            theme.colors.border.opacity(0.55)
        })
        .bg(theme.colors.secondary)
        .cursor_pointer()
        .hover(|s| s.border_color(theme.colors.primary))
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(
            div()
                .relative()
                .w_full()
                .h(px(height))
                .overflow_hidden()
                .bg(theme.colors.muted)
                .child(poster_visual)
                .when(is_running, |tile| {
                    tile.child(
                        div()
                            .absolute()
                            .top(px(6.0))
                            .left(px(6.0))
                            .w(px(8.0))
                            .h(px(8.0))
                            .rounded_full()
                            .bg(theme.colors.success),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .top(px(6.0))
                        .right(px(6.0))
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
                        .inset_0()
                        .flex()
                        .flex_col()
                        .justify_end()
                        .gap(px(6.0))
                        .px(px(9.0))
                        .py(px(9.0))
                        .bg(linear_gradient(
                            180.0,
                            linear_color_stop(theme.colors.overlay.opacity(0.0), 0.0),
                            linear_color_stop(theme.colors.overlay.opacity(0.94), 1.0),
                        ))
                        .opacity(0.0)
                        .group_hover("steam-tile", |s| s.opacity(1.0))
                        .child(
                            div()
                                .text_xs()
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
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_xs()
                                        .text_color(theme.colors.muted_foreground)
                                        .child(state_label(game.state)),
                                )
                                .child(overlay_btn),
                        ),
                ),
        )
}
