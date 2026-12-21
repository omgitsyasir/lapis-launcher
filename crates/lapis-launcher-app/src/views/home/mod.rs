//! Unified Steam-style Home landing: hero carousel, continue playing, what's new, top rated.

pub mod cards;

use std::collections::HashSet;
use std::time::Duration;

use chrono::{DateTime, Utc};
use gpui::{
    AnyElement, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window,
    div, px,
};
use gpui_kit::component::{
    ActiveTheme, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use lapis_domain::{EffectiveDetails, GameEntity};
use uuid::Uuid;

use crate::anim;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::widgets::lucide;
use cards::{HomeCtx, render_hero, render_home_card, section_title};

/// Home landing view rendered for [`Route::Home`].
pub struct HomeView {
    state: Entity<LauncherState>,
    hero_index: usize,
    hero_dir: i8,
    hero_total: usize,
    /// Auto-advance ticks to skip after a manual carousel interaction.
    hero_pause_ticks: u8,
    _subscription: Subscription,
}

impl HomeView {
    /// Creates a new Home view observing `state`.
    pub fn new(state: Entity<LauncherState>, cx: &mut Context<Self>) -> Self {
        let subscription = cx.observe(&state, |_, _, cx| cx.notify());
        let view = Self {
            state,
            hero_index: 0,
            hero_dir: 1,
            hero_total: 0,
            hero_pause_ticks: 0,
            _subscription: subscription,
        };
        view.start_auto_advance(cx);
        view
    }

    fn start_auto_advance(&self, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(7)).await;
                let alive = weak.update(cx, |this, cx| {
                    if this.state.read(cx).route != Route::Home || this.hero_total <= 1 {
                        return;
                    }
                    if this.hero_pause_ticks > 0 {
                        this.hero_pause_ticks -= 1;
                        return;
                    }
                    this.hero_index = (this.hero_index + 1) % this.hero_total;
                    this.hero_dir = 1;
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(super) fn step_hero(&mut self, delta: isize, total: usize, cx: &mut Context<Self>) {
        if total == 0 {
            return;
        }
        let cur = self.hero_index % total;
        self.hero_index = (cur as isize + delta).rem_euclid(total as isize) as usize;
        self.hero_dir = if delta >= 0 { 1 } else { -1 };
        self.hero_pause_ticks = 3;
        cx.notify();
    }

    pub(super) fn select_hero(&mut self, index: usize, total: usize, cx: &mut Context<Self>) {
        if total == 0 {
            return;
        }
        let next = index % total;
        let cur = self.hero_index % total;
        if next == cur {
            return;
        }
        self.hero_dir = if next > cur { 1 } else { -1 };
        self.hero_index = next;
        self.hero_pause_ticks = 3;
        cx.notify();
    }
}

fn visible_games(games: &[GameEntity]) -> Vec<&GameEntity> {
    games
        .iter()
        .filter(|game| !EffectiveDetails::of(game).hidden)
        .collect()
}

fn push_unique<'a>(out: &mut Vec<&'a GameEntity>, game: &'a GameEntity) {
    if !out.iter().any(|g| g.id == game.id) {
        out.push(game);
    }
}

fn featured_games<'a>(games: &[&'a GameEntity]) -> Vec<&'a GameEntity> {
    let mut out: Vec<&GameEntity> = Vec::new();
    for game in games.iter().copied() {
        if game.state.is_running() {
            push_unique(&mut out, game);
        }
    }
    let mut installed: Vec<&GameEntity> = games
        .iter()
        .copied()
        .filter(|g| matches!(g.state, lapis_domain::GameState::Installed))
        .collect();
    installed.sort_by(|a, b| {
        EffectiveDetails::of(b)
            .last_played
            .cmp(&EffectiveDetails::of(a).last_played)
            .then_with(|| {
                EffectiveDetails::of(b)
                    .playtime_seconds
                    .cmp(&EffectiveDetails::of(a).playtime_seconds)
            })
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    for game in installed {
        push_unique(&mut out, game);
    }
    let mut favorites: Vec<&GameEntity> = games
        .iter()
        .copied()
        .filter(|g| EffectiveDetails::of(g).favorite)
        .collect();
    favorites.sort_by_key(|g| g.title.to_lowercase());
    for game in favorites {
        push_unique(&mut out, game);
    }
    for game in games.iter().copied() {
        push_unique(&mut out, game);
    }
    out.truncate(10);
    out
}

fn continue_playing<'a>(games: &[&'a GameEntity]) -> Vec<&'a GameEntity> {
    let mut list: Vec<&GameEntity> = games
        .iter()
        .copied()
        .filter(|g| g.state.is_running() || EffectiveDetails::of(g).last_played.is_some())
        .collect();
    list.sort_by(|a, b| {
        let a_running = a.state.is_running();
        let b_running = b.state.is_running();
        b_running
            .cmp(&a_running)
            .then_with(|| {
                EffectiveDetails::of(b)
                    .last_played
                    .cmp(&EffectiveDetails::of(a).last_played)
            })
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    list.truncate(6);
    list
}

fn whats_new<'a>(games: &[&'a GameEntity]) -> Vec<&'a GameEntity> {
    let mut list: Vec<&GameEntity> = games.to_vec();
    list.sort_by(|a, b| {
        b.metadata
            .fetched_on
            .cmp(&a.metadata.fetched_on)
            .then_with(|| b.metadata.released_on.cmp(&a.metadata.released_on))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    list.truncate(6);
    list
}

fn top_rated<'a>(games: &[&'a GameEntity]) -> Vec<&'a GameEntity> {
    let mut list: Vec<&GameEntity> = games
        .iter()
        .copied()
        .filter(|g| crate::views::library::filter::game_rating_score(g).is_some())
        .collect();
    list.sort_by(|a, b| {
        crate::views::library::filter::game_rating_score(b)
            .unwrap_or(0)
            .cmp(&crate::views::library::filter::game_rating_score(a).unwrap_or(0))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    list.truncate(6);
    list
}

fn row_section(
    slot: &'static str,
    title: &'static str,
    subtitle: &'static str,
    games: &[&GameEntity],
    ctx: &HomeCtx<'_>,
) -> AnyElement {
    let theme = ctx.theme;
    let mut row = div().flex().flex_wrap().gap(px(12.0)).w_full();
    for game in games {
        row = row.child(render_home_card(game, ctx, slot));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .w_full()
        .child(section_title(title, subtitle, theme))
        .child(row)
        .into_any_element()
}

impl Render for HomeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (games, conflict_ids, media_root, pinned) = {
            let state = self.state.read(cx);
            let conflict_ids: HashSet<Uuid> = state.conflicts.iter().map(|c| c.game_id).collect();
            (
                state.games.clone(),
                conflict_ids,
                state.backend.media_root(),
                state.pinned_games.clone(),
            )
        };
        let now: DateTime<Utc> = Utc::now();
        let visible = visible_games(&games);

        let library_entity = self.state.clone();
        let discover_entity = self.state.clone();
        let add_entity = self.state.clone();
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(10.0))
            .w_full()
            .child(
                div()
                    .text_2xl()
                    .font_bold()
                    .text_color(theme.colors.foreground)
                    .child("Home"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(
                        Button::new("home-add-game")
                            .outline()
                            .with_size(Size::Small)
                            .icon(lucide("icons/plus.svg"))
                            .label("Add game")
                            .on_click(move |_, _, cx| {
                                add_entity.update(cx, |s, cx| s.open_add_game(cx));
                            }),
                    )
                    .child(
                        Button::new("home-open-library")
                            .primary()
                            .with_size(Size::Small)
                            .icon(lucide("icons/square-library.svg"))
                            .label("Open library")
                            .on_click(move |_, _, cx| {
                                library_entity.update(cx, |s, cx| s.navigate(Route::Library, cx));
                            }),
                    ),
            );

        let mut body = div().flex().flex_col().gap(px(22.0)).w_full().pb(px(24.0));

        if visible.is_empty() {
            let empty_add_entity = self.state.clone();
            let empty = div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.0))
                .w_full()
                .py(px(72.0))
                .rounded(px(12.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.secondary.opacity(0.6))
                .child(
                    div()
                        .text_lg()
                        .font_semibold()
                        .text_color(theme.colors.foreground)
                        .child("Your library is empty"),
                )
                .child(
                    div()
                        .max_w(px(440.0))
                        .text_sm()
                        .text_color(theme.colors.muted_foreground)
                        .child("Add a game from disk, open your Library, or discover titles from connected sources."),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Button::new("home-empty-add")
                                .primary()
                                .with_size(Size::Small)
                                .icon(lucide("icons/plus.svg"))
                                .label("Add game")
                                .on_click(move |_, _, cx| {
                                    empty_add_entity.update(cx, |s, cx| s.open_add_game(cx));
                                }),
                        )
                        .child(
                            Button::new("home-empty-discover")
                                .outline()
                                .with_size(Size::Small)
                                .label("Discover")
                                .on_click(move |_, _, cx| {
                                    discover_entity
                                        .update(cx, |s, cx| s.navigate(Route::Search, cx));
                                }),
                        ),
                );
            body = body.child(empty);
            return div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .p(px(24.0))
                .overflow_y_scrollbar()
                .child(header)
                .child(body);
        }

        let ctx = HomeCtx {
            conflict_ids: &conflict_ids,
            media_root: media_root.as_deref(),
            state: &self.state,
            theme: &theme,
            pinned: &pinned,
            now,
            home: cx.entity().downgrade(),
        };

        let hero_list = featured_games(&visible);
        let hero_total = hero_list.len();
        self.hero_total = hero_total;
        if hero_total > 0 {
            let hero_index = self.hero_index % hero_total;
            let featured = hero_list[hero_index];
            let slide_key = ((hero_index as u64) << 8) | u64::from(self.hero_dir >= 0);
            let from_x = if self.hero_dir >= 0 { 56.0 } else { -56.0 };
            let hero = render_hero(featured, &ctx, hero_index, hero_total).into_any_element();
            body = body.child(anim::slide_in_x(
                ("home-hero-slide", slide_key),
                from_x,
                div().w_full().child(hero),
            ));
        }

        let activity_feed = crate::widgets::activity_feed::render_local_activity_feed(
            &games,
            &theme,
            now,
            5,
            &self.state,
        );
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .w_full()
                .child(section_title(
                    "Now playing",
                    "Local activity from this device (no network/P2P)",
                    &theme,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .w_full()
                        .p(px(12.0))
                        .rounded(px(12.0))
                        .border_1()
                        .border_color(theme.colors.border.opacity(0.8))
                        .bg(theme.colors.secondary.opacity(0.55))
                        .child(activity_feed),
                ),
        );

        let continue_list = continue_playing(&visible);
        if !continue_list.is_empty() {
            body = body.child(row_section(
                "continue",
                "Continue playing",
                "Jump back in",
                &continue_list,
                &ctx,
            ));
        }

        let new_list = whats_new(&visible);
        if !new_list.is_empty() {
            body = body.child(row_section(
                "new",
                "What's new",
                "Recently added or released",
                &new_list,
                &ctx,
            ));
        }

        let rated = top_rated(&visible);
        if !rated.is_empty() {
            body = body.child(row_section(
                "rated",
                "Top rated",
                "By review score",
                &rated,
                &ctx,
            ));
        }

        let pinned_games: Vec<&GameEntity> = visible
            .iter()
            .copied()
            .filter(|g| pinned.contains(&g.id))
            .collect();
        if !pinned_games.is_empty() {
            body = body.child(row_section(
                "pinned",
                "Pinned",
                "Kept close at hand",
                &pinned_games,
                &ctx,
            ));
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(24.0))
            .overflow_y_scrollbar()
            .child(header)
            .child(body)
    }
}
