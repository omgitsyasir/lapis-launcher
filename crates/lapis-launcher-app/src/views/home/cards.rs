//! Hero and row cards for the unified Home landing.

use std::collections::HashSet;
use std::path::Path;

use chrono::{DateTime, Utc};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Div, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, hsla, img, linear_color_stop,
    linear_gradient, px,
};
use gpui_kit::component::{Sizable, Size, StyledExt, button::Button, theme::Theme};
use lapis_domain::{EffectiveDetails, GameEntity};
use uuid::Uuid;

use crate::routes::Route;
use crate::state::LauncherState;
use crate::views::library::activity::played_indicator;
use crate::views::library::banner::{BannerArt, resolve_banner_art, resolve_logo_path};
use crate::views::library::card_parts::{
    action_button, fav_button, game_flags, game_key, game_menu_for, has_deliverable_source,
    pin_badge, pin_button, render_cloud_badge, state_label, title_runs, with_game_menu,
};
use crate::views::library::filter::{cover_hue, game_has_conflict, game_monogram};
use crate::widgets::{format_bytes, format_playtime};

/// Shared rendering context for Home cards.
pub struct HomeCtx<'a> {
    pub conflict_ids: &'a HashSet<Uuid>,
    pub media_root: Option<&'a Path>,
    pub state: &'a Entity<LauncherState>,
    pub theme: &'a Theme,
    pub pinned: &'a HashSet<Uuid>,
    pub now: DateTime<Utc>,
}

fn fallback_art(game: &GameEntity, theme: &Theme) -> AnyElement {
    let hue = cover_hue(game.id);
    let c1 = hsla(hue, 0.40, 0.26, 1.0);
    let c2 = hsla((hue + 0.10) % 1.0, 0.44, 0.11, 1.0);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(linear_gradient(
            125.0,
            linear_color_stop(c1, 0.0),
            linear_color_stop(c2, 1.0),
        ))
        .child(
            div()
                .px(px(16.0))
                .py(px(10.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.foreground.opacity(0.2))
                .bg(theme.colors.overlay.opacity(0.25))
                .text_2xl()
                .font_bold()
                .text_color(theme.colors.foreground.opacity(0.92))
                .child(game_monogram(&game.title)),
        )
        .into_any_element()
}

fn art_element(
    game: &GameEntity,
    cover_path: Option<std::path::PathBuf>,
    theme: &Theme,
) -> AnyElement {
    if let Some(path) = cover_path {
        img(path)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        fallback_art(game, theme)
    }
}

fn short_description(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= 210 {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(207).collect();
    out.push('\u{2026}');
    out
}

/// Large featured hero shelf card.
pub fn render_hero(game: &GameEntity, ctx: &HomeCtx<'_>) -> impl IntoElement {
    let theme = ctx.theme;
    let state_entity = ctx.state;
    let details = EffectiveDetails::of(game);
    let game_id = game.id;
    let id_key = game_key(game_id);
    let (is_installed, is_running) = game_flags(game);
    let pinned = ctx.pinned.contains(&game_id);
    let has_conflict = game_has_conflict(game, ctx.conflict_ids);
    let cover_path = resolve_banner_art(game, ctx.media_root, BannerArt::Hero);
    let art = art_element(game, cover_path, theme);
    let nav_entity = state_entity.clone();

    let subtitle = {
        let mut parts: Vec<String> = Vec::new();
        if let Some(dev) = details.developers.first() {
            parts.push(dev.clone());
        }
        parts.extend(details.genres.iter().take(3).cloned());
        parts.join("  \u{2022}  ")
    };
    let description = details
        .description
        .as_deref()
        .or(game.metadata.short_description.as_deref())
        .map(short_description)
        .unwrap_or_default();
    let meta = format!(
        "{}  \u{2022}  {}  \u{2022}  {}",
        state_label(game.state),
        if details.playtime_seconds == 0 {
            "Unplayed".to_string()
        } else {
            format!("Playtime {}", format_playtime(details.playtime_seconds))
        },
        played_indicator(details.last_played, ctx.now),
    );

    let logo_path = resolve_logo_path(game, ctx.media_root);
    let title_el: AnyElement = if let Some(path) = logo_path {
        div()
            .flex()
            .items_center()
            .justify_start()
            .h(px(72.0))
            .max_w(px(460.0))
            .child(
                img(path)
                    .h(px(72.0))
                    .max_w(px(460.0))
                    .object_fit(ObjectFit::Contain),
            )
            .into_any_element()
    } else {
        div()
            .text_3xl()
            .font_bold()
            .text_color(theme.colors.foreground)
            .child(game.title.clone())
            .into_any_element()
    };
    let details_entity = state_entity.clone();
    let card = div()
        .id(("home-hero", id_key))
        .group("home-hero")
        .relative()
        .w_full()
        .h(px(320.0))
        .overflow_hidden()
        .rounded(px(14.0))
        .border_1()
        .border_color(if is_running {
            theme.colors.success.opacity(0.65)
        } else {
            theme.colors.primary.opacity(0.32)
        })
        .bg(theme.colors.secondary)
        .cursor_pointer()
        .hover(|s| {
            s.border_color(theme.colors.primary)
                .top(px(if crate::anim::reduce_motion_enabled() {
                    0.0
                } else {
                    -3.0
                }))
        })
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(div().absolute().top_0().left_0().size_full().child(art))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .bg(linear_gradient(
                    90.0,
                    linear_color_stop(theme.colors.overlay.opacity(0.88), 0.0),
                    linear_color_stop(theme.colors.overlay.opacity(0.0), 0.78),
                )),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .bottom_0()
                .right_0()
                .px(px(24.0))
                .py(px(22.0))
                .flex()
                .flex_col()
                .items_start()
                .justify_end()
                .gap(px(9.0))
                .max_w(px(700.0))
                .child(
                    div()
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(px(5.0))
                        .border_1()
                        .border_color(theme.colors.primary.opacity(0.4))
                        .bg(theme.colors.background.opacity(0.45))
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.colors.primary)
                        .child("FEATURED"),
                )
                .child(title_el)
                .when(!subtitle.is_empty(), |col| {
                    col.child(
                        div()
                            .text_sm()
                            .text_color(theme.colors.foreground.opacity(0.85))
                            .child(subtitle),
                    )
                })
                .when(!description.is_empty(), |col| {
                    col.child(
                        div()
                            .text_sm()
                            .text_color(theme.colors.muted_foreground)
                            .child(description),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(10.0))
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(meta),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(action_button(
                            "home-hero-play",
                            id_key,
                            game_id,
                            &game.title,
                            is_installed,
                            is_running,
                            has_deliverable_source(game),
                            Size::Large,
                            state_entity,
                        ))
                        .child(
                            Button::new(("home-hero-details", id_key))
                                .outline()
                                .with_size(Size::Medium)
                                .label("Details")
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    details_entity.update(cx, |s, cx| {
                                        s.navigate(Route::GameDetail(game_id), cx)
                                    });
                                }),
                        )
                        .child(fav_button(
                            "home-hero-fav",
                            id_key,
                            game_id,
                            details.favorite,
                            state_entity,
                            theme,
                        ))
                        .child(pin_button(
                            "home-hero-pin",
                            id_key,
                            game_id,
                            pinned,
                            state_entity,
                            theme,
                        ))
                        .when(has_conflict, |row| {
                            row.child(render_cloud_badge(
                                game.sync.state,
                                has_conflict,
                                is_running,
                                theme,
                            ))
                        }),
                ),
        );

    with_game_menu(card, game_menu_for(game, state_entity, pinned))
}

/// Compact landscape card used in Home shelf rows.
///
/// `slot` keeps element ids unique when the same game appears in more than one row.
pub fn render_home_card(
    game: &GameEntity,
    ctx: &HomeCtx<'_>,
    note: Option<String>,
    slot: &'static str,
) -> impl IntoElement {
    let theme = ctx.theme;
    let state_entity = ctx.state;
    let details = EffectiveDetails::of(game);
    let game_id = game.id;
    let slot_hash = slot.bytes().fold(0u64, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(u64::from(b))
    });
    let id_key = game_key(game_id) ^ slot_hash.rotate_left(29);
    let (is_installed, is_running) = game_flags(game);
    let pinned = ctx.pinned.contains(&game_id);
    let cover_path = resolve_banner_art(game, ctx.media_root, BannerArt::Header);
    let art = art_element(game, cover_path, theme);
    let nav_entity = state_entity.clone();

    let note_text = note.unwrap_or_else(|| {
        if is_running {
            "Running now".to_string()
        } else if details.playtime_seconds > 0 {
            format!("{} played", format_playtime(details.playtime_seconds))
        } else {
            state_label(game.state).to_string()
        }
    });
    let size_text = game.install_size_bytes.filter(|&b| b > 0).map(format_bytes);
    let sub_text = match (&size_text, details.released_on) {
        (Some(size), Some(date)) => format!(
            "{note_text}  \u{2022}  {size}  \u{2022}  {}",
            date.format("%Y")
        ),
        (Some(size), None) => format!("{note_text}  \u{2022}  {size}"),
        (None, Some(date)) => format!("{note_text}  \u{2022}  {}", date.format("%Y")),
        (None, None) => note_text,
    };

    let card = div()
        .id(("home-card", id_key))
        .group("home-card")
        .w(px(264.0))
        .flex()
        .flex_col()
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
                .bg(theme.colors.accent.opacity(0.65))
        })
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(
            div()
                .relative()
                .w_full()
                .h(px(108.0))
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
                .when(pinned, |tile| {
                    tile.child(
                        div()
                            .absolute()
                            .top(px(8.0))
                            .right(px(8.0))
                            .child(pin_badge(theme)),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .top(px(8.0))
                        .right(px(if pinned { 36.0 } else { 8.0 }))
                        .child(fav_button(
                            "home-card-fav",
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
                .flex()
                .flex_col()
                .gap(px(4.0))
                .px(px(10.0))
                .py(px(8.0))
                .child(title_runs(&game.title, &[], theme, false))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(sub_text),
                        )
                        .child(action_button(
                            "home-card-play",
                            id_key,
                            game_id,
                            &game.title,
                            is_installed,
                            is_running,
                            has_deliverable_source(game),
                            Size::XSmall,
                            state_entity,
                        )),
                ),
        );

    with_game_menu(card, game_menu_for(game, state_entity, pinned))
}

/// Section heading with optional subtitle.
pub fn section_title(title: &'static str, subtitle: &'static str, theme: &Theme) -> Div {
    div()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(8.0))
        .w_full()
        .child(
            div()
                .text_lg()
                .font_semibold()
                .text_color(theme.colors.foreground)
                .child(title),
        )
        .when(!subtitle.is_empty(), |row| {
            row.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(subtitle),
            )
        })
}
