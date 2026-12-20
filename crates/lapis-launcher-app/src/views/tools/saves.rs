//! Cross-game Saves & Snapshots manager view.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use gpui::{
    AnyElement, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Subscription, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_domain::{GameEntity, SaveLineageEntry};
use lapis_engine::SyncConflictDto;
use uuid::Uuid;

use crate::routes::{Route, SettingsSection};
use crate::state::LauncherState;
use crate::widgets::{LapisIcon, format_bytes, format_relative, status_pill};

const MAX_SNAPSHOTS_PER_GAME: usize = 4;

struct GameSaveGroup<'a> {
    game_id: Uuid,
    title: String,
    has_conflict: bool,
    conflict_count: usize,
    entries: Vec<&'a SaveLineageEntry>,
}

/// Cross-game Saves & Snapshots manager backed by [`LauncherState`].
pub struct SavesView {
    state: Entity<LauncherState>,
    _subscriptions: Vec<Subscription>,
}

impl SavesView {
    /// Creates a new [`SavesView`] observing shared [`LauncherState`].
    pub fn new(state: Entity<LauncherState>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sub = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            state,
            _subscriptions: vec![sub],
        }
    }
}

impl Render for SavesView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.state.read(cx);
        let now = Utc::now();
        let groups = group_saves_by_game(&state.games, &state.saves, &state.conflicts);

        let header = render_header(
            &self.state,
            state.saves.len(),
            groups.len(),
            state.conflicts.len(),
            state.is_syncing,
            &theme,
        );

        let mut body = div()
            .id("tools-saves-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(header);

        if !state.conflicts.is_empty() {
            body = body.child(render_conflicts_banner(
                &self.state,
                state.conflicts.len(),
                &theme,
            ));
        }

        if groups.is_empty() {
            body = body.child(render_empty_saves(&theme));
        } else {
            let mut list = div().flex().flex_col().gap(px(12.0));
            for (idx, group) in groups.iter().enumerate() {
                list = list.child(render_game_save_card(idx, group, &self.state, now, &theme));
            }
            body = body.child(list);
        }

        body
    }
}

fn group_saves_by_game<'a>(
    games: &[GameEntity],
    saves: &'a [SaveLineageEntry],
    conflicts: &[SyncConflictDto],
) -> Vec<GameSaveGroup<'a>> {
    let mut by_game: HashMap<Uuid, Vec<&'a SaveLineageEntry>> = HashMap::new();
    let mut order: Vec<Uuid> = Vec::new();
    for entry in saves {
        if !by_game.contains_key(&entry.game_id) {
            order.push(entry.game_id);
        }
        by_game.entry(entry.game_id).or_default().push(entry);
    }

    let mut conflict_counts: HashMap<Uuid, usize> = HashMap::new();
    for conflict in conflicts {
        if !by_game.contains_key(&conflict.game_id) && !order.contains(&conflict.game_id) {
            order.push(conflict.game_id);
        }
        *conflict_counts.entry(conflict.game_id).or_insert(0) += 1;
    }

    let mut groups: Vec<GameSaveGroup<'a>> = order
        .into_iter()
        .map(|game_id| {
            let mut entries = by_game.remove(&game_id).unwrap_or_default();
            entries.sort_by_key(|a| std::cmp::Reverse(a.saved_at));
            let title = games
                .iter()
                .find(|g| g.id == game_id)
                .map(|g| g.title.clone())
                .unwrap_or_else(|| format!("Game {}", &game_id.to_string()[..8]));
            let conflict_count = conflict_counts.get(&game_id).copied().unwrap_or(0);
            let has_conflict = conflict_count > 0 || entries.iter().any(|e| e.conflict);
            GameSaveGroup {
                game_id,
                title,
                has_conflict,
                conflict_count,
                entries,
            }
        })
        .collect();

    groups.sort_by(|a, b| {
        b.has_conflict
            .cmp(&a.has_conflict)
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    groups
}

fn render_header(
    state: &Entity<LauncherState>,
    total_snapshots: usize,
    game_count: usize,
    conflict_count: usize,
    is_syncing: bool,
    theme: &Theme,
) -> Div {
    let sync_state = state.clone();
    let refresh_state = state.clone();
    let subtitle = format!(
        "{total_snapshots} snapshot(s) across {game_count} game(s) · {conflict_count} open conflict(s)"
    );

    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(subtitle),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("saves-refresh-btn")
                        .outline()
                        .with_size(Size::Small)
                        .label("Refresh")
                        .on_click(move |_, _, cx| {
                            refresh_state.update(cx, |s, cx| {
                                s.refresh_saves(cx);
                                s.refresh_sync(cx);
                            });
                        }),
                )
                .child(
                    Button::new("saves-sync-now-btn")
                        .primary()
                        .with_size(Size::Small)
                        .icon(Icon::new(LapisIcon::CloudSave).with_size(px(14.0)))
                        .label(if is_syncing { "Syncing…" } else { "Sync Now" })
                        .disabled(is_syncing)
                        .on_click(move |_, _, cx| {
                            sync_state.update(cx, |s, cx| s.trigger_sync_now(cx))
                        }),
                ),
        )
}

fn render_conflicts_banner(
    state: &Entity<LauncherState>,
    conflict_count: usize,
    theme: &Theme,
) -> Div {
    let nav_state = state.clone();
    div()
        .p(px(14.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(theme.colors.warning.opacity(0.45))
        .bg(theme.colors.warning.opacity(0.10))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    Icon::new(LapisIcon::CloudAlert)
                        .with_size(px(18.0))
                        .text_color(theme.colors.warning),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .child(format!(
                                    "{conflict_count} unresolved save conflict(s) detected"
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Choose which device snapshot to keep in Server & Sync."),
                        ),
                ),
        )
        .child(
            Button::new("saves-resolve-sync-btn")
                .warning()
                .with_size(Size::Small)
                .icon(Icon::new(LapisIcon::CloudAlert).with_size(px(13.0)))
                .label("Resolve in Sync")
                .on_click(move |_, _, cx| {
                    nav_state.update(cx, |s, cx| {
                        s.navigate(Route::Settings(SettingsSection::ServerSync), cx)
                    });
                }),
        )
}

fn render_game_save_card(
    idx: usize,
    group: &GameSaveGroup<'_>,
    state: &Entity<LauncherState>,
    now: DateTime<Utc>,
    theme: &Theme,
) -> AnyElement {
    let nav_state = state.clone();
    let game_id = group.game_id;
    let total_bytes: u64 = group.entries.iter().filter_map(|e| e.size_bytes).sum();
    let latest_text = group
        .entries
        .first()
        .map(|e| format_relative(e.saved_at, now))
        .unwrap_or_else(|| "Conflict pending".to_string());
    let meta = if total_bytes > 0 {
        format!(
            "{} snapshot(s) · {} · Latest {latest_text}",
            group.entries.len(),
            format_bytes(total_bytes)
        )
    } else {
        format!("{} snapshot(s) · {latest_text}", group.entries.len())
    };

    let mut rows = div().flex().flex_col().gap(px(6.0));
    for entry in group.entries.iter().take(MAX_SNAPSHOTS_PER_GAME) {
        rows = rows.child(render_snapshot_row(entry, now, theme));
    }

    let border_color = if group.has_conflict {
        theme.colors.warning.opacity(0.45)
    } else {
        theme.colors.border
    };
    div()
        .p(px(16.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border_color)
        .bg(theme.colors.muted)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .min_w_0()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .truncate()
                                .child(group.title.clone()),
                        )
                        .when(group.conflict_count > 0, |d| {
                            d.child(status_pill(
                                format!("{} conflict(s)", group.conflict_count),
                                theme.colors.warning,
                            ))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(meta),
                        )
                        .child(
                            Button::new(("saves-open-game", idx))
                                .secondary()
                                .with_size(Size::Small)
                                .icon(Icon::new(LapisIcon::MemoryCard).with_size(px(13.0)))
                                .label("Saves & Launch")
                                .on_click(move |_, _, cx| {
                                    nav_state.update(cx, |s, cx| {
                                        s.navigate(Route::GameDetail(game_id), cx)
                                    });
                                }),
                        ),
                ),
        )
        .when(!group.entries.is_empty(), |card| card.child(rows))
        .into_any_element()
}

fn render_snapshot_row(entry: &SaveLineageEntry, now: DateTime<Utc>, theme: &Theme) -> Div {
    let label = entry
        .label
        .clone()
        .or_else(|| entry.reason.clone())
        .unwrap_or_else(|| entry.save_id.clone());
    let size = entry
        .size_bytes
        .map(format_bytes)
        .unwrap_or_else(|| "—".to_string());
    div()
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(6.0))
        .bg(theme.colors.background.opacity(0.55))
        .border_1()
        .border_color(theme.colors.border.opacity(0.6))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .min_w_0()
                .child(
                    Icon::new(LapisIcon::CloudSave)
                        .with_size(px(13.0))
                        .text_color(theme.colors.primary),
                )
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .truncate()
                        .child(label),
                )
                .when(entry.conflict, |r| {
                    r.child(status_pill("Conflict", theme.colors.warning))
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .flex_shrink_0()
                .child(format!(
                    "{} · {size} · {}",
                    entry.provider,
                    format_relative(entry.saved_at, now)
                )),
        )
}

fn render_empty_saves(theme: &Theme) -> Div {
    div()
        .p(px(28.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            Icon::new(LapisIcon::MemoryCard)
                .with_size(px(28.0))
                .text_color(theme.colors.primary),
        )
        .child(
            div()
                .text_base()
                .font_semibold()
                .text_color(theme.colors.foreground)
                .child("No save snapshots recorded yet"),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child("Launch a game or trigger a cloud sync to view snapshots and lineage here."),
        )
}
