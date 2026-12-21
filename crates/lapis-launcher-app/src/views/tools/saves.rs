//! Cross-game Saves & Snapshots manager view.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, Render, Styled, StyledImage, Subscription, Window, div, img,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable, Size, StyledExt,
    alert::Alert,
    button::{Button, ButtonVariants},
    empty::{Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle},
    list::ListItem,
    scroll::ScrollableElement,
    theme::Theme,
    tree::{Tree, TreeState},
};
use lapis_domain::{GameEntity, SaveLineageEntry};
use lapis_engine::SyncConflictDto;
use uuid::Uuid;

use crate::routes::{Route, SettingsSection};
use crate::runtime::spawn_with_result;
use crate::state::LauncherState;
use crate::views::library::filter::resolve_game_icon_path;
use crate::views::save_tree::{scan_save_tree, to_tree_items};
use crate::widgets::{LapisIcon, format_bytes, format_relative, status_pill};

const MAX_SNAPSHOTS_PER_GAME: usize = 4;

struct GameSaveGroup<'a> {
    game_id: Uuid,
    title: String,
    accent: gpui::Hsla,
    icon: Option<PathBuf>,
    has_conflict: bool,
    conflict_count: usize,
    entries: Vec<&'a SaveLineageEntry>,
}

/// Cross-game Saves & Snapshots manager backed by [`LauncherState`].
pub struct SavesView {
    state: Entity<LauncherState>,
    trees: HashMap<Uuid, Entity<TreeState>>,
    tree_loading: HashSet<Uuid>,
    tree_done: HashSet<Uuid>,
    _subscriptions: Vec<Subscription>,
}

impl SavesView {
    /// Creates a new [`SavesView`] observing shared [`LauncherState`].
    pub fn new(state: Entity<LauncherState>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sub = cx.observe(&state, |this, state_entity, cx| {
            this.ensure_trees(&state_entity, cx);
            cx.notify();
        });
        let mut view = Self {
            state: state.clone(),
            trees: HashMap::new(),
            tree_loading: HashSet::new(),
            tree_done: HashSet::new(),
            _subscriptions: vec![sub],
        };
        view.ensure_trees(&state, cx);
        view
    }

    /// Kicks off a background host-save file scan for each game with snapshots (once per game).
    fn ensure_trees(&mut self, state_entity: &Entity<LauncherState>, cx: &mut Context<Self>) {
        let (targets, data_dir, is_mock) = {
            let state = state_entity.read(cx);
            let media_root = state.backend.media_root();
            let ids: Vec<Uuid> = group_saves_by_game(
                &state.games,
                &state.saves,
                &state.conflicts,
                media_root.as_deref(),
            )
            .into_iter()
            .map(|g| g.game_id)
            .collect();
            let targets: Vec<(Uuid, String, Option<PathBuf>)> = ids
                .into_iter()
                .filter_map(|id| {
                    state
                        .games
                        .iter()
                        .find(|g| g.id == id)
                        .map(|g| (id, g.canonical_id.to_string(), g.install_dir.clone()))
                })
                .collect();
            (targets, state.backend.data_dir(), state.backend.is_mock())
        };
        for (game_id, canonical_id, install_dir) in targets {
            if self.tree_done.contains(&game_id) || self.tree_loading.contains(&game_id) {
                continue;
            }
            self.tree_loading.insert(game_id);
            let data_dir = data_dir.clone();
            let weak = cx.entity().downgrade();
            spawn_with_result(
                cx,
                async move {
                    tokio::task::spawn_blocking(move || {
                        let mut roots = Vec::new();
                        if !is_mock
                            && let Some(app_id) = canonical_id.strip_prefix("steam:")
                            && let Some(snap) = lapis_launcher_core::steam_snapshot::load_or_fetch(
                                data_dir.as_deref(),
                                app_id,
                                false,
                            )
                        {
                            let report = lapis_launcher_core::host_scan::scan_host(
                                &snap.save_rules,
                                install_dir.as_deref(),
                            );
                            roots = report
                                .discovered_saves
                                .into_iter()
                                .map(|d| PathBuf::from(d.resolved_path))
                                .collect();
                        }
                        scan_save_tree(&roots)
                    })
                    .await
                    .unwrap_or_default()
                },
                move |entries, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.tree_loading.remove(&game_id);
                        this.tree_done.insert(game_id);
                        let items = to_tree_items(entries);
                        if items.is_empty() {
                            this.trees.remove(&game_id);
                        } else {
                            let tree = cx.new(|cx| TreeState::new(cx));
                            tree.update(cx, |tree, cx| tree.set_items(items, cx));
                            this.trees.insert(game_id, tree);
                        }
                        cx.notify();
                    });
                },
            );
        }
    }
}

impl Render for SavesView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.state.read(cx);
        let now = Utc::now();
        let media_root = state.backend.media_root();
        let groups = group_saves_by_game(
            &state.games,
            &state.saves,
            &state.conflicts,
            media_root.as_deref(),
        );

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
                let tree = self.trees.get(&group.game_id);
                let scanning = self.tree_loading.contains(&group.game_id);
                list = list.child(render_game_save_card(
                    idx,
                    group,
                    tree,
                    scanning,
                    &self.state,
                    now,
                    &theme,
                ));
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
    media_root: Option<&std::path::Path>,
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
            let game = games.iter().find(|g| g.id == game_id);
            let title = game
                .map(|g| g.title.clone())
                .unwrap_or_else(|| format!("Game {}", &game_id.to_string()[..8]));
            let accent = crate::theme::game_accent_color(&title, game_id.as_u64_pair().1);
            let icon = game.and_then(|g| resolve_game_icon_path(g, media_root));
            let conflict_count = conflict_counts.get(&game_id).copied().unwrap_or(0);
            let has_conflict = conflict_count > 0 || entries.iter().any(|e| e.conflict);
            GameSaveGroup {
                game_id,
                title,
                accent,
                icon,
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
    _theme: &Theme,
) -> Div {
    let nav_state = state.clone();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(
            div().flex_1().min_w(px(240.0)).child(
                Alert::warning(
                    "saves-conflicts-banner",
                    format!(
                        "{conflict_count} unresolved save conflict(s) detected. Choose which device snapshot to keep in Server & Sync."
                    ),
                )
                .banner(),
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
    tree: Option<&Entity<TreeState>>,
    scanning: bool,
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
        rows = rows.child(render_snapshot_row(entry, group.accent, now, theme));
    }

    let accent = group.accent;
    let border_color = if group.has_conflict {
        theme.colors.warning.opacity(0.45)
    } else {
        accent.opacity(0.35)
    };
    let icon_el: AnyElement = match &group.icon {
        Some(path) => img(path.clone())
            .w(px(28.0))
            .h(px(28.0))
            .rounded(px(6.0))
            .object_fit(ObjectFit::Cover)
            .flex_shrink_0()
            .into_any_element(),
        None => div()
            .w(px(28.0))
            .h(px(28.0))
            .rounded(px(6.0))
            .bg(accent.opacity(0.16))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(
                Icon::new(LapisIcon::Gamepad)
                    .with_size(px(15.0))
                    .text_color(accent),
            )
            .into_any_element(),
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
                        .child(icon_el)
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
                                .icon(
                                    Icon::new(LapisIcon::MemoryCard)
                                        .with_size(px(13.0))
                                        .text_color(accent),
                                )
                                .label("Saves & Launch")
                                .on_click(move |_, _, cx| {
                                    nav_state.update(cx, |s, cx| {
                                        s.open_detail_tab(
                                            game_id,
                                            crate::views::detail::DetailTab::SavesLaunch,
                                            cx,
                                        )
                                    });
                                }),
                        ),
                ),
        )
        .when(!group.entries.is_empty(), |card| card.child(rows))
        .child(render_save_tree_section(tree, scanning, accent, theme))
        .into_any_element()
}

fn render_save_tree_section(
    tree: Option<&Entity<TreeState>>,
    scanning: bool,
    accent: gpui::Hsla,
    theme: &Theme,
) -> Div {
    let mut section = div().flex().flex_col().gap(px(6.0)).child(
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(
                Icon::new(LapisIcon::MemoryCard)
                    .with_size(px(13.0))
                    .text_color(accent),
            )
            .child(
                div()
                    .text_xs()
                    .font_medium()
                    .text_color(theme.colors.foreground)
                    .child("Host save files"),
            ),
    );
    if scanning {
        section = section.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Scanning save files…"),
        );
    } else if let Some(tree) = tree {
        let tree_theme = theme.clone();
        section = section.child(
            div()
                .h(px(170.0))
                .w_full()
                .rounded(px(6.0))
                .border_1()
                .border_color(theme.colors.border.opacity(0.6))
                .bg(theme.colors.background.opacity(0.55))
                .child(Tree::new(tree, move |_ix, entry, _, _, _| {
                    let is_dir = entry.is_folder();
                    ListItem::new(entry.item().id.clone())
                        .pl(px((entry.depth() as f32) * 12.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .text_xs()
                                .text_color(if is_dir {
                                    tree_theme.colors.foreground
                                } else {
                                    tree_theme.colors.muted_foreground
                                })
                                .child(
                                    Icon::empty()
                                        .path(if is_dir {
                                            "icons/folder.svg"
                                        } else {
                                            "icons/file-text.svg"
                                        })
                                        .with_size(px(12.0))
                                        .text_color(accent),
                                )
                                .child(entry.item().label.clone()),
                        )
                })),
        );
    } else {
        section = section.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No host save files found at the resolved save paths."),
        );
    }
    section
}

fn render_snapshot_row(
    entry: &SaveLineageEntry,
    accent: gpui::Hsla,
    now: DateTime<Utc>,
    theme: &Theme,
) -> Div {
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
                        .text_color(accent),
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
    div().child(
        Empty::new().border_color(theme.colors.border).child(
            EmptyHeader::new()
                .media(
                    EmptyMedia::new()
                        .with_variant(EmptyMediaVariant::Icon)
                        .child(
                            Icon::new(LapisIcon::MemoryCard)
                                .with_size(px(18.0))
                                .text_color(theme.colors.primary),
                        ),
                )
                .title(EmptyTitle::new().child("No save snapshots recorded yet"))
                .description(EmptyDescription::new().child(
                    "Launch a game or trigger a cloud sync to view snapshots and lineage here.",
                )),
        ),
    )
}
