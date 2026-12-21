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
use crate::image_cache::CachedImage;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::widgets::LapisIcon;

/// Everything a library card renderer needs beyond the games slice.
pub struct LibraryRenderCtx<'a> {
    pub conflict_ids: &'a HashSet<Uuid>,
    pub media_root: Option<&'a Path>,
    /// Decoded artwork for remote artwork URLs (user overrides and store addresses).
    pub art_cache: &'a HashMap<String, CachedImage>,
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

/// Primary action a game card offers for the game's current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GameAction {
    Stop,
    Play,
    Install,
    Open,
}

impl GameAction {
    pub(crate) fn resolve(is_installed: bool, is_running: bool, has_source: bool) -> Self {
        if is_running {
            Self::Stop
        } else if is_installed {
            Self::Play
        } else if has_source {
            Self::Install
        } else {
            Self::Open
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Stop => "Stop",
            Self::Play => "Play",
            Self::Install => "Install",
            Self::Open => "Open details",
        }
    }

    pub(crate) fn icon(self) -> gpui_kit::component::Icon {
        match self {
            Self::Stop => IconName::Square.into(),
            Self::Play => IconName::Play.into(),
            Self::Install => lucide("icons/download.svg"),
            Self::Open => IconName::Info.into(),
        }
    }

    fn style(self, button: Button) -> Button {
        match self {
            Self::Stop => button.danger(),
            Self::Play | Self::Install => button.primary(),
            Self::Open => button.outline(),
        }
    }
}

/// Runs a card's primary action: launch/stop, open the Smart Install wizard, or open details.
pub(crate) fn perform_game_action(
    entity: Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    action: GameAction,
    window: &mut gpui::Window,
    cx: &mut App,
) {
    match action {
        GameAction::Stop | GameAction::Play => {
            launch_or_stop_game(
                entity,
                game_id,
                title,
                action == GameAction::Stop,
                window,
                cx,
            );
        }
        GameAction::Install => {
            entity.update(cx, |s, cx| s.open_install_wizard(game_id, false, cx));
        }
        GameAction::Open => {
            entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
        }
    }
}

fn action_wrap_key(tag: &'static str, key: u64) -> u64 {
    let tag_hash = tag.bytes().fold(0u64, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(u64::from(b))
    });
    key ^ tag_hash.rotate_left(23)
}

/// Per-game accent colour used for Play/Install buttons and card borders (matches Game Detail).
pub(crate) fn game_accent(title: &str, game_id: Uuid) -> gpui::Hsla {
    crate::theme::game_accent_color(title, game_id.as_u64_pair().1)
}

fn accent_metrics(size: Size) -> (f32, f32, f32, f32) {
    // (horizontal padding, vertical padding, icon size, gap)
    match size {
        Size::Large => (16.0, 7.0, 15.0, 7.0),
        Size::Medium => (13.0, 5.5, 14.0, 6.0),
        Size::Small => (10.0, 4.0, 13.0, 5.0),
        Size::XSmall => (8.0, 3.0, 12.0, 4.0),
        _ => (10.0, 4.0, 13.0, 5.0),
    }
}

fn accent_icon_size(size: Size) -> (f32, f32, f32) {
    // (box side, icon size, corner radius)
    match size {
        Size::Large => (36.0, 16.0, 9.0),
        Size::Medium => (32.0, 15.0, 8.0),
        Size::Small => (28.0, 14.0, 7.5),
        Size::XSmall => (24.0, 13.0, 7.0),
        _ => (28.0, 14.0, 7.5),
    }
}

fn accent_fg() -> gpui::Hsla {
    gpui::rgb(0x050811).into()
}

fn apply_label_size(el: gpui::Stateful<Div>, size: Size) -> gpui::Stateful<Div> {
    match size {
        Size::Large | Size::Medium => el.text_sm(),
        _ => el.text_xs(),
    }
}

fn accent_label(
    key: u64,
    action: GameAction,
    accent: gpui::Hsla,
    size: Size,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
) -> gpui::AnyElement {
    let (px_x, py, icon_px, gap) = accent_metrics(size);
    let fg = accent_fg();
    apply_label_size(
        div()
            .id(("lib-accent-btn", key))
            .flex()
            .items_center()
            .gap(px(gap))
            .px(px(px_x))
            .py(px(py))
            .rounded(px(8.0))
            .bg(accent)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .on_click(on_click)
            .child(action.icon().with_size(px(icon_px)).text_color(fg))
            .child(div().text_color(fg).child(action.label())),
        size,
    )
    .into_any_element()
}

fn accent_icon(
    key: u64,
    action: GameAction,
    accent: gpui::Hsla,
    size: Size,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
) -> gpui::AnyElement {
    let (side, icon_px, radius) = accent_icon_size(size);
    let fg = accent_fg();
    let tip: gpui::SharedString = action.label().into();
    div()
        .id(("lib-accent-icon", key))
        .flex()
        .items_center()
        .justify_center()
        .w(px(side))
        .h(px(side))
        .rounded(px(radius))
        .bg(accent)
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .tooltip(move |window, cx| {
            gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
        })
        .on_click(on_click)
        .child(action.icon().with_size(px(icon_px)).text_color(fg))
        .into_any_element()
}

/// Renders a labelled Play/Stop/Install/Open button for rows and card footers.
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
    let action = GameAction::resolve(is_installed, is_running, has_source);
    let wrap_key = action_wrap_key(tag, key);
    let accent = game_accent(title, game_id);
    let on_click = move |_: &gpui::ClickEvent, window: &mut gpui::Window, cx: &mut App| {
        perform_game_action(
            entity.clone(),
            game_id,
            owned_title.clone(),
            action,
            window,
            cx,
        );
    };
    let inner: gpui::AnyElement = if matches!(action, GameAction::Play | GameAction::Install) {
        accent_label(wrap_key, action, accent, size, on_click)
    } else {
        action
            .style(Button::new((tag, key)).with_size(size))
            .icon(action.icon())
            .label(action.label())
            .on_click(on_click)
            .into_any_element()
    };
    div()
        .id(("lib-act", wrap_key))
        .flex_shrink_0()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(inner)
}

/// Renders the same Play/Stop/Install/Open action as an icon-only button with a tooltip, for
/// compact capsule/poster cards where the label is hidden.
#[allow(clippy::too_many_arguments)]
pub(crate) fn action_icon_button(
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
    let action = GameAction::resolve(is_installed, is_running, has_source);
    let wrap_key = action_wrap_key(tag, key);
    let accent = game_accent(title, game_id);
    let on_click = move |_: &gpui::ClickEvent, window: &mut gpui::Window, cx: &mut App| {
        perform_game_action(
            entity.clone(),
            game_id,
            owned_title.clone(),
            action,
            window,
            cx,
        );
    };
    let inner: gpui::AnyElement = if matches!(action, GameAction::Play | GameAction::Install) {
        accent_icon(wrap_key, action, accent, size, on_click)
    } else {
        action
            .style(Button::new((tag, key)).with_size(size))
            .icon(action.icon())
            .tooltip(action.label())
            .accessibility_label(action.label())
            .on_click(on_click)
            .into_any_element()
    };
    div()
        .id(("lib-act-icon", wrap_key))
        .flex_shrink_0()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(inner)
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
        has_source: has_deliverable_source(game),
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
        .w(px(30.0))
        .h(px(30.0))
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.5))
        .bg(theme.colors.background.opacity(0.82))
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(icon).with_size(px(17.0)).text_color(color))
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
