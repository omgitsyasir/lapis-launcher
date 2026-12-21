//! Compact table-style list layout for the Library view.

use chrono::Utc;
use gpui::prelude::FluentBuilder;
use gpui::{
    Div, InteractiveElement, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement,
    Styled, StyledImage, div, hsla, linear_color_stop, linear_gradient, px,
};
use gpui_kit::component::{Icon, Sizable, Size, StyledExt, theme::Theme};
use lapis_domain::{EffectiveDetails, GameEntity, GameState, GameSyncKind};

use super::banner::BannerArt;
use super::card_parts::{
    LibraryRenderCtx, action_button, fav_button, game_flags, game_key, game_menu_for,
    has_deliverable_source, pin_button, select_toggle, title_runs, with_game_menu,
};
use super::filter::{cover_hue, game_has_conflict, game_monogram};
use crate::routes::Route;
use crate::views::artwork;
use crate::widgets::{LapisIcon, format_bytes, format_playtime, format_relative, status_pill};

const ROW_GAP: f32 = 8.0;

/// Renders the compact list/table layout for `games`.
pub fn render_list(games: &[&GameEntity], ctx: &LibraryRenderCtx<'_>) -> Div {
    let theme = ctx.theme;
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

    let header_cell =
        |width: f32, label: &'static str| div().w(px(width)).flex_shrink_0().child(label);
    table = table.child(
        div()
            .flex()
            .items_center()
            .gap(px(ROW_GAP))
            .px(px(14.0))
            .py(px(8.0))
            .border_b_1()
            .border_color(theme.colors.border)
            .text_xs()
            .font_medium()
            .text_color(theme.colors.muted_foreground)
            .child(div().w(px(20.0)).flex_shrink_0())
            .child(div().w(px(80.0)).flex_shrink_0())
            .child(div().flex_1().min_w_0().child("TITLE"))
            .child(header_cell(100.0, "STATUS"))
            .child(header_cell(78.0, "PLAYTIME"))
            .child(header_cell(88.0, "LAST PLAYED"))
            .child(header_cell(70.0, "CLOUD"))
            .child(header_cell(78.0, "ON DISK"))
            .child(div().w(px(52.0)).flex_shrink_0())
            .child(div().w(px(76.0)).flex_shrink_0()),
    );

    for (idx, game) in games.iter().enumerate() {
        let has_conflict = game_has_conflict(game, ctx.conflict_ids);
        let cover_source = artwork::resolve(game, ctx.media_root, BannerArt::Header.kinds());
        let is_last = idx + 1 == games.len();
        table = table.child(render_row(
            game,
            has_conflict,
            cover_source,
            now,
            is_last,
            ctx,
        ));
    }
    table
}

fn render_row(
    game: &GameEntity,
    has_conflict: bool,
    cover_source: Option<artwork::ArtworkSource>,
    now: chrono::DateTime<Utc>,
    is_last: bool,
    ctx: &LibraryRenderCtx<'_>,
) -> impl IntoElement {
    let theme = ctx.theme;
    let state_entity = ctx.state;
    let details = EffectiveDetails::of(game);
    let game_id = game.id;
    let nav_entity = state_entity.clone();
    let (is_installed, is_running) = game_flags(game);
    let id_key = game_key(game_id);
    let selected = ctx.is_selected(&game_id);
    let cursor = ctx.is_cursor(&game_id);
    let pinned = ctx.is_pinned(game_id);
    let highlight = ctx.highlight_for(game_id);
    let accent = super::card_parts::game_accent(&game.title, game_id);

    let developer = details
        .developers
        .first()
        .cloned()
        .unwrap_or_else(|| "Unknown developer".to_string());

    let (status_label, status_color) = state_badge(game.state, theme);
    let playtime = format_playtime(details.playtime_seconds);
    let last_played = details
        .last_played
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

    let thumb: gpui::AnyElement = if let Some(image) = cover_source
        .as_ref()
        .and_then(|source| artwork::image(source, ctx.art_cache))
    {
        image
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

    let mut row = div()
        .id(("lib-row", id_key))
        .flex()
        .items_center()
        .gap(px(ROW_GAP))
        .px(px(14.0))
        .py(px(8.0))
        .cursor_pointer()
        .when(cursor || selected, |r| r.bg(accent.opacity(0.14)))
        .when(cursor, |r| r.border_l_2().border_color(accent))
        .hover(|s| s.bg(theme.colors.accent.opacity(0.75)))
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        });

    if !is_last {
        row = row
            .border_b_1()
            .border_color(theme.colors.border.opacity(0.6));
    }

    row = row
        .child(div().w(px(20.0)).flex_shrink_0().child(select_toggle(
            "lib-list-sel",
            id_key,
            game_id,
            selected,
            state_entity,
            theme,
        )))
        .child(
            div()
                .w(px(80.0))
                .h(px(45.0))
                .rounded(px(6.0))
                .overflow_hidden()
                .border_1()
                .border_color(accent.opacity(0.45))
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
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .min_w_0()
                        .child(title_runs(&game.title, highlight, theme, false)),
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
                .w(px(100.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .child(status_pill(status_label, status_color)),
        )
        .child(
            div()
                .w(px(78.0))
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.colors.foreground)
                .child(playtime),
        )
        .child(
            div()
                .w(px(88.0))
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(last_played),
        )
        .child(
            div()
                .w(px(70.0))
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
                .w(px(78.0))
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(disk_size),
        )
        .child(
            div()
                .w(px(52.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(fav_button(
                    "lib-list-fav",
                    id_key,
                    game_id,
                    details.favorite,
                    state_entity,
                    theme,
                ))
                .child(pin_button(
                    "lib-list-pin",
                    id_key,
                    game_id,
                    pinned,
                    state_entity,
                    theme,
                )),
        )
        .child(
            div()
                .w(px(76.0))
                .flex_shrink_0()
                .flex()
                .justify_end()
                .child(action_button(
                    "lib-list-play",
                    id_key,
                    game_id,
                    &game.title,
                    is_installed,
                    is_running,
                    has_deliverable_source(game),
                    Size::XSmall,
                    state_entity,
                )),
        );

    with_game_menu(row, game_menu_for(game, state_entity, pinned))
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
