//! Compact table-style list layout for the Library view.

use std::collections::HashSet;
use std::path::Path;

use chrono::Utc;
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
use crate::widgets::{LapisIcon, format_bytes, format_playtime, format_relative, status_pill};

/// Renders the compact list/table layout for `games`.
pub fn render_list(
    games: &[&GameEntity],
    conflict_game_ids: &HashSet<Uuid>,
    media_root: Option<&Path>,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> Div {
    let now = Utc::now();
    let mut table = div()
        .w_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(10.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.secondary.opacity(0.6));

    table = table.child(
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(14.0))
            .py(px(8.0))
            .border_b_1()
            .border_color(theme.colors.border)
            .text_xs()
            .font_medium()
            .text_color(theme.colors.muted_foreground)
            .child(div().w(px(32.0)).flex_shrink_0())
            .child(div().flex_1().min_w_0().child("TITLE"))
            .child(div().w(px(108.0)).flex_shrink_0().child("STATUS"))
            .child(div().w(px(88.0)).flex_shrink_0().child("PLAYTIME"))
            .child(div().w(px(96.0)).flex_shrink_0().child("LAST PLAYED"))
            .child(div().w(px(74.0)).flex_shrink_0().child("CLOUD"))
            .child(div().w(px(84.0)).flex_shrink_0().child("ON DISK"))
            .child(div().w(px(82.0)).flex_shrink_0()),
    );

    for (idx, game) in games.iter().enumerate() {
        let has_conflict = game_has_conflict(game, conflict_game_ids);
        let cover_path = resolve_cover_path(game, media_root);
        let is_last = idx + 1 == games.len();
        table = table.child(render_row(
            game,
            has_conflict,
            cover_path,
            now,
            is_last,
            state_entity,
            theme,
        ));
    }
    table
}

fn render_row(
    game: &GameEntity,
    has_conflict: bool,
    cover_path: Option<std::path::PathBuf>,
    now: chrono::DateTime<Utc>,
    is_last: bool,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> impl IntoElement {
    let game_id = game.id;
    let nav_entity = state_entity.clone();
    let action_entity = state_entity.clone();
    let action_title = game.title.clone();
    let is_running = game.state.is_running();
    let is_installed = matches!(
        game.state,
        GameState::Installed | GameState::Running | GameState::Suspended | GameState::Staged
    );

    let developer = game
        .metadata
        .developers
        .first()
        .cloned()
        .unwrap_or_else(|| "Unknown developer".to_string());

    let (status_label, status_color) = state_badge(game.state, theme);
    let playtime = format_playtime(game.playtime.total_seconds());
    let last_played = game
        .playtime
        .last_played()
        .map(|ts| format_relative(ts, now))
        .unwrap_or_else(|| "Never".to_string());
    let disk_size = game
        .install_size_bytes
        .filter(|&b| b > 0)
        .map(format_bytes)
        .unwrap_or_else(|| "—".to_string());

    let (cloud_icon, cloud_color, cloud_label) = if has_conflict {
        (LapisIcon::CloudAlert, theme.colors.warning, "Conflict")
    } else {
        match game.sync.state {
            GameSyncKind::Conflict => (LapisIcon::CloudAlert, theme.colors.warning, "Conflict"),
            GameSyncKind::Syncing => (LapisIcon::CloudSync, theme.colors.primary, "Syncing"),
            GameSyncKind::Pending => (LapisIcon::CloudSync, theme.colors.primary, "Pending"),
            GameSyncKind::Synced => (LapisIcon::CloudSave, theme.colors.success, "Synced"),
            GameSyncKind::NotSynced => {
                (LapisIcon::CloudSave, theme.colors.muted_foreground, "Local")
            }
        }
    };

    let thumb: gpui::AnyElement = if let Some(path) = cover_path {
        img(path)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        let hue = cover_hue(game_id);
        let c1 = hsla(hue, 0.42, 0.24, 1.0);
        let c2 = hsla((hue + 0.09) % 1.0, 0.48, 0.12, 1.0);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(linear_gradient(
                145.0,
                linear_color_stop(c1, 0.0),
                linear_color_stop(c2, 1.0),
            ))
            .text_xs()
            .font_bold()
            .text_color(theme.colors.foreground.opacity(0.9))
            .child(game_monogram(&game.title))
            .into_any_element()
    };

    let id_key = game_id.as_u64_pair().0 ^ game_id.as_u64_pair().1.rotate_left(17);
    let action_btn = div()
        .id(("lib-list-act", id_key))
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            Button::new(("lib-list-play", id_key))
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
                .icon(if is_running {
                    IconName::Square
                } else {
                    IconName::Play
                })
                .label(if is_running {
                    "Stop"
                } else if is_installed {
                    "Play"
                } else {
                    "Open"
                })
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

    let mut row = div()
        .id(("lib-row", id_key))
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(14.0))
        .py(px(8.0))
        .cursor_pointer()
        .hover(|s| s.bg(theme.colors.accent.opacity(0.75)))
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        });

    if !is_last {
        row = row
            .border_b_1()
            .border_color(theme.colors.border.opacity(0.6));
    }

    row.child(
        div()
            .w(px(32.0))
            .h(px(46.0))
            .rounded(px(5.0))
            .overflow_hidden()
            .border_1()
            .border_color(theme.colors.border.opacity(0.7))
            .flex_shrink_0()
            .child(thumb),
    )
    .child(
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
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
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .truncate()
                    .child(developer),
            ),
    )
    .child(
        div()
            .w(px(108.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .child(status_pill(status_label, status_color)),
    )
    .child(
        div()
            .w(px(88.0))
            .flex_shrink_0()
            .text_xs()
            .text_color(theme.colors.foreground)
            .child(playtime),
    )
    .child(
        div()
            .w(px(96.0))
            .flex_shrink_0()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(last_played),
    )
    .child(
        div()
            .w(px(74.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(4.0))
            .text_xs()
            .text_color(cloud_color)
            .child(
                Icon::new(cloud_icon)
                    .with_size(px(13.0))
                    .text_color(cloud_color),
            )
            .child(cloud_label),
    )
    .child(
        div()
            .w(px(84.0))
            .flex_shrink_0()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(disk_size),
    )
    .child(
        div()
            .w(px(82.0))
            .flex_shrink_0()
            .flex()
            .justify_end()
            .child(action_btn),
    )
}

fn state_badge(state: GameState, theme: &Theme) -> (&'static str, gpui::Hsla) {
    match state {
        GameState::Running => ("Running", theme.colors.success),
        GameState::Suspended => ("Suspended", theme.colors.warning),
        GameState::Installed => ("Installed", theme.colors.primary),
        GameState::Staged => ("Staged", theme.colors.warning),
        GameState::Queued => ("Queued", theme.colors.muted_foreground),
        GameState::Transferring => ("Transferring", theme.colors.primary),
        GameState::Broken => ("Broken", theme.colors.danger),
        GameState::Available => ("Available", theme.colors.muted_foreground),
        GameState::Catalog => ("Catalog", theme.colors.muted_foreground),
    }
}
