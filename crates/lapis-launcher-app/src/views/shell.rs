//! Main 3-zone Lapis Launcher shell: collapsible left rail, top bar, viewport, drawer, toasts.

use gpui::{
    AppContext, Context, Div, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window,
    WindowControlArea, WindowVisibility, div, linear_color_stop, linear_gradient,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, WindowExt,
    alert::Alert,
    badge::Badge,
    button::{Button, ButtonVariants},
    command::CommandState,
    hover_card::HoverCard,
    kbd::Kbd,
    list::ListState,
    notification::{Notification, NotificationType},
    skeleton::Skeleton,
};

use uuid::Uuid;

use crate::anim;
use crate::i18n;
use crate::routes::LogEntry;
use crate::sidebar::SidebarKey;
use crate::state::{DrawerTab, LauncherState, Route, SettingsSection, ToastTone};
use crate::views::add_game::AddGameView;
use crate::views::command_palette::render_command_palette;
use crate::views::detail::GameDetailView;
use crate::views::drawer::{LogsDelegate, render_drawer};
use crate::views::home::HomeView;
use crate::views::install_wizard::{InstallWizardRequest, InstallWizardView};
use crate::views::library::LibraryView;
use crate::views::onboarding::render_onboarding;
use crate::views::search::SearchView;
use crate::views::settings::SettingsView;
use crate::views::toast_center::render_toast_center;
use crate::views::tools::{ExtensionsView, SavesView, StatsView};
use crate::views::update_modal::render_update_modal;
use crate::widgets::{LapisIcon, SyncBadgeTone, brand_gem, count_pill, format_relative};

gpui_kit::actions!(
    lapis,
    [
        OpenCommandPalette,
        CloseOverlay,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        FocusLibrarySearch,
        NavUp,
        NavDown,
        NavLeft,
        NavRight,
        OpenSelected,
        TogglePlaySelected,
        ToggleFavoriteSelected,
        ToggleKiosk,
        GoHome,
        GoLibrary,
        OpenSettings
    ]
);

/// Root application view hosting the shell chrome and active route viewport.
pub struct ShellView {
    pub state: Entity<LauncherState>,
    palette_state: Entity<CommandState>,
    // Views are created lazily on first visit to keep startup light (#61).
    home_view: Option<Entity<HomeView>>,
    library_view: Option<Entity<LibraryView>>,
    installed_view: Option<Entity<LibraryView>>,
    search_view: Option<Entity<SearchView>>,
    saves_view: Option<Entity<SavesView>>,
    stats_view: Option<Entity<StatsView>>,
    extensions_view: Option<Entity<ExtensionsView>>,
    settings_view: Option<Entity<SettingsView>>,
    detail_view: Option<(Uuid, Entity<GameDetailView>)>,
    /// Last game whose detail view was on screen, so re-entering the same game refreshes data.
    last_detail_game: Option<Uuid>,
    add_game_view: Option<Entity<AddGameView>>,
    install_wizard_view: Option<(InstallWizardRequest, Entity<InstallWizardView>)>,
    focus_handle: FocusHandle,
    last_focused_route: Option<Route>,
    /// Toast ids already forwarded to the gpui-kit notification layer.
    notified_toasts: std::collections::HashSet<u64>,
    logs_list: Entity<ListState<LogsDelegate>>,
    logs_list_sig: u64,
    /// Preferred width of the Activity drawer in logical pixels (drag-resizable).
    drawer_width: f32,
    _subscriptions: Vec<Subscription>,
}

/// Drag payload for the Activity drawer's left-edge resize handle.
#[derive(Clone, Copy)]
struct DrawerResize;

/// Zero-size drag ghost rendered while resizing the Activity drawer.
struct DrawerResizeGhost;

impl Render for DrawerResizeGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

const DRAWER_MIN_WIDTH: f32 = 280.0;
const DRAWER_MAX_WIDTH: f32 = 560.0;
const DRAWER_DEFAULT_WIDTH: f32 = 340.0;

impl ShellView {
    /// Builds the shell view, wires state observation and command palette input events.
    pub fn new(state: Entity<LauncherState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let palette_state = cx.new(|cx| CommandState::new(window, cx));
        let logs_list = cx.new(|cx| ListState::new(LogsDelegate::default(), window, cx));
        let state_sub = cx.observe(&state, |_, _, cx| cx.notify());
        let visibility_sub =
            cx.observe_window_visibility(window, |this, visibility, _window, cx| {
                let visible = visibility == WindowVisibility::Visible;
                this.state.update(cx, |s, cx| {
                    if visible {
                        s.leave_background(cx);
                    }
                    s.set_launcher_visible(visible, cx);
                });
            });
        state.update(cx, |s, cx| s.set_launcher_visible(true, cx));
        // Close-to-background: intercept the close request while enabled and minimize instead.
        // (There is no tray icon without unsafe Win32/native dependencies; restore from taskbar.)
        let close_state = state.clone();
        window.on_window_should_close(cx, move |window, cx| {
            let intercept = close_state.read(cx).close_to_tray;
            if intercept {
                close_state.update(cx, |s, cx| s.enter_background(cx));
                window.minimize_window();
                false
            } else {
                true
            }
        });

        Self {
            state,
            palette_state,
            home_view: None,
            library_view: None,
            installed_view: None,
            search_view: None,
            saves_view: None,
            stats_view: None,
            extensions_view: None,
            settings_view: None,
            detail_view: None,
            last_detail_game: None,
            add_game_view: None,
            install_wizard_view: None,
            focus_handle: cx.focus_handle(),
            last_focused_route: None,
            notified_toasts: std::collections::HashSet::new(),
            logs_list,
            logs_list_sig: u64::MAX,
            drawer_width: DRAWER_DEFAULT_WIDTH,
            _subscriptions: vec![state_sub, visibility_sub],
        }
    }

    fn ensure_home(&mut self, cx: &mut Context<Self>) -> Entity<HomeView> {
        if let Some(view) = self.home_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| HomeView::new(state, cx));
        self.home_view = Some(view.clone());
        view
    }

    fn ensure_library(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<LibraryView> {
        if let Some(view) = self.library_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| LibraryView::new(state, false, window, cx));
        self.library_view = Some(view.clone());
        view
    }

    fn ensure_installed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<LibraryView> {
        if let Some(view) = self.installed_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| LibraryView::new(state, true, window, cx));
        self.installed_view = Some(view.clone());
        view
    }

    fn ensure_search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<SearchView> {
        if let Some(view) = self.search_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| SearchView::new(state, window, cx));
        self.search_view = Some(view.clone());
        view
    }

    fn ensure_saves(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<SavesView> {
        if let Some(view) = self.saves_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| SavesView::new(state, window, cx));
        self.saves_view = Some(view.clone());
        view
    }

    fn ensure_stats(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<StatsView> {
        if let Some(view) = self.stats_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| StatsView::new(state, window, cx));
        self.stats_view = Some(view.clone());
        view
    }

    fn ensure_extensions(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<ExtensionsView> {
        if let Some(view) = self.extensions_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| ExtensionsView::new(state, window, cx));
        self.extensions_view = Some(view.clone());
        view
    }

    fn ensure_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<SettingsView> {
        if let Some(view) = self.settings_view.clone() {
            return view;
        }
        let state = self.state.clone();
        let view = cx.new(|cx| SettingsView::new(state, window, cx));
        self.settings_view = Some(view.clone());
        view
    }

    fn on_toggle_kiosk(&mut self, _: &ToggleKiosk, _window: &mut Window, cx: &mut Context<Self>) {
        let next = !self.state.read(cx).kiosk_mode;
        self.state.update(cx, |s, cx| s.set_kiosk_mode(next, cx));
    }

    fn on_go_home(&mut self, _: &GoHome, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |s, cx| s.navigate(Route::Home, cx));
    }

    fn on_go_library(&mut self, _: &GoLibrary, _: &mut Window, cx: &mut Context<Self>) {
        self.state
            .update(cx, |s, cx| s.navigate(Route::Library, cx));
    }

    fn on_open_settings(&mut self, _: &OpenSettings, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |s, cx| {
            s.navigate(Route::Settings(SettingsSection::General), cx)
        });
    }

    fn on_open_palette(
        &mut self,
        _: &OpenCommandPalette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.state.read(cx).onboarding_complete || self.state.read(cx).onboarding_open {
            return;
        }
        self.palette_state.update(cx, |state, cx| {
            state.set_query("", window, cx);
            state.focus(window, cx);
        });
        self.state.update(cx, |s, cx| s.open_command_palette(cx));
    }

    fn on_focus_library_search(
        &mut self,
        _: &FocusLibrarySearch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let route = self.state.read(cx).route;
        match route {
            Route::Installed => {
                let view = self.ensure_installed(window, cx);
                view.update(cx, |view, cx| view.focus_search(window, cx));
            }
            Route::Library => {
                let view = self.ensure_library(window, cx);
                view.update(cx, |view, cx| view.focus_search(window, cx));
            }
            _ => {
                self.state
                    .update(cx, |s, cx| s.navigate(Route::Library, cx));
                let view = self.ensure_library(window, cx);
                view.update(cx, |view, cx| view.focus_search(window, cx));
            }
        }
    }

    fn on_close_overlay(&mut self, _: &CloseOverlay, window: &mut Window, cx: &mut Context<Self>) {
        if window.has_active_dialog(cx) {
            window.close_dialog(cx);
        }
        let detail = self.detail_view.as_ref().map(|(_, view)| view.clone());
        if let Some(view) = detail {
            view.update(cx, |view, cx| {
                view.dismiss_overlays(cx);
            });
        }
        self.state.update(cx, |s, cx| {
            s.close_command_palette(cx);
            s.close_add_game(cx);
            s.close_install_wizard(cx);
            s.close_toast_center(cx);
            s.close_update_modal(cx);
            if s.onboarding_open || !s.onboarding_complete {
                s.close_onboarding_overlay(cx);
            }
        });
        self.add_game_view = None;
        self.install_wizard_view = None;
    }

    fn on_zoom_in(&mut self, _: &ZoomIn, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.state.read(cx).ui_scale + 0.05;
        self.state.update(cx, |s, cx| s.set_ui_scale(next, cx));
        let rem = self.state.read(cx).rem_size();
        window.set_rem_size(px(rem));
    }

    fn on_zoom_out(&mut self, _: &ZoomOut, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.state.read(cx).ui_scale - 0.05;
        self.state.update(cx, |s, cx| s.set_ui_scale(next, cx));
        let rem = self.state.read(cx).rem_size();
        window.set_rem_size(px(rem));
    }

    fn on_zoom_reset(&mut self, _: &ZoomReset, window: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |s, cx| {
            s.set_ui_scale(crate::prefs::UI_SCALE_DEFAULT, cx)
        });
        let rem = self.state.read(cx).rem_size();
        window.set_rem_size(px(rem));
    }

    fn render_offline_banner(&self, cx: &mut Context<Self>) -> Option<Div> {
        let st = self.state.read(cx);
        let disconnected = st
            .engine_status
            .as_ref()
            .is_some_and(|status| !status.connected);
        let message = st.network_error.clone().or_else(|| {
            disconnected.then(|| {
                "Engine disconnected — showing cached metadata where available.".to_owned()
            })
        })?;
        let freshness = st.games_loaded_at.map(|at| {
            format!(
                "Cached library from {}",
                format_relative(at, chrono::Utc::now())
            )
        });
        let retry = self.state.clone();
        let alert_message = match freshness {
            Some(text) => format!("{message}  \u{2022}  {text}"),
            None => message,
        };
        let banner = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.0))
            .pr(px(14.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Alert::warning("offline-banner", alert_message).banner()),
            )
            .child(
                Button::new("offline-retry")
                    .outline()
                    .with_size(Size::XSmall)
                    .label("Retry")
                    .on_click(move |_, _, cx| {
                        retry.update(cx, |s, cx| {
                            s.network_error = None;
                            s.refresh_all(cx);
                            s.push_toast("Retrying refresh.", ToastTone::Info, cx);
                        });
                    }),
            );
        Some(banner)
    }

    fn render_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.state.read(cx);
        let collapsed = state.sidebar_collapsed;
        let current = state.route;
        let installed = state.installed_game_count();
        let conflicts = state.conflict_count();
        let total_games = state.games.len();
        let tone = state.sync_tone();
        let sync_label = if state.is_syncing {
            i18n::tr("topbar.syncing")
        } else if conflicts > 0 {
            "Conflicts"
        } else if tone == SyncBadgeTone::Ok {
            "Synced"
        } else {
            "Offline"
        };

        let scale = state.ui_scale;
        let ambient = state.ambient_background;
        let entries = state.sidebar_entries();
        // Fixed geometry in both collapsed and expanded states so icons stay put while only
        // the sidebar border and labels slide in/out.
        let row_h = 36.0 * scale;
        let row_gap = 4.0 * scale;
        let icon_slot = 32.0 * scale;
        let icon_size = 16.0 * scale;
        let pad = 8.0 * scale;

        let target_width = px(if collapsed {
            48.0 * scale
        } else {
            220.0 * scale
        });
        let sidebar_width = if state.reduce_motion {
            target_width
        } else {
            gpui_kit::base::motion::transition(
                "sidebar-width",
                target_width,
                gpui_kit::base::motion::Transition::new(std::time::Duration::from_millis(280)),
                window,
                cx,
            )
        };

        let sync_icon = match tone {
            SyncBadgeTone::Ok => LapisIcon::CloudSave,
            SyncBadgeTone::Syncing => LapisIcon::CloudSync,
            SyncBadgeTone::Warning | SyncBadgeTone::Danger => LapisIcon::CloudAlert,
            SyncBadgeTone::Offline => LapisIcon::ServerNode,
        };

        let visible: Vec<_> = entries.into_iter().filter(|e| e.visible).collect();
        let active_idx = visible.iter().position(|e| e.key.route() == current);
        let target_y = active_idx.unwrap_or(0) as f32 * (row_h + row_gap);
        let highlight_y = anim::slide_to("sidebar-nav-highlight-y", target_y, 220, window, cx);

        let mut nav_col = div().relative().flex().flex_col().gap(px(row_gap)).w_full();
        if active_idx.is_some() {
            nav_col = nav_col.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(highlight_y))
                    .h(px(row_h))
                    .rounded(px(8.0 * scale))
                    .bg(theme.colors.sidebar_accent),
            );
        }
        for entry in &visible {
            let key = entry.key;
            let route = key.route();
            let active = current == route;
            let icon_color = if active {
                theme.colors.primary
            } else {
                theme.colors.muted_foreground
            };
            let fg = if active {
                theme.colors.foreground
            } else {
                theme.colors.muted_foreground
            };
            let badge = match key {
                SidebarKey::Library => Some((total_games, theme.colors.muted_foreground)),
                SidebarKey::Installed => Some((installed, theme.colors.primary)),
                SidebarKey::Saves => Some((conflicts, theme.colors.warning)),
                _ => None,
            };
            let label = i18n::tr(key.label_key()).to_owned();
            let tip = label.clone();
            let mut row = div()
                .id(ElementId::from(("nav", key as usize)))
                .relative()
                .w_full()
                .h(px(row_h))
                .flex()
                .items_center()
                .gap(px(10.0 * scale))
                .rounded(px(8.0 * scale))
                .cursor_pointer()
                .hover(|s| s.bg(theme.colors.sidebar_accent.opacity(0.45)))
                .active(|s| s.opacity(0.85))
                .tooltip(move |window, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
                })
                .child(
                    div()
                        .w(px(icon_slot))
                        .h_full()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Icon::new(key.icon())
                                .with_size(px(icon_size))
                                .text_color(icon_color),
                        ),
                );
            if !collapsed {
                row = row
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .text_sm()
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_color(fg)
                            .child(label),
                    )
                    .children(
                        badge
                            .filter(|(c, _)| *c > 0)
                            .map(|(c, col)| count_pill(c, col, active)),
                    );
            }
            let nav_state = self.state.clone();
            nav_col = nav_col.child(row.on_click(move |_, _, cx| {
                nav_state.update(cx, |s, cx| s.navigate(route, cx));
            }));
        }

        let settings_active = matches!(current, Route::Settings(_));
        let settings_icon_color = if settings_active {
            theme.colors.primary
        } else {
            theme.colors.muted_foreground
        };
        let settings_fg = if settings_active {
            theme.colors.foreground
        } else {
            theme.colors.muted_foreground
        };
        let sync_color = tone.color(&theme);
        let sync_nav_entity = self.state.clone();
        let settings_entity = self.state.clone();
        let sync_tip = "Sync now".to_string();
        let settings_label = i18n::tr("nav.settings");
        let add_entity = self.state.clone();
        let add_tip = "Add game".to_string();
        let mut add_row = div()
            .id("sidebar-add-game")
            .w_full()
            .h(px(row_h))
            .flex()
            .items_center()
            .gap(px(10.0 * scale))
            .rounded(px(8.0 * scale))
            .cursor_pointer()
            .hover(|s| s.bg(theme.colors.sidebar_accent.opacity(0.45)))
            .active(|s| s.opacity(0.85))
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(add_tip.clone()).build(window, cx)
            })
            .on_click(move |_, _, cx| {
                add_entity.update(cx, |s, cx| s.open_add_game(cx));
            })
            .child(
                div()
                    .w(px(icon_slot))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Plus)
                            .with_size(px(icon_size))
                            .text_color(theme.colors.muted_foreground),
                    ),
            );
        if !collapsed {
            add_row = add_row.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(theme.colors.muted_foreground)
                    .child("Add game"),
            );
        }

        div()
            .w(sidebar_width)
            .h_full()
            .flex_shrink_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .justify_between()
            .border_r_1()
            .border_color(theme.colors.sidebar_border)
            .bg(if ambient {
                theme.colors.sidebar.opacity(0.78)
            } else {
                theme.colors.sidebar
            })
            .p(px(pad))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0 * scale))
                    .w_full()
                    .child(nav_col)
                    .child(
                        div()
                            .h(px(1.0))
                            .w_full()
                            .bg(theme.colors.sidebar_border.opacity(0.6)),
                    )
                    .child(add_row),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(row_gap))
                    .w_full()
                    .pt(px(10.0 * scale))
                    .border_t_1()
                    .border_color(theme.colors.sidebar_border.opacity(0.6))
                    .child(
                        div()
                            .id("sidebar-sync-btn")
                            .group("sidebar-sync")
                            .w_full()
                            .h(px(row_h))
                            .flex()
                            .items_center()
                            .gap(px(10.0 * scale))
                            .rounded(px(8.0 * scale))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.colors.sidebar_accent.opacity(0.45)))
                            .active(|s| s.opacity(0.85))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(sync_tip.clone())
                                    .build(window, cx)
                            })
                            .on_click(move |_, _, cx| {
                                sync_nav_entity.update(cx, |s, cx| s.trigger_sync_now(cx));
                            })
                            .child(
                                div()
                                    .relative()
                                    .w(px(icon_slot))
                                    .h_full()
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .group_hover("sidebar-sync", |s| s.opacity(0.0))
                                            .child(
                                                Icon::new(sync_icon)
                                                    .with_size(px(icon_size))
                                                    .text_color(sync_color),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .opacity(0.0)
                                            .group_hover("sidebar-sync", |s| s.opacity(1.0))
                                            .child(
                                                Icon::new(LapisIcon::CloudSync)
                                                    .with_size(px(icon_size))
                                                    .text_color(theme.colors.primary),
                                            ),
                                    ),
                            )
                            .when(!collapsed, |row| {
                                row.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .text_sm()
                                        .text_color(sync_color)
                                        .child(sync_label),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("nav-settings")
                            .relative()
                            .w_full()
                            .h(px(row_h))
                            .flex()
                            .items_center()
                            .gap(px(10.0 * scale))
                            .rounded(px(8.0 * scale))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.colors.sidebar_accent.opacity(0.45)))
                            .active(|s| s.opacity(0.85))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(settings_label)
                                    .build(window, cx)
                            })
                            .on_click(move |_, _, cx| {
                                settings_entity.update(cx, |s, cx| {
                                    s.navigate(Route::Settings(SettingsSection::Appearance), cx)
                                });
                            })
                            .when(settings_active, |row| {
                                row.child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .top_0()
                                        .bottom_0()
                                        .rounded(px(8.0 * scale))
                                        .bg(theme.colors.sidebar_accent),
                                )
                            })
                            .child(
                                div()
                                    .relative()
                                    .w(px(icon_slot))
                                    .h_full()
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        Icon::new(IconName::Settings)
                                            .with_size(px(icon_size))
                                            .text_color(settings_icon_color),
                                    ),
                            )
                            .when(!collapsed, |row| {
                                row.child(
                                    div()
                                        .relative()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::NORMAL)
                                        .text_color(settings_fg)
                                        .child(settings_label),
                                )
                            }),
                    ),
            )
    }

    fn render_topbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.state.read(cx);
        let collapsed = state.sidebar_collapsed;
        let can_back = state.can_go_back();
        let can_fwd = state.can_go_forward();
        let active_transfers = state.active_transfer_count();
        let available_update = state.available_update.clone();
        let drawer_open = state.drawer_open;
        let toast_center_open = state.toast_center_open;
        let unread_toasts = state.unread_toasts;
        let ambient = state.ambient_background;
        let title = state.route.title();

        let collapse_e = self.state.clone();
        let back_e = self.state.clone();
        let fwd_e = self.state.clone();
        let pal_e = self.state.clone();
        let pal_input = self.palette_state.clone();
        let update_e = self.state.clone();
        let drawer_e = self.state.clone();
        let bell_e = self.state.clone();
        let scale = state.ui_scale;

        div()
            .h(px(38.0 * scale))
            .w_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(theme.colors.border)
            .bg(if ambient {
                theme.colors.title_bar.opacity(0.78)
            } else {
                theme.colors.title_bar
            })
            .pl(px(if collapsed {
                10.0 * scale
            } else {
                12.0 * scale
            }))
            .child(
                // Left clickable navigation group (fixed flex_1 so center search stays locked!)
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(6.0 * scale))
                    .child(
                        div()
                            .id("brand-collapse-toggle")
                            .group("brand-collapse")
                            .relative()
                            .w(px(28.0 * scale))
                            .h(px(28.0 * scale))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.colors.accent))
                            .on_click(move |_, _, cx| {
                                collapse_e.update(cx, |s, cx| s.toggle_sidebar(cx));
                            })
                            .tooltip(|window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new("Toggle sidebar")
                                    .build(window, cx)
                            })
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .group_hover("brand-collapse", |s| s.opacity(0.0))
                                    .child(brand_gem(px(18.0 * scale))),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .opacity(0.0)
                                    .group_hover("brand-collapse", |s| s.opacity(1.0))
                                    .child(
                                        Icon::new(if collapsed {
                                            IconName::PanelLeftOpen
                                        } else {
                                            IconName::PanelLeftClose
                                        })
                                        .with_size(px(15.0 * scale))
                                        .text_color(theme.colors.foreground),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(1.0))
                            .h(px(14.0))
                            .mx(px(2.0))
                            .bg(theme.colors.border),
                    )
                    .child(
                        Button::new("nav-back")
                            .ghost()
                            .with_size(Size::XSmall)
                            .disabled(!can_back)
                            .tooltip("Back")
                            .accessibility_label("Back")
                            .icon(Icon::new(IconName::ArrowLeft))
                            .on_click(move |_, _, cx| {
                                back_e.update(cx, |s, cx| s.go_back(cx));
                            }),
                    )
                    .child(
                        Button::new("nav-fwd")
                            .ghost()
                            .with_size(Size::XSmall)
                            .disabled(!can_fwd)
                            .tooltip("Forward")
                            .accessibility_label("Forward")
                            .icon(Icon::new(IconName::ArrowRight))
                            .on_click(move |_, _, cx| {
                                fwd_e.update(cx, |s, cx| s.go_forward(cx));
                            }),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .pl(px(4.0))
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_xs()
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_color(theme.colors.foreground.opacity(0.85))
                            .child(title),
                    )
                    .child(
                        // Draggable filler on the remaining left space
                        div()
                            .flex_1()
                            .h_full()
                            .window_control_area(WindowControlArea::Drag),
                    ),
            )
            .child(
                // Fixed dead-center search trigger (never moves with title length!)
                div()
                    .id("search-trigger")
                    .w(px(290.0 * scale))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(10.0 * scale))
                    .py(px(4.0 * scale))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.muted)
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.colors.primary.opacity(0.65)))
                    .active(|s| s.opacity(0.85))
                    .child(i18n::tr("topbar.search"))
                    .child(Kbd::label("Ctrl+K"))
                    .on_click(move |_, window, cx| {
                        let blocked = {
                            let s = pal_e.read(cx);
                            !s.onboarding_complete || s.onboarding_open
                        };
                        if blocked {
                            return;
                        }
                        pal_input.update(cx, |state, cx| {
                            state.set_query("", window, cx);
                            state.focus(window, cx);
                        });
                        pal_e.update(cx, |s, cx| s.open_command_palette(cx));
                    }),
            )
            .child(
                // Right balanced flex_1 group: drag spacer + actions + native window controls
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .window_control_area(WindowControlArea::Drag),
                    )
                    .when_some(available_update, |r, info| {
                        let label = format!("Update v{}", info.version);
                        let update_info = info.clone();
                        let trigger = div()
                            .id("topbar-update-pill")
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .px(px(9.0))
                            .py(px(3.0))
                            .rounded_full()
                            .border_1()
                            .border_color(theme.colors.primary.opacity(0.5))
                            .bg(theme.colors.primary.opacity(0.16))
                            .text_xs()
                            .text_color(theme.colors.primary)
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.colors.primary.opacity(0.24)))
                            .on_click(move |_, _, cx| {
                                update_e.update(cx, |s, cx| {
                                    if s.available_update.is_some() {
                                        s.open_update_modal(cx);
                                    } else {
                                        s.navigate(Route::Settings(SettingsSection::About), cx);
                                    }
                                });
                            })
                            .child(
                                Icon::new(LapisIcon::DownloadBolt)
                                    .with_size(px(12.0))
                                    .text_color(theme.colors.primary),
                            )
                            .child(label);
                        r.child(
                            HoverCard::new("topbar-update-hover")
                                .anchor(gpui::Anchor::TopRight)
                                .open_delay(std::time::Duration::from_millis(150))
                                .trigger(trigger)
                                .content(move |_, _, cx| {
                                    let theme = cx.theme();
                                    let notes = update_info.notes.as_deref().map(|raw| {
                                        let cleaned = raw.trim();
                                        if cleaned.chars().count() > 260 {
                                            format!(
                                                "{}\u{2026}",
                                                cleaned.chars().take(260).collect::<String>()
                                            )
                                        } else {
                                            cleaned.to_owned()
                                        }
                                    });
                                    div()
                                        .w(px(320.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.colors.foreground)
                                                .child(format!(
                                                    "Update v{} available",
                                                    update_info.version
                                                )),
                                        )
                                        .when_some(update_info.date.clone(), |d, date| {
                                            d.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.colors.muted_foreground)
                                                    .child(format!("Released {date}")),
                                            )
                                        })
                                        .when_some(notes, |d, notes| {
                                            d.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.colors.muted_foreground)
                                                    .child(notes),
                                            )
                                        })
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.colors.primary)
                                                .child(
                                                    "Click the pill to open update details and install.",
                                                ),
                                        )
                                }),
                        )
                    })
                    .child(
                        Badge::new()
                            .count(unread_toasts)
                            .max(9)
                            .color(theme.colors.primary)
                            .with_size(Size::XSmall)
                            .child(
                                Button::new("topbar-toast-center")
                                    .with_size(Size::XSmall)
                                    .when(toast_center_open, |b| b.primary())
                                    .when(!toast_center_open, |b| b.ghost())
                                    .tooltip(i18n::tr("topbar.activity"))
                                    .accessibility_label(i18n::tr("topbar.activity"))
                                    .icon(Icon::new(IconName::Bell))
                                    .on_click(move |_, _, cx| {
                                        bell_e.update(cx, |s, cx| s.toggle_toast_center(cx));
                                    }),
                            ),
                    )
                    .child(
                        Button::new("topbar-drawer")
                            .with_size(Size::XSmall)
                            .when(drawer_open, |b| b.primary())
                            .when(!drawer_open, |b| b.ghost())
                            .tooltip("Activity drawer")
                            .accessibility_label("Activity drawer")
                            .icon(Icon::new(IconName::PanelRightOpen))
                            .label(if active_transfers > 0 {
                                format!("{active_transfers}")
                            } else {
                                String::new()
                            })
                            .on_click(move |_, _, cx| {
                                drawer_e.update(cx, |s, cx| {
                                    if s.drawer_open {
                                        s.toggle_drawer(cx);
                                    } else {
                                        s.set_drawer_tab(DrawerTab::Transfers, cx);
                                    }
                                });
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h_full()
                            .pl(px(4.0))
                            .child(
                                div()
                                    .id("win-min")
                                    .w(px(38.0 * scale))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.colors.muted_foreground)
                                    .hover(|s| {
                                        s.bg(theme.colors.accent)
                                            .text_color(theme.colors.foreground)
                                    })
                                    .window_control_area(WindowControlArea::Min)
                                    .child(Icon::new(IconName::Minus).with_size(px(13.0 * scale))),
                            )
                            .child(
                                div()
                                    .id("win-max")
                                    .w(px(38.0 * scale))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.colors.muted_foreground)
                                    .hover(|s| {
                                        s.bg(theme.colors.accent)
                                            .text_color(theme.colors.foreground)
                                    })
                                    .window_control_area(WindowControlArea::Max)
                                    .child(Icon::new(IconName::Square).with_size(px(11.0 * scale))),
                            )
                            .child(
                                div()
                                    .id("win-close")
                                    .w(px(42.0 * scale))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.colors.muted_foreground)
                                    .hover(|s| {
                                        s.bg(theme.colors.danger)
                                            .text_color(theme.colors.danger_foreground)
                                    })
                                    .window_control_area(WindowControlArea::Close)
                                    .child(Icon::new(IconName::Close).with_size(px(13.0 * scale))),
                            ),
                    ),
            )
    }
}

fn route_anim_key(route: Route) -> u64 {
    let (kind, detail): (u64, u64) = match route {
        Route::Home => (8, 0),
        Route::Library => (0, 0),
        Route::Installed => (1, 0),
        Route::Search => (2, 0),
        Route::Saves => (3, 0),
        Route::Stats => (4, 0),
        Route::Extensions => (5, 0),
        // Section switches animate inside SettingsView; keying the whole route on the
        // section would fade (reload) the entire page on every category click.
        Route::Settings(_) => (6, 0),
        Route::GameDetail(id) => {
            let (a, b) = id.as_u64_pair();
            (7, (a ^ b.rotate_left(17)) & 0x00FF_FFFF_FFFF_FFFF)
        }
    };
    (kind << 56) | detail
}

impl ShellView {
    /// Forwards newly queued toasts to gpui-kit's notification layer.
    fn sync_toast_notifications(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let toasts = self.state.read(cx).toasts.clone();
        self.notified_toasts
            .retain(|id| toasts.iter().any(|t| t.id == *id && !t.exiting));
        for item in toasts {
            if item.exiting || !self.notified_toasts.insert(item.id) {
                continue;
            }
            let kind = match item.tone {
                ToastTone::Info => NotificationType::Info,
                ToastTone::Success => NotificationType::Success,
                ToastTone::Warning => NotificationType::Warning,
                ToastTone::Error => NotificationType::Error,
            };
            window.push_notification(
                Notification::new()
                    .message(item.message)
                    .with_type(kind)
                    .autohide(true)
                    .closable(true),
                cx,
            );
        }
    }
}

impl ShellView {
    /// Keeps the virtualized drawer log delegate in sync with state logs and the active filter.
    fn sync_logs_list(&mut self, cx: &mut Context<Self>) {
        let (filter, logs) = {
            let state = self.state.read(cx);
            (state.log_filter, state.logs.clone())
        };
        let mut sig = (filter as u64).wrapping_mul(31);
        sig = sig.wrapping_mul(31).wrapping_add(logs.len() as u64);
        if let Some(last) = logs.last() {
            sig = sig
                .wrapping_mul(31)
                .wrapping_add(last.at.timestamp_millis() as u64);
            sig = sig.wrapping_mul(31).wrapping_add(last.message.len() as u64);
        }
        if sig == self.logs_list_sig {
            return;
        }
        self.logs_list_sig = sig;
        let filtered: Vec<LogEntry> = logs
            .into_iter()
            .filter(|entry| filter.matches(entry.level))
            .collect();
        self.logs_list.update(cx, |list, cx| {
            list.delegate_mut().set_entries(filtered);
            cx.notify();
        });
    }
}

impl Render for ShellView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_toast_notifications(window, cx);
        self.sync_logs_list(cx);
        let theme = cx.theme().clone();
        let route = self.state.read(cx).route;
        let drawer_open = self.state.read(cx).drawer_open;
        let palette_open = self.state.read(cx).command_palette_open;
        let add_game_open = self.state.read(cx).add_game_open;
        let toast_center_open = self.state.read(cx).toast_center_open;
        let onboarding_visible = {
            let s = self.state.read(cx);
            !s.onboarding_complete || s.onboarding_open
        };
        let ambient = self.state.read(cx).ambient_background;
        let route_key = route_anim_key(route);
        let wizard_req = self.state.read(cx).install_wizard;
        if self.last_focused_route != Some(route) {
            self.last_focused_route = Some(route);
            let focus_target = match route {
                Route::Library => {
                    let view = self.ensure_library(window, cx);
                    Some(view.read(cx).library_focus_handle())
                }
                Route::Installed => {
                    let view = self.ensure_installed(window, cx);
                    Some(view.read(cx).library_focus_handle())
                }
                _ => None,
            };
            if let Some(handle) = focus_target {
                window.focus(&handle, cx);
            }
        }
        match (wizard_req, self.install_wizard_view.as_ref()) {
            (Some(req), Some((cached, _))) if *cached == req => {}
            (Some(req), _) => {
                let state = self.state.clone();
                let close_state = self.state.clone();
                let view = cx.new(|cx| {
                    InstallWizardView::new(
                        state,
                        req,
                        std::rc::Rc::new(move |_, cx| {
                            close_state.update(cx, |s, cx| s.close_install_wizard(cx));
                        }),
                        window,
                        cx,
                    )
                });
                self.install_wizard_view = Some((req, view));
            }
            (None, _) => self.install_wizard_view = None,
        }
        if add_game_open && self.add_game_view.is_none() {
            let state = self.state.clone();
            let close_state = self.state.clone();
            let view = cx.new(|cx| {
                AddGameView::new(
                    state,
                    std::rc::Rc::new(move |_, cx| {
                        close_state.update(cx, |s, cx| s.close_add_game(cx));
                    }),
                    window,
                    cx,
                )
            });
            self.add_game_view = Some(view);
        } else if !add_game_open {
            self.add_game_view = None;
        }

        if let Route::GameDetail(game_id) = route {
            let needs_new = self
                .detail_view
                .as_ref()
                .is_none_or(|(cached_id, _)| *cached_id != game_id);
            if needs_new {
                let state = self.state.clone();
                let view = cx.new(|cx| GameDetailView::new(state, game_id, window, cx));
                self.detail_view = Some((game_id, view));
            } else if self.last_detail_game != Some(game_id)
                && let Some((_, view)) = &self.detail_view
            {
                let view = view.clone();
                view.update(cx, |detail, cx| detail.reload_all(cx));
            }
            if let Some((pending_game, tab)) = self.state.read(cx).pending_detail_tab
                && pending_game == game_id
            {
                if let Some((_, view)) = &self.detail_view {
                    let view = view.clone();
                    view.update(cx, |detail, cx| detail.set_active_tab(tab, cx));
                }
                self.state.update(cx, |s, _| s.pending_detail_tab = None);
            }
            self.last_detail_game = Some(game_id);
        } else {
            self.last_detail_game = None;
        }

        let (kiosk, games_loaded, update_modal_open, offline_banner) = {
            let s = self.state.read(cx);
            (
                s.kiosk_mode,
                s.games_loaded,
                s.update_modal_open && s.available_update.is_some(),
                self.render_offline_banner(cx),
            )
        };
        let waiting_for_library =
            !games_loaded && matches!(route, Route::Home | Route::Library | Route::Installed);
        let viewport = if waiting_for_library {
            render_loading_skeleton(&theme).into_any_element()
        } else {
            match route {
                Route::Home => {
                    let view = self.ensure_home(cx);
                    view.into_any_element()
                }
                Route::Library => {
                    let view = self.ensure_library(window, cx);
                    view.into_any_element()
                }
                Route::Installed => {
                    let view = self.ensure_installed(window, cx);
                    view.into_any_element()
                }
                Route::Search => {
                    let view = self.ensure_search(window, cx);
                    view.into_any_element()
                }
                Route::Saves => {
                    let view = self.ensure_saves(window, cx);
                    view.into_any_element()
                }
                Route::Stats => {
                    let view = self.ensure_stats(window, cx);
                    view.into_any_element()
                }
                Route::Extensions => {
                    let view = self.ensure_extensions(window, cx);
                    view.into_any_element()
                }
                Route::Settings(_) => {
                    let view = self.ensure_settings(window, cx);
                    view.into_any_element()
                }
                Route::GameDetail(_) => self
                    .detail_view
                    .as_ref()
                    .map(|(_, view)| view.clone().into_any_element())
                    .unwrap_or_else(|| render_loading_skeleton(&theme).into_any_element()),
            }
        };

        let kiosk_exit = self.state.clone();
        let rem = self.state.read(cx).rem_size();
        window.set_rem_size(px(rem));
        div()
            .key_context("LapisShell")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_open_palette))
            .on_action(cx.listener(Self::on_close_overlay))
            .on_action(cx.listener(Self::on_zoom_in))
            .on_action(cx.listener(Self::on_zoom_out))
            .on_action(cx.listener(Self::on_zoom_reset))
            .on_action(cx.listener(Self::on_focus_library_search))
            .on_action(cx.listener(Self::on_toggle_kiosk))
            .on_action(cx.listener(Self::on_go_home))
            .on_action(cx.listener(Self::on_go_library))
            .on_action(cx.listener(Self::on_open_settings))
            .relative()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.colors.background)
            .text_color(theme.colors.foreground)
            .when(ambient, |root| {
                root.child(div().absolute().inset(px(0.0)).bg(linear_gradient(
                    125.0,
                    linear_color_stop(theme.colors.primary.opacity(0.11), 0.0),
                    linear_color_stop(theme.colors.background.opacity(0.0), 1.0),
                )))
            })
            .when(!kiosk, |root| root.child(self.render_topbar(cx)))
            .when_some(offline_banner, |root, banner| root.child(banner))
            .child({
                let route_panel: gpui::AnyElement = div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .overflow_hidden()
                    .child(anim::fade_in(("route-view", route_key), viewport))
                    .into_any_element();
                let target = px(if drawer_open { self.drawer_width } else { 0.0 });
                let reduce_motion = self.state.read(cx).reduce_motion;
                let drawer_px = if reduce_motion || cx.has_active_drag() {
                    target
                } else {
                    gpui_kit::base::motion::transition(
                        "drawer-width",
                        target,
                        gpui_kit::base::motion::Transition::new(std::time::Duration::from_millis(
                            280,
                        )),
                        window,
                        cx,
                    )
                };
                // Keep the route view at the same tree position (no remount/reload); the
                // drawer is always mounted and animates its width so content slides aside.
                let drawer_visible = drawer_open || f32::from(drawer_px) > 0.5;
                let drawer_content_width = px(self.drawer_width);
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .overflow_hidden()
                    .when(!kiosk, |body| body.child(self.render_sidebar(window, cx)))
                    .child(
                        div()
                            .id("shell-content-row")
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .overflow_hidden()
                            .on_drag_move::<DrawerResize>(cx.listener(
                                |this, event: &gpui::DragMoveEvent<DrawerResize>, _, cx| {
                                    let width =
                                        f32::from(event.bounds.right() - event.event.position.x);
                                    this.drawer_width =
                                        width.clamp(DRAWER_MIN_WIDTH, DRAWER_MAX_WIDTH);
                                    cx.notify();
                                },
                            ))
                            .child(route_panel)
                            .child(
                                div()
                                    .relative()
                                    .h_full()
                                    .w(drawer_px)
                                    .flex_shrink_0()
                                    .overflow_hidden()
                                    .when(drawer_visible, |panel| {
                                        panel.child(
                                            div()
                                                .w(drawer_content_width)
                                                .h_full()
                                                .flex_shrink_0()
                                                .child(render_drawer(
                                                    &self.state,
                                                    &self.logs_list,
                                                    window,
                                                    cx,
                                                )),
                                        )
                                    })
                                    .when(drawer_open, |panel| {
                                        panel.child(
                                            gpui_kit::component::resizable::resize_handle::<
                                                DrawerResize,
                                                DrawerResizeGhost,
                                            >(
                                                "drawer-resize-handle", gpui::Axis::Horizontal
                                            )
                                            .inside(
                                                gpui_kit::component::resizable::HandleEdge::Leading,
                                            )
                                            .on_drag(DrawerResize, |_, _, _, cx| {
                                                cx.new(|_| DrawerResizeGhost)
                                            }),
                                        )
                                    }),
                            ),
                    )
            })
            .when(kiosk, |root| {
                root.child(
                    div()
                        .absolute()
                        .bottom(px(12.0))
                        .right(px(12.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Button::new("kiosk-exit")
                                .outline()
                                .with_size(Size::XSmall)
                                .label("Exit kiosk (F11)")
                                .on_click(move |_, _, cx| {
                                    kiosk_exit.update(cx, |s, cx| s.set_kiosk_mode(false, cx));
                                }),
                        ),
                )
            })
            .when(toast_center_open, |this| {
                this.child(render_toast_center(&self.state, cx))
            })
            .when(palette_open, |this| {
                this.child(render_command_palette(&self.state, &self.palette_state, cx))
            })
            .when_some(self.add_game_view.clone(), |this, view| this.child(view))
            .when_some(
                self.install_wizard_view
                    .as_ref()
                    .map(|(_, view)| view.clone()),
                |this, view| this.child(view),
            )
            .when(update_modal_open, |this| {
                this.child(render_update_modal(&self.state, cx))
            })
            .when(onboarding_visible, |this| {
                this.child(render_onboarding(&self.state, cx))
            })
    }
}

fn render_loading_skeleton(theme: &gpui_kit::component::theme::Theme) -> impl IntoElement {
    let bar = |w: f32, h: f32| Skeleton::new().w(px(w)).h(px(h)).rounded(px(8.0));
    div()
        .id("startup-skeleton")
        .size_full()
        .p(px(24.0))
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Loading library…"),
        )
        .child(bar(220.0, 16.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(12.0))
                .child(bar(220.0, 120.0))
                .child(bar(220.0, 120.0))
                .child(bar(220.0, 120.0))
                .child(bar(220.0, 120.0)),
        )
        .child(bar(520.0, 12.0))
        .child(bar(380.0, 12.0))
}
