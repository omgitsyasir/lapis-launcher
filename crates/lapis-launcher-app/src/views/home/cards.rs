//! Hero and row cards for the unified Home landing.

use std::collections::HashSet;
use std::path::Path;

use chrono::{DateTime, Utc};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Div, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, WeakEntity, div, hsla, img, linear_color_stop,
    linear_gradient, px,
};
use gpui_kit::component::{
    IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{EffectiveDetails, GameEntity};
use uuid::Uuid;

use super::HomeView;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::views::library::activity::played_indicator;
use crate::views::library::banner::{BannerArt, resolve_banner_art, resolve_logo_path};
use crate::views::library::card_parts::{
    action_button, fav_button, game_flags, game_key, game_menu_for, has_deliverable_source,
    pin_button, render_cloud_badge, state_label, title_runs, with_game_menu,
};
use crate::views::library::filter::{cover_hue, game_has_conflict, game_monogram};
use crate::views::library::launch_or_stop_game;
use crate::widgets::{fitting_tags, format_playtime, lucide, tag_pills};

/// Shared rendering context for Home cards.
pub struct HomeCtx<'a> {
    pub conflict_ids: &'a HashSet<Uuid>,
    pub media_root: Option<&'a Path>,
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

/// Play/Stop/Install/Open icon-only action button for hover-overlay cards.
#[allow(clippy::too_many_arguments)]
fn action_icon_button(
    tag: &'static str,
    key: u64,
    game_id: Uuid,
    title: &str,
    is_installed: bool,
    is_running: bool,
    has_source: bool,
    state_entity: &Entity<LauncherState>,
) -> AnyElement {
    let entity = state_entity.clone();
    let owned_title = title.to_string();
    let can_install = !is_installed && !is_running && has_source;
    let tag_hash = tag.bytes().fold(0u64, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(u64::from(b))
    });
    let wrap_key = key ^ tag_hash.rotate_left(23);
    let icon: gpui_kit::component::Icon = if is_running {
        IconName::Square.into()
    } else if can_install {
        lucide("icons/download.svg")
    } else {
        IconName::Play.into()
    };
    let tip = if is_running {
        "Stop"
    } else if is_installed {
        "Play"
    } else if can_install {
        "Install"
    } else {
        "Open"
    };
    div()
        .id(("home-act", wrap_key))
        .flex_shrink_0()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            Button::new((tag, key))
                .with_size(Size::Small)
                .map(|btn| {
                    if is_running {
                        btn.danger()
                    } else if is_installed || can_install {
                        btn.primary()
                    } else {
                        btn.outline()
                    }
                })
                .icon(icon)
                .tooltip(tip)
                .on_click(move |_, _, cx| {
                    if is_installed {
                        launch_or_stop_game(
                            entity.clone(),
                            game_id,
                            owned_title.clone(),
                            is_running,
                            cx,
                        );
                    } else if can_install {
                        entity.update(cx, |s, cx| s.open_install_wizard(game_id, false, cx));
                    } else {
                        entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
                    }
                }),
        )
        .into_any_element()
}

/// Large featured hero shelf card with carousel controls.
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
    let cover_path = resolve_banner_art(game, ctx.media_root, BannerArt::Hero);
    let art = art_element(game, cover_path, theme);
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
    let tags = fitting_tags(game, 380.0, 3);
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
            .h(px(68.0))
            .max_w(px(460.0))
            .child(
                img(path)
                    .h(px(68.0))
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

    let mut card = div()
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
                    linear_color_stop(theme.colors.overlay.opacity(0.9), 0.0),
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
                .py(px(20.0))
                .flex()
                .flex_col()
                .items_start()
                .justify_end()
                .gap(px(8.0))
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
                .when(!tags.is_empty(), |col| {
                    col.child(tag_pills(&tags, accent, theme))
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
                        theme.colors.primary
                    } else {
                        theme.colors.foreground.opacity(0.45)
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.colors.primary))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        let _ = dot_home.update(cx, |this, cx| this.select_hero(i, total, cx));
                    }),
            );
        }
        card = card
            .child(div().absolute().left(px(12.0)).top(px(142.0)).child(prev))
            .child(div().absolute().right(px(12.0)).top(px(142.0)).child(next))
            .child(
                div()
                    .absolute()
                    .right(px(20.0))
                    .bottom(px(18.0))
                    .child(dots),
            );
    }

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
    let cover_path = resolve_banner_art(game, ctx.media_root, BannerArt::Header);
    let art = art_element(game, cover_path, theme);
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
        state_entity,
    );

    let card = div()
        .id(("home-card", id_key))
        .group("home-card")
        .relative()
        .w(px(264.0))
        .h(px(148.0))
        .overflow_hidden()
        .rounded(px(10.0))
        .border_1()
        .border_color(if is_running {
            theme.colors.success.opacity(0.65)
        } else {
            theme.colors.border
        })
        .bg(theme.colors.muted)
        .cursor_pointer()
        .hover(|s| s.border_color(theme.colors.primary))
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
