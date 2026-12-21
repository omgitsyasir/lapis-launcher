//! Responsive poster-card grid layout for the Library view.

use gpui::prelude::FluentBuilder;
use gpui::{
    Div, InteractiveElement, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement,
    Styled, StyledImage, div, hsla, linear_color_stop, linear_gradient, px,
};
use gpui_kit::component::{Icon, Sizable, Size, StyledExt, theme::Theme};
use lapis_domain::{ArtworkKind, EffectiveDetails, GameEntity};

use super::card_parts::{
    LibraryRenderCtx, action_icon_button, fav_button, game_flags, game_key, game_menu_for,
    has_deliverable_source, pin_button, render_cloud_badge, select_toggle, state_label, title_runs,
    with_game_menu,
};
use super::filter::{cover_hue, game_has_conflict, game_monogram};
use crate::routes::Route;
use crate::views::artwork;
use crate::widgets::{LapisIcon, format_bytes, format_playtime};

const CARD_WIDTH: f32 = 178.0;
const POSTER_HEIGHT: f32 = 267.0;

/// Renders the responsive poster-card grid for `games`.
pub fn render_grid(games: &[&GameEntity], ctx: &LibraryRenderCtx<'_>, scale: f32) -> Div {
    let mut grid = div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap(px(16.0 * scale))
        .pb(px(24.0 * scale));

    for game in games {
        let has_conflict = game_has_conflict(game, ctx.conflict_ids);
        let cover_source = artwork::resolve(
            game,
            ctx.media_root,
            &[ArtworkKind::Poster, ArtworkKind::Header],
        );
        grid = grid.child(render_card(game, has_conflict, cover_source, scale, ctx));
    }
    grid
}

fn render_card(
    game: &GameEntity,
    has_conflict: bool,
    cover_source: Option<artwork::ArtworkSource>,
    scale: f32,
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
    let accent = crate::views::library::card_parts::game_accent(&game.title, game_id);

    let playtime_text = format_playtime(details.playtime_seconds);
    let size_text = game
        .install_size_bytes
        .filter(|&b| b > 0)
        .map(format_bytes)
        .unwrap_or_else(|| state_label(game.state).to_string());

    let poster_visual: gpui::AnyElement = if let Some(image) = cover_source
        .as_ref()
        .and_then(|source| artwork::image(source, ctx.art_cache))
    {
        image
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        render_fallback_poster(game, scale, theme).into_any_element()
    };

    let border_color = if cursor || selected {
        accent.opacity(0.95)
    } else if is_running {
        theme.colors.success.opacity(0.7)
    } else {
        accent.opacity(0.30)
    };
    let lift = if crate::anim::reduce_motion_enabled() {
        0.0
    } else {
        -3.0
    };

    let overlay_visible = selected || cursor;
    let overlay_opacity = if overlay_visible { 1.0 } else { 0.0 };

    let card = div()
        .id(("lib-card", id_key))
        .group("lib-card")
        .relative()
        .w(px(CARD_WIDTH * scale))
        .h(px(POSTER_HEIGHT * scale))
        .overflow_hidden()
        .rounded(px(10.0))
        .border_1()
        .border_color(border_color)
        .when(overlay_visible, |c| c.border_2())
        .bg(if overlay_visible {
            accent.opacity(0.10)
        } else {
            theme.colors.secondary
        })
        .cursor_pointer()
        .hover(move |s| s.border_color(accent).top(px(lift)))
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(theme.colors.muted)
                .child(poster_visual),
        )
        .child(
            div()
                .absolute()
                .top(px(8.0))
                .left(px(8.0))
                .right(px(8.0))
                .flex()
                .items_center()
                .justify_between()
                .opacity(overlay_opacity)
                .when(overlay_visible, |row| row.opacity(1.0))
                .group_hover("lib-card", |s| s.opacity(1.0))
                .child(select_toggle(
                    "lib-grid-sel",
                    id_key,
                    game_id,
                    selected,
                    state_entity,
                    theme,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(pin_button(
                            "lib-grid-pin",
                            id_key,
                            game_id,
                            pinned,
                            state_entity,
                            theme,
                        ))
                        .child(fav_button(
                            "lib-grid-fav",
                            id_key,
                            game_id,
                            details.favorite,
                            state_entity,
                            theme,
                        )),
                ),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .min_h(px(124.0))
                .flex()
                .flex_col()
                .justify_end()
                .gap(px(6.0))
                .pl(px(10.0))
                .pr(px(52.0))
                .pt(px(30.0))
                .pb(px(10.0))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(theme.colors.overlay.opacity(0.0), 0.0),
                    linear_color_stop(theme.colors.overlay.opacity(0.94), 1.0),
                ))
                .opacity(overlay_opacity)
                .when(overlay_visible, |col| col.opacity(1.0))
                .group_hover("lib-card", |s| s.opacity(1.0))
                .child(title_runs(&game.title, highlight, theme, false))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .child(render_cloud_badge(
                                    game.sync.state,
                                    has_conflict,
                                    is_running,
                                    theme,
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.colors.foreground.opacity(0.92))
                                        .child(state_label(game.state)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.0))
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(playtime_text)
                                .child(size_text),
                        ),
                ),
        )
        .child(
            div()
                .absolute()
                .bottom(px(8.0))
                .right(px(8.0))
                .child(action_icon_button(
                    "lib-grid-play",
                    id_key,
                    game_id,
                    &game.title,
                    is_installed,
                    is_running,
                    has_deliverable_source(game),
                    Size::Small,
                    state_entity,
                )),
        );

    with_game_menu(card, game_menu_for(game, state_entity, pinned))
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
