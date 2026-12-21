//! Steam-store-style landscape banner rows for the Library view.

use gpui::prelude::FluentBuilder;
use gpui::{
    Div, InteractiveElement, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement,
    Styled, StyledImage, div, hsla, linear_color_stop, linear_gradient, px,
};
use gpui_kit::component::{Sizable, Size, StyledExt, theme::Theme};
use lapis_domain::{EffectiveDetails, GameEntity};

use super::activity::{played_indicator, render_sparkline, sparkline_buckets, window_total};
use super::banner::{BannerArt, BannerHover};
use super::card_parts::{
    LibraryRenderCtx, action_button, fav_button, game_flags, game_key, game_menu_for,
    has_deliverable_source, pin_button, render_cloud_badge, select_toggle, state_label, title_runs,
    with_game_menu,
};
use super::filter::{cover_hue, game_has_conflict, game_monogram};
use crate::routes::Route;
use crate::views::artwork;
use crate::widgets::{format_bytes, format_playtime, lucide};

/// Renders the Steam-style landscape rows for `games`, scaled by `scale` (`0.65..=1.60`).
pub(super) fn render_steam_grid(
    games: &[&GameEntity],
    ctx: &LibraryRenderCtx<'_>,
    scale: f32,
) -> Div {
    let mut list = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px((12.0 * scale).max(8.0)))
        .pb(px(24.0));

    for game in games {
        let has_conflict = game_has_conflict(game, ctx.conflict_ids);
        let cover_source = artwork::resolve(game, ctx.media_root, ctx.banner.art.kinds());
        list = list.child(render_banner(game, has_conflict, cover_source, scale, ctx));
    }
    list
}

fn render_banner(
    game: &GameEntity,
    has_conflict: bool,
    cover_source: Option<artwork::ArtworkSource>,
    scale: f32,
    ctx: &LibraryRenderCtx<'_>,
) -> impl IntoElement {
    let theme = ctx.theme;
    let state_entity = ctx.state;
    let banner = ctx.banner;
    let details = EffectiveDetails::of(game);
    let game_id = game.id;
    let nav_entity = state_entity.clone();
    let (is_installed, is_running) = game_flags(game);
    let width = banner.width(scale);
    let height = banner.height(scale);
    let pad = (14.0 * scale).max(10.0);
    let id_key = game_key(game_id);
    let selected = ctx.is_selected(&game_id);
    let cursor = ctx.is_cursor(&game_id);
    let pinned = ctx.is_pinned(game_id);
    let highlight = ctx.highlight_for(game_id);
    let accent = super::card_parts::game_accent(&game.title, game_id);

    let art: gpui::AnyElement = if let Some(image) = cover_source
        .as_ref()
        .and_then(|source| artwork::image(source, ctx.art_cache))
    {
        image
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        match banner.art {
            BannerArt::Poster => banner_poster_fallback(game, scale, theme).into_any_element(),
            _ => landscape_fallback(game, scale, theme).into_any_element(),
        }
    };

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
    let buckets = sparkline_buckets(game_id, ctx.playtime_days, ctx.now);
    let recent_total = window_total(&buckets);
    let played_text = played_indicator(details.last_played, ctx.now);

    let border_base = if cursor || selected {
        accent.opacity(0.95)
    } else if is_running {
        theme.colors.success.opacity(0.7)
    } else {
        accent.opacity(0.30)
    };
    let hover_mode = banner.hover;
    let expand_width = width + 28.0;

    let art_tile = div()
        .relative()
        .w(px(width))
        .flex_shrink_0()
        .overflow_hidden()
        .bg(theme.colors.muted)
        .when(hover_mode == BannerHover::Expand, |tile| {
            tile.group_hover("steam-row", move |s| s.w(px(expand_width)))
        })
        .child(art)
        .child(
            div()
                .absolute()
                .top(px(8.0))
                .left(px(8.0))
                .child(select_toggle(
                    "steam-sel",
                    id_key,
                    game_id,
                    selected,
                    state_entity,
                    theme,
                )),
        )
        .when(banner.show_badges, |tile| {
            tile.child(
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
        });

    let row = div()
        .id(("steam-row", id_key))
        .group("steam-row")
        .relative()
        .w_full()
        .min_h(px(height))
        .flex()
        .flex_row()
        .items_stretch()
        .overflow_hidden()
        .rounded(px(10.0))
        .border_1()
        .border_color(border_base)
        .when(cursor || selected, |r| r.border_2())
        .bg(if cursor || selected {
            accent.opacity(0.08)
        } else {
            theme.colors.secondary
        })
        .cursor_pointer()
        .when(hover_mode != BannerHover::None, |r| {
            r.hover(|s| s.border_color(accent).bg(theme.colors.accent.opacity(0.55)))
        })
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(art_tile)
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
                                .when(is_running, |title_row| {
                                    title_row.child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .flex_shrink_0()
                                            .bg(theme.colors.success),
                                    )
                                })
                                .child(div().flex_1().min_w_0().child(title_runs(
                                    &game.title,
                                    highlight,
                                    theme,
                                    true,
                                )))
                                .child(pin_button(
                                    "steam-pin",
                                    id_key,
                                    game_id,
                                    pinned,
                                    state_entity,
                                    theme,
                                ))
                                .child(fav_button(
                                    "steam-fav",
                                    id_key,
                                    game_id,
                                    details.favorite,
                                    state_entity,
                                    theme,
                                )),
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
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(played_text)
                                .child(format!("\u{2022}  {playtime_label}"))
                                .when_some(size_text, |row, size| {
                                    row.child(format!("\u{2022}  {size}"))
                                })
                                .child(format!("\u{2022}  {}", state_label(game.state)))
                                .when(recent_total > 0, |row| {
                                    row.child(render_sparkline(&buckets, theme))
                                }),
                        )
                        .child(action_button(
                            "steam-play",
                            id_key,
                            game_id,
                            &game.title,
                            is_installed,
                            is_running,
                            has_deliverable_source(game),
                            Size::Small,
                            state_entity,
                        )),
                ),
        )
        .when(pinned && banner.show_badges, |r| {
            r.child(
                div().absolute().bottom(px(8.0)).left(px(8.0)).child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(22.0))
                        .h(px(22.0))
                        .rounded_full()
                        .bg(theme.colors.background.opacity(0.78))
                        .border_1()
                        .border_color(theme.colors.primary.opacity(0.5))
                        .child(
                            lucide("icons/pin.svg")
                                .with_size(px(12.0))
                                .text_color(theme.colors.primary),
                        ),
                ),
            )
        });

    with_game_menu(row, game_menu_for(game, state_entity, pinned))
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

fn banner_poster_fallback(game: &GameEntity, scale: f32, theme: &Theme) -> Div {
    let hue = cover_hue(game.id);
    let c1 = hsla(hue, 0.42, 0.24, 1.0);
    let c2 = hsla((hue + 0.09) % 1.0, 0.48, 0.12, 1.0);
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .bg(linear_gradient(
            145.0,
            linear_color_stop(c1, 0.0),
            linear_color_stop(c2, 1.0),
        ))
        .child(
            div()
                .w(px(56.0 * scale))
                .h(px(56.0 * scale))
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
                .child(game_monogram(&game.title)),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.foreground.opacity(0.75))
                .child("Poster art"),
        )
}
