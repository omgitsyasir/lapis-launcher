//! Game Detail View: atmospheric hero, underline tabs, and shared card/icon helpers.

mod achievements;
mod actions;
mod artwork_picker;
mod artwork_tab;
mod dialogs;
mod discord_dialog;
mod discord_override;
mod discord_tab;
mod dlc_panel;
mod edit_page;
mod emulator_tab;
mod hero;
mod inline_edit;
mod launch_actions;
mod media_carousel;
mod media_dlc;
mod media_manager;
mod overview;
mod overview_extra;
mod processor_card;
mod save_tester;
mod saves_launch;
mod scripts_tab;
mod uninstall_dialog;
mod update_flow;
mod version_panel;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::{
    App, AppContext, Context, Div, Entity, Hsla, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, StyledImage, Subscription, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, Size, WindowExt,
    alert::Alert,
    button::{Button, ButtonVariants},
    input::InputState,
    spinner::Spinner,
    tab::{Tab, TabBar},
    tree::TreeState,
};
use lapis_domain::{
    GameEntity, ProcessorSettings, SaveLineageEntry, ScriptHookKind, ScriptsSettings,
};
use lapis_engine::{SaveNodeDto, ScriptReport};
use lapis_launcher_core::{EmulatorStatus, GameDetails, SteamSnapshot, play_info::PlayInfo};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::image_cache::CachedImage;
use crate::state::{LauncherState, Route};
use crate::widgets::LapisIcon;

/// Content tabs on the clean Game Detail page (settings live in the Edit page).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetailTab {
    #[default]
    Overview,
    Achievements,
    MediaDlc,
    Edit,
    SavesLaunch,
}

impl DetailTab {
    pub const ALL: &'static [Self] = &[
        Self::Overview,
        Self::Achievements,
        Self::MediaDlc,
        Self::Edit,
        Self::SavesLaunch,
    ];

    /// Tabs available for a Discover preview game that is not in the library.
    pub const PREVIEW: &'static [Self] = &[Self::Overview, Self::Achievements, Self::MediaDlc];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Achievements => "Achievements",
            Self::MediaDlc => "Media & DLC",
            Self::Edit => "Edit",
            Self::SavesLaunch => "Saves & Launch",
        }
    }
}

/// Filter chip state for the Achievements tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AchFilter {
    #[default]
    All,
    Unlocked,
    Locked,
    Hidden,
}

impl AchFilter {
    pub const ALL: &'static [Self] = &[Self::All, Self::Unlocked, Self::Locked, Self::Hidden];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Unlocked => "Unlocked",
            Self::Locked => "Locked",
            Self::Hidden => "Hidden",
        }
    }
}

/// Full-page detail view for a single game.
pub struct GameDetailView {
    pub state: Entity<LauncherState>,
    pub game_id: Uuid,
    pub active_tab: DetailTab,
    pub edit_tab: edit_page::EditTab,
    pub play_privately: bool,
    pub ach_filter: AchFilter,
    pub details: Option<GameDetails>,
    pub snapshot: Option<SteamSnapshot>,
    pub host_scan: Option<lapis_launcher_core::host_scan::HostScanReport>,
    pub about_expanded: bool,
    pub expanded_snapshots: std::collections::HashSet<String>,
    pub play_info: Option<PlayInfo>,
    pub save_history: Vec<SaveLineageEntry>,
    pub save_nodes: Vec<SaveNodeDto>,
    /// Lazily built file tree for the expanded save snapshot.
    pub save_tree: Entity<TreeState>,
    /// Whether the background host-scan walk is still populating `save_tree`.
    pub save_tree_loading: bool,
    save_tree_gen: u64,
    pub emulator_status: Option<EmulatorStatus>,
    pub emulator_save_dir: Option<lapis_engine::EmulatorSaveDir>,
    pub processor_settings: Option<ProcessorSettings>,
    pub reload_gen: u64,
    /// True when showing a temporary Discover preview game (not in the library).
    pub is_preview: bool,
    pub loading: bool,
    pub load_error: Option<String>,
    pub action_busy: bool,
    pub image_cache: HashMap<String, CachedImage>,
    /// Approximate decoded bytes held by `image_cache` (bounded to keep memory in check).
    image_cache_bytes: usize,
    /// Insertion order of ready images for FIFO eviction when over budget.
    image_cache_order: std::collections::VecDeque<String>,
    pub lightbox_idx: Option<usize>,
    pub lightbox_zoom: f32,
    pub lightbox_pan: (f32, f32),
    pub expanded_news: HashSet<usize>,
    pub ach_search: Entity<InputState>,
    pub ach_zoom: Option<String>,
    pub inline_edit: Option<inline_edit::InlineEditState>,
    pub inline_error: Option<String>,
    pub discord_overrides: Map<String, Value>,
    pub discord_effective: Map<String, Value>,
    pub discord_error: Option<String>,
    pub version_busy: bool,
    pub update_flow: Option<update_flow::UpdateFlowState>,
    pub scripts_settings: Option<ScriptsSettings>,
    pub script_reports: HashMap<ScriptHookKind, Result<ScriptReport, String>>,
    pub script_testing: Option<ScriptHookKind>,
    pub save_tester: save_tester::SaveTesterState,
    discord_editor: Option<Entity<discord_dialog::DiscordOverrideDialog>>,
    _subscriptions: Vec<Subscription>,
}

impl GameDetailView {
    /// Creates a new [`GameDetailView`] and asynchronously loads details, saves, and emulator state.
    pub fn new(
        state: Entity<LauncherState>,
        game_id: Uuid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let sub = cx.observe(&state, move |this, state, cx| {
            // A snapshot created elsewhere (auto-import on add, sync, etc.) refreshes the list.
            let latest = state
                .read(cx)
                .saves
                .iter()
                .find(|entry| entry.game_id == game_id)
                .map(|entry| entry.save_id.clone());
            if let Some(latest) = latest {
                let head = this.save_history.first().map(|entry| entry.save_id.clone());
                if Some(&latest) != head.as_ref() {
                    this.reload_all(cx);
                }
            }
            cx.notify();
        });
        let ach_search = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_placeholder("Search achievements…", window, cx);
            input
        });
        let search_sub = cx.observe(&ach_search, |_, _, cx| cx.notify());
        let is_preview = state
            .read(cx)
            .preview_game
            .as_ref()
            .is_some_and(|g| g.id == game_id);
        let mut view = Self {
            state,
            game_id,
            active_tab: DetailTab::Overview,
            edit_tab: edit_page::EditTab::Details,
            play_privately: false,
            ach_filter: AchFilter::All,
            details: None,
            snapshot: None,
            host_scan: None,
            about_expanded: false,
            expanded_snapshots: std::collections::HashSet::new(),
            play_info: None,
            save_history: Vec::new(),
            save_nodes: Vec::new(),
            save_tree: cx.new(|cx| TreeState::new(cx)),
            save_tree_loading: false,
            save_tree_gen: 0,
            emulator_status: None,
            emulator_save_dir: None,
            processor_settings: None,
            reload_gen: 0,
            is_preview,
            loading: true,
            load_error: None,
            action_busy: false,
            image_cache: HashMap::new(),
            image_cache_bytes: 0,
            image_cache_order: std::collections::VecDeque::new(),
            lightbox_idx: None,
            lightbox_zoom: 1.0,
            lightbox_pan: (0.0, 0.0),
            expanded_news: HashSet::new(),
            ach_search,
            ach_zoom: None,
            inline_edit: None,
            inline_error: None,
            discord_overrides: Map::new(),
            discord_effective: Map::new(),
            discord_error: None,
            version_busy: false,
            update_flow: None,
            scripts_settings: None,
            script_reports: HashMap::new(),
            script_testing: None,
            save_tester: save_tester::SaveTesterState::new(window, cx),
            discord_editor: None,
            _subscriptions: vec![sub, search_sub],
        };
        view.reload_all(cx);
        view
    }

    pub(super) fn open_edit_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            dialogs::EditGameDialog::new(
                state,
                &game,
                move |window, cx| {
                    window.close_dialog(cx);
                    let _ = weak.update(cx, |this, cx| {
                        this.reload_all(cx);
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Edit Game Details")
                .w(px(520.0))
                .child(dlg.clone())
        });
    }

    pub(super) fn open_uninstall_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            uninstall_dialog::UninstallDialog::new(
                state,
                game.id,
                game.title,
                move |window, cx| {
                    window.close_dialog(cx);
                    let _ = weak.update(cx, |_this, cx| cx.notify());
                },
                window,
                cx,
            )
        });
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Uninstall Game")
                .w(px(620.0))
                .child(dlg.clone())
        });
    }

    pub(super) fn open_emu_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(status) = self.emulator_status.clone() else {
            return;
        };
        let state = self.state.clone();
        let game_id = self.game_id;
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            dialogs::EmulatorBindDialog::new(
                state,
                game_id,
                status,
                move |window, cx| {
                    window.close_dialog(cx);
                    let _ = weak.update(cx, |this, cx| {
                        this.reload_all(cx);
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Bind Steam Emulator")
                .w(px(560.0))
                .child(dlg.clone())
        });
    }

    pub fn open_lightbox(&mut self, idx: usize, cx: &mut Context<Self>) {
        self.lightbox_idx = Some(idx);
        self.lightbox_zoom = 1.0;
        self.lightbox_pan = (0.0, 0.0);
        self.load_lightbox_stage(cx);
        cx.notify();
    }

    pub fn close_lightbox(&mut self, cx: &mut Context<Self>) {
        self.lightbox_idx = None;
        self.lightbox_zoom = 1.0;
        self.lightbox_pan = (0.0, 0.0);
        cx.notify();
    }

    pub fn step_lightbox(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(details) = &self.details else {
            return;
        };
        let len = details.trailers.len() + details.screenshots.len();
        if len == 0 {
            return;
        }
        let cur = self.lightbox_idx.unwrap_or(0) as isize;
        self.lightbox_idx = Some((cur + delta).rem_euclid(len as isize) as usize);
        self.lightbox_zoom = 1.0;
        self.lightbox_pan = (0.0, 0.0);
        self.load_lightbox_stage(cx);
        cx.notify();
    }

    pub fn set_lightbox_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.lightbox_zoom = zoom.clamp(1.0, 4.0);
        if self.lightbox_zoom <= 1.0 {
            self.lightbox_pan = (0.0, 0.0);
        } else {
            let (x, y) = self.lightbox_pan;
            self.clamp_lightbox_pan(x, y);
        }
        cx.notify();
    }

    pub fn pan_lightbox(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        let (x, y) = self.lightbox_pan;
        self.clamp_lightbox_pan(x + dx, y + dy);
        cx.notify();
    }

    fn clamp_lightbox_pan(&mut self, x: f32, y: f32) {
        let zoom = self.lightbox_zoom.clamp(1.0, 4.0);
        let max_x = 960.0 * (zoom - 1.0) / 2.0;
        let max_y = 540.0 * (zoom - 1.0) / 2.0;
        self.lightbox_pan = (x.clamp(-max_x, max_x), y.clamp(-max_y, max_y));
    }

    /// Lazily decodes the active lightbox image (full screenshot or trailer poster) into the
    /// disk-backed image cache on demand.
    fn load_lightbox_stage(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.lightbox_idx else {
            return;
        };
        let Some(details) = &self.details else {
            return;
        };
        let items = media_carousel::build_media_items(details);
        if let Some(src) = items.get(idx).and_then(|item| item.full_source()) {
            self.ensure_image(&src, cx);
        }
    }

    /// Switches the active Game Detail tab (no-op for tabs hidden on preview pages).
    pub(crate) fn set_active_tab(&mut self, tab: DetailTab, cx: &mut Context<Self>) {
        if self.is_preview && !DetailTab::PREVIEW.contains(&tab) {
            return;
        }
        self.active_tab = tab;
        cx.notify();
    }

    pub fn open_host_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        crate::runtime::spawn_with_result(
            cx,
            async move { backend.open_dir(path).await },
            move |res, cx| {
                if let Err(err) = res {
                    state.update(cx, |s, cx| {
                        s.push_toast(err.message, crate::state::ToastTone::Warning, cx)
                    });
                }
            },
        );
    }

    pub fn game(&self, cx: &App) -> Option<GameEntity> {
        let state = self.state.read(cx);
        state
            .games
            .iter()
            .find(|g| g.id == self.game_id)
            .cloned()
            .or_else(|| {
                state
                    .preview_game
                    .as_ref()
                    .filter(|g| g.id == self.game_id)
                    .cloned()
            })
    }

    /// Closes transient detail overlays (lightbox, icon zoom, dialogs). Returns true if
    /// anything was closed so callers can stop propagation cleanly.
    pub fn dismiss_overlays(&mut self, cx: &mut Context<Self>) -> bool {
        let mut closed = false;
        if self.lightbox_idx.take().is_some() {
            self.lightbox_zoom = 1.0;
            self.lightbox_pan = (0.0, 0.0);
            closed = true;
        }
        if self.ach_zoom.take().is_some() {
            closed = true;
        }
        if !closed && self.active_tab == DetailTab::Edit {
            self.close_edit_page(cx);
            closed = true;
        }
        if closed {
            cx.notify();
        }
        closed
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tabs = if self.is_preview {
            DetailTab::PREVIEW
        } else {
            DetailTab::ALL
        };
        let active_idx = tabs.iter().position(|t| *t == self.active_tab).unwrap_or(0);
        div()
            .w_full()
            .flex_shrink_0()
            .border_b_1()
            .border_color(theme.colors.border)
            .px(px(28.0))
            .child(
                TabBar::new("detail-tabs")
                    .underline()
                    .selected_index(active_idx)
                    .children(tabs.iter().map(|tab| Tab::new().label(tab.label())))
                    .on_click(cx.listener(move |this, ix: &usize, _, cx| {
                        if let Some(tab) = tabs.get(*ix) {
                            this.active_tab = *tab;
                            cx.notify();
                        }
                    })),
            )
    }
}

impl Render for GameDetailView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(game) = self.game(cx) else {
            let theme = cx.theme();
            let state = self.state.clone();
            return div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .size_full()
                .gap(px(14.0))
                .p(px(32.0))
                .bg(theme.colors.background)
                .child(
                    Icon::new(LapisIcon::Cartridge)
                        .with_size(px(40.0))
                        .text_color(theme.colors.muted_foreground),
                )
                .child(
                    div()
                        .text_xl()
                        .text_color(theme.colors.foreground)
                        .child("Game not found"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.muted_foreground)
                        .child("This title may have been removed from your library."),
                )
                .child(
                    Button::new("detail-back-empty")
                        .primary()
                        .label("Back to Library")
                        .on_click(move |_, _, cx| {
                            state.update(cx, |s, cx| s.navigate(Route::Library, cx));
                        }),
                )
                .into_any_element();
        };

        let game_accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);
        let bg = cx.theme().colors.background;
        let body = if self.loading && self.details.is_none() {
            let theme = cx.theme();
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .p(px(24.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.secondary)
                .child(Spinner::new().with_size(Size::Medium).color(game_accent))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.colors.foreground)
                                .child("Loading game details & artwork…"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Fetching store metadata, achievements, and screenshots."),
                        ),
                )
                .into_any_element()
        } else {
            match self.active_tab {
                DetailTab::Overview => {
                    overview::render_overview(self, &game, cx).into_any_element()
                }
                DetailTab::Achievements => {
                    achievements::render_achievements(self, cx).into_any_element()
                }
                DetailTab::MediaDlc => {
                    media_dlc::render_media_dlc(self, &game, cx).into_any_element()
                }
                DetailTab::SavesLaunch => {
                    saves_launch::render_saves_launch(self, &game, cx).into_any_element()
                }
                DetailTab::Edit => div().into_any_element(),
            }
        };

        let load_error_banner = self.load_error.as_ref().map(|err| {
            div().mx(px(28.0)).mt(px(14.0)).child(
                Alert::warning(
                    "detail-load-error",
                    format!("Some game details could not be loaded: {err}"),
                )
                .with_size(Size::Small),
            )
        });
        let page: gpui::AnyElement = div()
            .flex()
            .flex_col()
            .w_full()
            .child(self.render_tabs(cx))
            .when(self.active_tab == DetailTab::Edit, |page| {
                page.child(edit_page::render_edit_page(
                    self,
                    &game,
                    game_accent,
                    window,
                    cx,
                ))
            })
            .when(self.active_tab != DetailTab::Edit, |page| {
                page.child(div().w_full().p(px(28.0)).child(body))
            })
            .into_any_element();
        let content: gpui::AnyElement = div()
            .flex()
            .flex_col()
            .w_full()
            .when_some(load_error_banner, |col, banner| col.child(banner))
            .child(page)
            .into_any_element();

        let mut root = div().relative().size_full().overflow_hidden().bg(bg).child(
            div()
                .id("game-detail-scroll")
                .flex()
                .flex_col()
                .size_full()
                .overflow_y_scroll()
                .child(hero::render_hero(self, &game, cx))
                .child(content),
        );
        if let Some(src) = self.ach_zoom.clone() {
            root = root.child(render_ach_zoom(self, &src, game_accent, cx));
        }
        if let Some(idx) = self.lightbox_idx
            && let Some(details) = &self.details
        {
            let items = media_carousel::build_media_items(details);
            root = root.child(media_carousel::render_lightbox(
                self,
                &items,
                idx,
                game_accent,
                cx,
            ));
        }
        root.into_any_element()
    }
}

/// Returns `Some(PathBuf)` only when `raw` points to an existing local file on disk.
pub(super) fn local_path_if_exists(raw: Option<&str>) -> Option<PathBuf> {
    let p = PathBuf::from(raw?);
    if p.is_absolute() && p.is_file() {
        Some(p)
    } else {
        None
    }
}

/// Helper for crisp bundled Lucide SVGs served through `gpui-kit::assets::Assets`.
pub(super) fn lucide_icon(path: &'static str, size: f32) -> Icon {
    Icon::empty().path(path).with_size(px(size))
}

/// Shared themed card container used across detail tabs.
pub(super) fn detail_card(bg: Hsla, border: Hsla) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .p(px(18.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border)
        .bg(bg)
}

/// Small rounded status/label pill tinted with `color`.
pub(super) fn status_badge(
    label: &'static str,
    color: Hsla,
    _border: Hsla,
) -> gpui_kit::component::tag::Tag {
    use gpui_kit::component::{Sizable, Size, tag::Tag};
    Tag::custom(color.opacity(0.12), color, color.opacity(0.45))
        .rounded(px(6.0))
        .with_size(Size::XSmall)
        .child(label)
}

/// Full-view overlay that enlarges an achievement icon.
fn render_ach_zoom(
    view: &GameDetailView,
    src: &str,
    accent: Hsla,
    cx: &mut Context<GameDetailView>,
) -> gpui::AnyElement {
    let theme = cx.theme().clone();
    let cached = view.image_cache.get(src);
    let name = view
        .details
        .as_ref()
        .and_then(|d| {
            d.achievements
                .iter()
                .find(|a| a.icon.as_deref() == Some(src) || a.icon_gray.as_deref() == Some(src))
        })
        .map(|a| a.name.clone())
        .unwrap_or_else(|| "Achievement icon".to_owned());
    let img_el: gpui::AnyElement = match cached {
        Some(CachedImage::Ready(r)) => gpui::img(r.clone())
            .w(px(320.0))
            .h(px(320.0))
            .object_fit(gpui::ObjectFit::Contain)
            .into_any_element(),
        _ => div()
            .w(px(320.0))
            .h(px(320.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(LapisIcon::Trophy)
                    .with_size(px(96.0))
                    .text_color(accent),
            )
            .into_any_element(),
    };
    div()
        .id("ach-icon-zoom-backdrop")
        .occlude()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(14.0))
        .bg(gpui::black().opacity(0.9))
        .on_click(cx.listener(|this, _, _, cx| {
            this.ach_zoom = None;
            cx.notify();
        }))
        .child(
            div()
                .id("ach-zoom-card")
                .on_click(|_, _, cx| cx.stop_propagation())
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.0))
                .p(px(24.0))
                .rounded(px(14.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.popover)
                .child(
                    div()
                        .w(px(320.0))
                        .h(px(320.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(img_el),
                )
                .child(
                    div()
                        .text_base()
                        .text_color(theme.colors.foreground)
                        .child(name),
                )
                .child(
                    Button::new("ach-zoom-close")
                        .outline()
                        .small()
                        .label("Close")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.ach_zoom = None;
                            cx.notify();
                        })),
                ),
        )
        .into_any_element()
}
