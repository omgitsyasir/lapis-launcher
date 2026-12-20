//! Steam-store-style landscape banner rows for the Library view.
//!
//! Each game is a wide horizontal card: a landscape capsule (header/hero art) on the left and
//! title, genres, tags, release date, playtime and actions on the right, mirroring the Steam
//! store/search layout instead of a portrait poster wall.

use std::collections::HashSet;
use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, hsla, img, linear_color_stop,
    linear_gradient, px,
};
use gpui_kit::component::{
    IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{EffectiveDetails, GameEntity, GameState};
use uuid::Uuid;

use super::filter::{cover_hue, game_has_conflict, game_monogram, resolve_landscape_path};
use super::grid::{render_cloud_badge, state_label};
use super::launch_or_stop_game;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::widgets::{format_bytes, format_playtime};

const BANNER_WIDTH: f32 = 320.0;
const BANNER_HEIGHT: f32 = 150.0;

/// Renders the Steam-style landscape rows for `games`, scaled by `scale` (`0.65..=1.60`).
pub(super) fn render_steam_grid(
    games: &[&GameEntity],
    conflict_game_ids: &HashSet<Uuid>,
    media_root: Option<&Path>,
    scale: f32,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> Div {
    let mut list = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px((12.0 * scale).max(8.0)))
        .pb(px(24.0));

    for game in games {
        let has_conflict = game_has_conflict(game, conflict_game_ids);
        let cover_path = resolve_landscape_path(game, media_root);
        list = list.child(render_banner(
            game,
            has_conflict,
            cover_path,
            scale,
            state_entity,
            theme,
        ));
    }
    list
}

fn render_banner(
    game: &GameEntity,
    has_conflict: bool,
    cover_path: Option<std::path::PathBuf>,
    scale: f32,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> impl IntoElement {
    let details = EffectiveDetails::of(game);
    let game_id = game.id;
    let nav_entity = state_entity.clone();
    let is_running = game.state.is_running();
    let is_installed = matches!(
        game.state,
        GameState::Installed | GameState::Running | GameState::Suspended | GameState::Staged
    );
    let width = (BANNER_WIDTH * scale).max(210.0);
    let height = (BANNER_HEIGHT * scale).max(104.0);
    let pad = (14.0 * scale).max(10.0);

    let art: gpui::AnyElement = if let Some(path) = cover_path {
        img(path)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        landscape_fallback(game, scale, theme).into_any_element()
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

    let genres_line = {
        let mut parts: Vec<String> = Vec::new();
        if let Some(dev) = details.developers.first() {
            parts.push(dev.clone());
        }
        for g in details.genres.iter().take(4) {
            parts.push(g.clone());
        }
        parts.join("  \u{2022}  ")
    };
    let release_line = details
        .released_on
        .map(|d| format!("Released {}", d.format("%b %d, %Y")))
        .unwrap_or_else(|| state_label(game.state).to_string());
    let tags_line = details
        .tags
        .iter()
        .take(5)
        .map(|t| format!("#{t}"))
        .collect::<Vec<_>>()
        .join("  ");
    let playtime = format_playtime(details.playtime_seconds);
    let playtime_label = if details.playtime_seconds == 0 {
        "Unplayed".to_string()
    } else {
        format!("Playtime {playtime}")
    };
    let size_text = game.install_size_bytes.filter(|&b| b > 0).map(format_bytes);

    let overlay_btn = div()
        .id(("steam-row-act", id_key))
        .flex_shrink_0()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            Button::new(("steam-row-play", id_key))
                .with_size(Size::Small)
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
        .id(("steam-row", id_key))
        .group("steam-row")
        .w_full()
        .min_h(px(height))
        .flex()
        .flex_row()
        .items_stretch()
        .overflow_hidden()
        .rounded(px(10.0))
        .border_1()
        .border_color(if is_running {
            theme.colors.success.opacity(0.65)
        } else {
            theme.colors.border
        })
        .bg(theme.colors.secondary)
        .cursor_pointer()
        .hover(|s| {
            s.border_color(theme.colors.primary)
                .bg(theme.colors.accent.opacity(0.55))
        })
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(
            div()
                .relative()
                .w(px(width))
                .flex_shrink_0()
                .overflow_hidden()
                .bg(theme.colors.muted)
                .child(art)
                .when(is_running, |tile| {
                    tile.child(
                        div()
                            .absolute()
                            .top(px(8.0))
                            .left(px(8.0))
                            .w(px(8.0))
                            .h(px(8.0))
                            .rounded_full()
                            .bg(theme.colors.success),
                    )
                })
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
                ),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(8.0))
                .px(px(pad))
                .py(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_lg()
                                        .font_semibold()
                                        .text_color(theme.colors.foreground)
                                        .child(game.title.clone()),
                                )
                                .child({
                                    let fav_entity = state_entity.clone();
                                    let fav = details.favorite;
                                    div()
                                        .id(("steam-fav", id_key))
                                        .flex_shrink_0()
                                        .px(px(5.0))
                                        .py(px(2.0))
                                        .rounded(px(5.0))
                                        .cursor_pointer()
                                        .text_xs()
                                        .text_color(if fav {
                                            theme.colors.warning
                                        } else {
                                            theme.colors.muted_foreground.opacity(0.55)
                                        })
                                        .child(if fav { "\u{2605}" } else { "\u{2606}" })
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            fav_entity
                                                .update(cx, |s, cx| s.toggle_favorite(game_id, cx));
                                        })
                                }),
                        )
                        .when(!genres_line.is_empty(), |col| {
                            col.child(
                                div()
                                    .truncate()
                                    .text_sm()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(genres_line),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(10.0))
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(release_line)
                                .when(!tags_line.is_empty(), |row| {
                                    row.child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(theme.colors.primary.opacity(0.85))
                                            .child(tags_line),
                                    )
                                }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(8.0))
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(playtime_label)
                                .when_some(size_text, |row, size| {
                                    row.child(format!("\u{2022}  {size}"))
                                })
                                .child(format!("\u{2022}  {}", state_label(game.state))),
                        )
                        .child(overlay_btn),
                ),
        )
}

fn landscape_fallback(game: &GameEntity, scale: f32, theme: &Theme) -> impl IntoElement {
    let hue = cover_hue(game.id);
    let c1 = hsla(hue, 0.38, 0.26, 1.0);
    let c2 = hsla((hue + 0.10) % 1.0, 0.42, 0.11, 1.0);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(linear_gradient(
            120.0,
            linear_color_stop(c1, 0.0),
            linear_color_stop(c2, 1.0),
        ))
        .child(
            div()
                .px(px(14.0 * scale))
                .py(px(10.0 * scale))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.foreground.opacity(0.2))
                .bg(theme.colors.overlay.opacity(0.25))
                .text_2xl()
                .font_bold()
                .text_color(theme.colors.foreground.opacity(0.92))
                .child(game_monogram(&game.title)),
        )
}
