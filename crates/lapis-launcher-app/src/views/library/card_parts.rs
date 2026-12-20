//! Shared card primitives for library poster cards, list rows, banners, and the Home landing.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::widgets::lucide;
use chrono::{DateTime, Utc};
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use gpui_kit::component::{
    Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{
    EffectiveDetails, GameEntity, GameSourceKind, GameState, GameSyncKind, PlaytimeDay,
};
use uuid::Uuid;

use super::banner::BannerConfig;
use super::context_menu::{GameMenu, attach_game_menu};
use super::filter::is_installed_state;
use super::launch_or_stop_game;
use super::search::highlight_runs;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::widgets::LapisIcon;

/// Everything a library card renderer needs beyond the games slice.
pub struct LibraryRenderCtx<'a> {
    pub conflict_ids: &'a HashSet<Uuid>,
    pub media_root: Option<&'a Path>,
    pub state: &'a Entity<LauncherState>,
    pub theme: &'a Theme,
    pub highlights: &'a HashMap<Uuid, Vec<usize>>,
    pub selected: &'a HashSet<Uuid>,
    /// Keyboard cursor game (arrow-key navigation), rendered with a focus ring.
    pub cursor: Option<Uuid>,
    pub pinned: &'a HashSet<Uuid>,
    pub banner: BannerConfig,
    pub playtime_days: &'a [PlaytimeDay],
    pub now: DateTime<Utc>,
}

impl LibraryRenderCtx<'_> {
    /// Highlight indices for `game_id` (empty when no search is active).
    pub fn highlight_for(&self, game_id: Uuid) -> &[usize] {
        self.highlights
            .get(&game_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Whether `game_id` is pinned.
    pub fn is_pinned(&self, game_id: Uuid) -> bool {
        self.pinned.contains(&game_id)
    }

    /// Whether `game_id` is currently selected for bulk actions.
    pub fn is_selected(&self, game_id: &Uuid) -> bool {
        self.selected.contains(game_id)
    }

    /// Whether `game_id` is the keyboard navigation cursor.
    pub fn is_cursor(&self, game_id: &Uuid) -> bool {
        self.cursor.as_ref() == Some(game_id)
    }
}

/// Stable per-game numeric id used for GPUI element ids.
pub(crate) fn game_key(game_id: Uuid) -> u64 {
    let (a, b) = game_id.as_u64_pair();
    a ^ b.rotate_left(17)
}

/// Renders a game title with fuzzy search match fragments highlighted.
pub(crate) fn title_runs(title: &str, indices: &[usize], theme: &Theme, large: bool) -> Div {
    let runs = highlight_runs(title, indices);
    let mut row = div()
        .flex()
        .items_center()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap();
    for (text, matched) in runs {
        let color = if matched {
            theme.colors.primary
        } else {
            theme.colors.foreground
        };
        let mut run = div().flex_shrink_0().font_semibold().text_color(color);
        run = if large { run.text_lg() } else { run.text_sm() };
        row = row.child(run.child(text));
    }
    row
}

fn circle_action_button(
    id: (&'static str, u64),
    active: bool,
    active_color: gpui::Hsla,
    theme: &Theme,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex_shrink_0()
        .w(px(24.0))
        .h(px(24.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(if active {
            active_color.opacity(0.55)
        } else {
            theme.colors.border.opacity(0.7)
        })
        .bg(theme.colors.background.opacity(0.74))
        .cursor_pointer()
        .hover(|s| s.border_color(active_color.opacity(0.8)))
}

/// Clickable favorite star button.
pub(crate) fn fav_button(
    tag: &'static str,
    key: u64,
    game_id: Uuid,
    favorite: bool,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> gpui::Stateful<Div> {
    let entity = state_entity.clone();
    circle_action_button((tag, key), favorite, theme.colors.warning, theme)
        .text_color(if favorite {
            theme.colors.warning
        } else {
            theme.colors.muted_foreground
        })
        .child(if favorite { "\u{2605}" } else { "\u{2606}" })
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            entity.update(cx, |s, cx| s.toggle_favorite(game_id, cx));
        })
}

/// Clickable pin toggle button.
pub(crate) fn pin_button(
    tag: &'static str,
    key: u64,
    game_id: Uuid,
    pinned: bool,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> gpui::Stateful<Div> {
    let entity = state_entity.clone();
    circle_action_button((tag, key), pinned, theme.colors.primary, theme)
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            entity.update(cx, |s, cx| s.toggle_pin(game_id, cx));
        })
        .child(
            (if pinned {
                lucide("icons/pin.svg")
            } else {
                lucide("icons/pin-off.svg")
            })
            .with_size(px(13.0))
            .text_color(if pinned {
                theme.colors.primary
            } else {
                theme.colors.muted_foreground
            }),
        )
}

/// Checkbox-style multi-select toggle shown on every card.
pub(crate) fn select_toggle(
    tag: &'static str,
    key: u64,
    game_id: Uuid,
    selected: bool,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
) -> gpui::Stateful<Div> {
    let entity = state_entity.clone();
    div()
        .id((tag, key))
        .flex_shrink_0()
        .w(px(20.0))
        .h(px(20.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(if selected {
            theme.colors.primary
        } else {
            theme.colors.foreground.opacity(0.35)
        })
        .bg(if selected {
            theme.colors.primary
        } else {
            theme.colors.background.opacity(0.70)
        })
        .cursor_pointer()
        .when(selected, |b| {
            b.child(
                Icon::new(IconName::Check)
                    .with_size(px(13.0))
                    .text_color(theme.colors.background),
            )
        })
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            entity.update(cx, |s, cx| s.toggle_selection(game_id, cx));
        })
}

/// Compact pin marker pill for pinned cards.
pub(crate) fn pin_badge(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(20.0))
        .h(px(20.0))
        .rounded_full()
        .bg(theme.colors.background.opacity(0.74))
        .border_1()
        .border_color(theme.colors.primary.opacity(0.5))
        .child(
            lucide("icons/pin.svg")
                .with_size(px(11.0))
                .text_color(theme.colors.primary),
        )
}

/// Resolves the installed/running flags used by card action buttons.
pub(crate) fn game_flags(game: &GameEntity) -> (bool, bool) {
    (is_installed_state(game.state), game.state.is_running())
}

/// Whether `game` has a deliverable Depot or Server source for installing.
pub(crate) fn has_deliverable_source(game: &GameEntity) -> bool {
    game.sources
        .iter()
        .any(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server))
}

/// Renders a Play/Stop/Install/Open button: launches installed games, opens the Smart Install
/// wizard when a deliverable source exists, or opens details otherwise.
#[allow(clippy::too_many_arguments)]
pub(crate) fn action_button(
    tag: &'static str,
    key: u64,
    game_id: Uuid,
    title: &str,
    is_installed: bool,
    is_running: bool,
    has_source: bool,
    size: Size,
    state_entity: &Entity<LauncherState>,
) -> gpui::Stateful<Div> {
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
    div()
        .id(("lib-act", wrap_key))
        .flex_shrink_0()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            Button::new((tag, key))
                .with_size(size)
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
                .label(if is_running {
                    "Stop"
                } else if is_installed {
                    "Play"
                } else if can_install {
                    "Install"
                } else {
                    "Open"
                })
                .on_click(move |_, _, cx: &mut App| {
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
}

/// Builds the reusable game context menu descriptor for `game`.
pub(crate) fn game_menu_for(
    game: &GameEntity,
    state_entity: &Entity<LauncherState>,
    pinned: bool,
) -> GameMenu {
    let details = EffectiveDetails::of(game);
    GameMenu {
        game_id: game.id,
        title: game.title.clone(),
        state: game.state,
        is_favorite: details.favorite,
        is_hidden: details.hidden,
        pinned,
        install_dir: game.install_dir.clone(),
        has_source: game
            .sources
            .iter()
            .any(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server)),
        state_entity: state_entity.clone(),
    }
}

/// Attaches the shared right-click context menu to a card element.
pub(crate) fn with_game_menu<E>(element: E, menu: GameMenu) -> impl IntoElement
where
    E: InteractiveElement + ParentElement + Styled + IntoElement + 'static,
{
    attach_game_menu(element, menu)
}

/// Cloud sync status badge shown in the top-right of poster/banner art.
pub(crate) fn render_cloud_badge(
    sync_state: GameSyncKind,
    has_conflict: bool,
    is_running: bool,
    theme: &Theme,
) -> impl IntoElement {
    let (icon, color) = if has_conflict {
        (LapisIcon::CloudAlert, theme.colors.warning)
    } else if is_running {
        (LapisIcon::Gamepad, theme.colors.success)
    } else {
        match sync_state {
            GameSyncKind::Conflict => (LapisIcon::CloudAlert, theme.colors.warning),
            GameSyncKind::Syncing | GameSyncKind::Pending => {
                (LapisIcon::CloudSync, theme.colors.primary)
            }
            GameSyncKind::Synced => (LapisIcon::CloudSave, theme.colors.success),
            GameSyncKind::NotSynced => (LapisIcon::CloudSave, theme.colors.muted_foreground),
        }
    };

    div()
        .w(px(24.0))
        .h(px(24.0))
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.45))
        .bg(theme.colors.background.opacity(0.78))
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(icon).with_size(px(13.0)).text_color(color))
}

/// Human-readable game state label.
pub(crate) fn state_label(state: GameState) -> &'static str {
    match state {
        GameState::Running => "Running",
        GameState::Suspended => "Suspended",
        GameState::Installed => "Installed",
        GameState::Staged => "Staged",
        GameState::Queued => "Queued",
        GameState::Transferring => "Downloading",
        GameState::Broken => "Needs repair",
        GameState::Available => "Available",
        GameState::Catalog => "Catalog",
    }
}
