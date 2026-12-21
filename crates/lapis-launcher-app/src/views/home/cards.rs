//! Hero and row cards for the unified Home landing.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Div, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, WeakEntity, div, hsla, linear_color_stop,
    linear_gradient, px,
};
use gpui_kit::component::{Sizable, Size, StyledExt, button::Button, theme::Theme};
use lapis_domain::{ArtworkKind, EffectiveDetails, GameEntity};
use uuid::Uuid;

use super::HomeView;
use crate::image_cache::CachedImage;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::views::artwork;
use crate::views::library::activity::played_indicator;
use crate::views::library::banner::BannerArt;
use crate::views::library::card_parts::{
    action_button, action_icon_button, fav_button, game_flags, game_key, game_menu_for,
    has_deliverable_source, pin_button, render_cloud_badge, state_label, title_runs,
    with_game_menu,
};
use crate::views::library::filter::{cover_hue, game_has_conflict, game_monogram};
use crate::widgets::{fitting_tags, format_playtime, lucide, tag_pills};

/// Shared rendering context for Home cards.
pub struct HomeCtx<'a> {
    pub conflict_ids: &'a HashSet<Uuid>,
    pub media_root: Option<&'a Path>,
    pub art_cache: &'a HashMap<String, CachedImage>,
    pub state: &'a Entity<LauncherState>,
    pub theme: &'a Theme,
    pub pinned: &'a HashSet<Uuid>,
    pub now: DateTime<Utc>,
    /// Weak handle to the Home view driving the hero carousel.
    pub home: WeakEntity<HomeView>,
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
    source: Option<&artwork::ArtworkSource>,
    ctx: &HomeCtx<'_>,
    theme: &Theme,
    fit: ObjectFit,
) -> AnyElement {
    if let Some(image) = source.and_then(|source| artwork::image(source, ctx.art_cache)) {
        image.size_full().object_fit(fit).into_any_element()
    } else {
        fallback_art(game, theme)
    }
}

fn hero_arrow(id_key: u64, prev: bool, total: usize, ctx: &HomeCtx<'_>) -> AnyElement {
    let theme = ctx.theme;
    let home = ctx.home.clone();
    let icon = if prev {
        "icons/chevron-left.svg"
    } else {
        "icons/chevron-right.svg"
    };
    div()
        .id(("home-hero-arrow", id_key ^ if prev { 0x51 } else { 0xA2 }))
        .w(px(36.0))
        .h(px(36.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(theme.colors.border.opacity(0.55))
        .bg(theme.colors.background.opacity(0.64))
        .opacity(0.0)
        .group_hover("home-hero", |s| s.opacity(1.0))
        .cursor_pointer()
        .hover(|s| {
            s.bg(theme.colors.background.opacity(0.92))
                .border_color(theme.colors.primary.opacity(0.75))
        })
        .active(|s| s.opacity(0.82))
        .child(
            lucide(icon)
                .with_size(px(17.0))
                .text_color(theme.colors.foreground),
        )
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let _ = home.update(cx, |this, cx| {
                this.step_hero(if prev { -1 } else { 1 }, total, cx);
            });
        })
        .into_any_element()
}

/// Compact featured hero: the 616x353 landscape capsule (which already carries the title
/// logo) with carousel controls over it and metadata/actions in a slim footer below.
pub fn render_hero(
    game: &GameEntity,
    ctx: &HomeCtx<'_>,
    index: usize,
    total: usize,
) -> impl IntoElement {
    let theme = ctx.theme;
    let state_entity = ctx.state;
    let details = EffectiveDetails::of(game);
    let game_id = game.id;
    let id_key = game_key(game_id);
    let (is_installed, is_running) = game_flags(game);
    let pinned = ctx.pinned.contains(&game_id);
    let has_conflict = game_has_conflict(game, ctx.conflict_ids);
    // Header is the landscape capsule; Hero and Poster are fallbacks when a game has none.
    let art_source = artwork::resolve(game, ctx.media_root, BannerArt::Header.kinds());
    let has_capsule = artwork::resolve(game, ctx.media_root, &[ArtworkKind::Header]).is_some();
    // Contain keeps the capsule uncropped even while an older, wider header image is still
    // stored (before a metadata refresh swaps in the 616x353 capsule).
    let art = art_element(game, art_source.as_ref(), ctx, theme, ObjectFit::Contain);
    let nav_entity = state_entity.clone();
    let accent = crate::theme::game_accent_color(&game.title, game_id.as_u64_pair().1);

    let subtitle = {
        let mut parts: Vec<String> = Vec::new();
        if let Some(dev) = details.developers.first() {
            parts.push(dev.clone());
        }
        if let Some(date) = details.released_on {
            parts.push(date.format("%Y").to_string());
        }
        parts.join("  \u{2022}  ")
    };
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

    // Only games without a capsule fall back to a logo or plain title in the footer; the
    // capsule's baked-in logo needs no second logo over it.
    let fallback_title: Option<AnyElement> = (!has_capsule).then(|| {
        let logo = artwork::resolve_logo(game, ctx.media_root)
            .as_ref()
            .and_then(|source| artwork::image(source, ctx.art_cache));
        if let Some(logo) = logo {
            div()
                .flex()
                .items_center()
                .h(px(34.0))
                .max_w(px(260.0))
                .child(
                    logo.h(px(34.0))
                        .max_w(px(260.0))
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element()
        } else {
            div()
                .text_lg()
                .font_bold()
                .text_color(theme.colors.foreground)
                .child(game.title.clone())
                .into_any_element()
        }
    });
    let details_entity = state_entity.clone();

    let mut art_area = div()
        .relative()
        .w_full()
        .aspect_ratio(616.0 / 353.0)
        .overflow_hidden()
        .bg(theme.colors.muted)
        .child(div().absolute().top_0().left_0().size_full().child(art));

    let mut card = div()
        .id(("home-hero", id_key))
        .group("home-hero")
        .relative()
        .w_full()
        .max_w(px(616.0))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(14.0))
        .border_1()
        .border_color(if is_running {
            theme.colors.success.opacity(0.7)
        } else {
            accent.opacity(0.55)
        })
        .bg(theme.colors.secondary)
        .cursor_pointer()
        .hover(move |s| {
            s.border_color(accent)
                .top(px(if crate::anim::reduce_motion_enabled() {
                    0.0
                } else {
                    -3.0
                }))
        })
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        });

    if total > 1 {
        let prev = hero_arrow(id_key, true, total, ctx);
        let next = hero_arrow(id_key, false, total, ctx);
        let mut dots = div()
            .flex()
            .items_center()
            .gap(px(5.0))
            .rounded_full()
            .px(px(8.0))
            .py(px(6.0))
            .bg(theme.colors.background.opacity(0.5));
        for i in 0..total {
            let dot_home = ctx.home.clone();
            let dot_active = i == index;
            dots = dots.child(
                div()
                    .id(("home-hero-dot", i as u64))
                    .w(px(if dot_active { 18.0 } else { 6.0 }))
                    .h(px(6.0))
                    .rounded_full()
                    .bg(if dot_active {
                        accent
                    } else {
                        theme.colors.foreground.opacity(0.45)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.bg(accent))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        let _ = dot_home.update(cx, |this, cx| this.select_hero(i, total, cx));
                    }),
            );
        }
        art_area = art_area
            .child(
                div()
                    .absolute()
                    .left(px(10.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(prev),
            )
            .child(
                div()
                    .absolute()
                    .right(px(10.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(next),
            )
            .child(
                div()
                    .absolute()
                    .right(px(14.0))
                    .bottom(px(12.0))
                    .child(dots),
            );
    }

    card = card.child(art_area).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(12.0))
            .w_full()
            .px(px(16.0))
            .py(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .min_w(px(180.0))
                    .flex_1()
                    .when_some(fallback_title, |col, title| col.child(title))
                    .when(!subtitle.is_empty(), |col| {
                        col.child(
                            div()
                                .text_sm()
                                .text_color(theme.colors.foreground.opacity(0.85))
                                .child(subtitle),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(8.0))
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(meta),
                    ),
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
                        Size::Medium,
                        state_entity,
                    ))
                    .child(
                        Button::new(("home-hero-details", id_key))
                            .outline()
                            .with_size(Size::Medium)
                            .icon(lucide("icons/info.svg"))
                            .tooltip("Details")
                            .accessibility_label("Details")
                            .on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                details_entity
                                    .update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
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

/// Landscape capsule card used in Home shelf rows. The capsule is clean at rest; hovering
/// reveals the title, fitting tag pills, and an icon-only play action.
///
/// `slot` keeps element ids unique when the same game appears in more than one row.
pub fn render_home_card(
    game: &GameEntity,
    ctx: &HomeCtx<'_>,
    slot: &'static str,
) -> impl IntoElement {
    let theme = ctx.theme;
    let state_entity = ctx.state;
    let game_id = game.id;
    let slot_hash = slot.bytes().fold(0u64, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(u64::from(b))
    });
    let id_key = game_key(game_id) ^ slot_hash.rotate_left(29);
    let (is_installed, is_running) = game_flags(game);
    let pinned = ctx.pinned.contains(&game_id);
    let art_source = artwork::resolve(game, ctx.media_root, BannerArt::Header.kinds());
    let art = art_element(game, art_source.as_ref(), ctx, theme, ObjectFit::Contain);
    let nav_entity = state_entity.clone();
    let accent = crate::theme::game_accent_color(&game.title, game_id.as_u64_pair().1);
    let tags = fitting_tags(game, 170.0, 3);
    let play_btn = action_icon_button(
        "home-card-play",
        id_key,
        game_id,
        &game.title,
        is_installed,
        is_running,
        has_deliverable_source(game),
        Size::Small,
        state_entity,
    );

    let card = div()
        .id(("home-card", id_key))
        .group("home-card")
        .relative()
        .w(px(264.0))
        .aspect_ratio(616.0 / 353.0)
        .overflow_hidden()
        .rounded(px(10.0))
        .border_1()
        .border_color(if is_running {
            theme.colors.success.opacity(0.7)
        } else {
            accent.opacity(0.4)
        })
        .bg(theme.colors.muted)
        .cursor_pointer()
        .hover(move |s| s.border_color(accent))
        .on_click(move |_, _, cx| {
            nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        })
        .child(div().absolute().inset_0().child(art))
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
                .inset_0()
                .flex()
                .flex_col()
                .justify_end()
                .p(px(10.0))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(theme.colors.overlay.opacity(0.0), 0.2),
                    linear_color_stop(theme.colors.overlay.opacity(0.94), 1.0),
                ))
                .opacity(0.0)
                .group_hover("home-card", |s| s.opacity(1.0))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .justify_between()
                        .gap(px(8.0))
                        .w_full()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .min_w_0()
                                .flex_1()
                                .child(title_runs(&game.title, &[], theme, false))
                                .when(!tags.is_empty(), |col| {
                                    col.child(tag_pills(&tags, accent, theme))
                                }),
                        )
                        .child(play_btn),
                ),
        );

    with_game_menu(card, game_menu_for(game, state_entity, pinned))
}

/// Section heading.
pub fn section_title(title: &'static str, theme: &Theme) -> Div {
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
}
