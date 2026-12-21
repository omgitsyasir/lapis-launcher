//! Right contextual drawer: active Transfers, recent Saves, and live Activity Logs.

use crate::diagnostics;
use crate::routes::{DrawerTab, LogEntry, LogFilter, LogLevel, ToastTone};
use crate::state::LauncherState;
use crate::widgets::{LapisIcon, format_relative, status_pill};
use chrono::Utc;
use gpui::{
    App, Context, Entity, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, IndexPath, Sizable, Size,
    button::{Button, ButtonVariants, Toggle, ToggleGroup},
    list::{List, ListDelegate, ListItem, ListState},
    scroll::ScrollableElement,
    tab::{Tab, TabBar},
};

/// Renders the collapsible right contextual drawer (`320px` wide).
pub fn render_drawer(
    state_entity: &Entity<LauncherState>,
    logs_list: &Entity<ListState<LogsDelegate>>,
    _window: &mut Window,
    cx: &mut Context<super::shell::ShellView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let active_tab = state_entity.read(cx).drawer_tab;
    let active_idx = DrawerTab::ALL
        .iter()
        .position(|tab| *tab == active_tab)
        .unwrap_or(0);
    let now = Utc::now();

    let icon_for = |tab: DrawerTab| match tab {
        DrawerTab::Transfers => LapisIcon::DownloadBolt,
        DrawerTab::Saves => LapisIcon::MemoryCard,
        DrawerTab::Logs => LapisIcon::ServerNode,
    };

    let body = match active_tab {
        DrawerTab::Transfers => {
            let data = {
                let state = state_entity.read(cx);
                crate::views::transfers::TransferViewData::from_state(state)
            };
            crate::views::transfers::render_transfers_tab(data, state_entity, &theme, cx)
        }
        DrawerTab::Saves => {
            let state = state_entity.read(cx);
            render_saves_tab(state, &theme, now)
        }
        DrawerTab::Logs => render_logs_tab(state_entity, &theme, now, logs_list, cx),
    };
    // Only the tab body transitions; the header and tab bar stay mounted so switching
    // tabs never replays a whole-bar reload.
    let body = crate::anim::fade_in_flow(("drawer-tab", active_tab as u64), body);

    let close_entity = state_entity.clone();
    div()
        .size_full()
        .flex()
        .flex_col()
        .border_l_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.sidebar)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(12.0))
                .py(px(10.0))
                .border_b_1()
                .border_color(theme.colors.border)
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.colors.foreground)
                        .child("Activity"),
                )
                .child(
                    Button::new("drawer-close")
                        .ghost()
                        .with_size(Size::XSmall)
                        .label("×")
                        .on_click(move |_, _, cx| {
                            close_entity.update(cx, |s, cx| s.toggle_drawer(cx));
                        }),
                ),
        )
        .child(
            div()
                .p(px(8.0))
                .border_b_1()
                .border_color(theme.colors.border)
                .child(
                    TabBar::new("drawer-tabs")
                        .segmented()
                        .selected_index(active_idx)
                        .children(DrawerTab::ALL.iter().copied().map(|tab| {
                            Tab::new()
                                .label(tab.label())
                                .icon(Icon::new(icon_for(tab)).with_size(px(13.0)))
                        }))
                        .on_click({
                            let state_entity = state_entity.clone();
                            move |ix: &usize, _, cx| {
                                if let Some(tab) = DrawerTab::ALL.get(*ix).copied() {
                                    state_entity.update(cx, |s, cx| s.set_drawer_tab(tab, cx));
                                }
                            }
                        }),
                ),
        )
        .child(if active_tab == DrawerTab::Logs {
            div()
                .flex_1()
                .min_h_0()
                .p(px(12.0))
                .child(body)
                .into_any_element()
        } else {
            div()
                .id("drawer-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .p(px(12.0))
                .child(body)
                .into_any_element()
        })
}

fn render_saves_tab(
    state: &LauncherState,
    theme: &gpui_kit::component::theme::Theme,
    now: chrono::DateTime<Utc>,
) -> gpui::AnyElement {
    if state.saves.is_empty() {
        return empty_drawer_note("No cloud save snapshots yet.", theme);
    }
    let mut col = div().flex().flex_col().gap(px(8.0));
    for entry in state.saves.iter().take(20) {
        let game_title = state
            .games
            .iter()
            .find(|g| g.id == entry.game_id)
            .map(|g| g.title.clone())
            .unwrap_or_else(|| "Unknown Game".to_string());
        let label = entry
            .label
            .clone()
            .unwrap_or_else(|| entry.provider.clone());
        let tone = if entry.conflict {
            theme.colors.warning
        } else {
            theme.colors.success
        };
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .min_w_0()
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_sm()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme.colors.foreground)
                                .child(game_title),
                        )
                        .child(status_pill(
                            if entry.conflict { "Conflict" } else { "Synced" },
                            tone,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(label)
                        .child(format_relative(entry.saved_at, now)),
                ),
        );
    }
    gpui::IntoElement::into_any_element(col)
}

fn log_badge_color(level: LogLevel, theme: &gpui_kit::component::theme::Theme) -> gpui::Hsla {
    match level {
        LogLevel::Info => theme.colors.info,
        LogLevel::Warn => theme.colors.warning,
        LogLevel::Error => theme.colors.danger,
    }
}

fn render_logs_tab(
    state_entity: &Entity<LauncherState>,
    theme: &gpui_kit::component::theme::Theme,
    _now: chrono::DateTime<Utc>,
    logs_list: &Entity<ListState<LogsDelegate>>,
    cx: &mut Context<super::shell::ShellView>,
) -> gpui::AnyElement {
    let (filter, filtered, note, mock) = {
        let state = state_entity.read(cx);
        let filtered: Vec<_> = state
            .logs
            .iter()
            .filter(|e| state.log_filter.matches(e.level))
            .cloned()
            .collect();
        let mode = if state.backend.is_mock() {
            "mock"
        } else {
            "live"
        };
        let engine = state
            .engine_status
            .as_ref()
            .map(|s| {
                if s.connected {
                    "connected".to_owned()
                } else {
                    "disconnected".to_owned()
                }
            })
            .unwrap_or_else(|| "unknown".to_owned());
        let note = format!(
            "Lapis Launcher v{} · mode={mode} · engine={engine} · games={} · transfers={} · filter={}",
            env!("CARGO_PKG_VERSION"),
            state.games.len(),
            state.transfers.len(),
            state.log_filter.label()
        );
        (state.log_filter, filtered, note, state.backend.is_mock())
    };

    let filter_entity = state_entity.clone();
    let chips = ToggleGroup::new("log-filter-group")
        .segmented()
        .single()
        .with_size(Size::XSmall)
        .children(LogFilter::ALL.iter().copied().map(|choice| {
            Toggle::new(("log-filter", choice as usize))
                .label(choice.label())
                .checked(filter == choice)
        }))
        .on_click(move |states: &Vec<bool>, _, cx| {
            if let Some(idx) = states.iter().position(|checked| *checked)
                && let Some(choice) = LogFilter::ALL.get(idx).copied()
            {
                filter_entity.update(cx, |s, cx| s.set_log_filter(choice, cx));
            }
        });

    let copy_entity = state_entity.clone();
    let export_entity = state_entity.clone();
    let copy_entries = filtered.clone();
    let export_entries = filtered.clone();
    let copy_note = note.clone();
    let export_note = note.clone();
    let controls = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(chips)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    Button::new("logs-copy")
                        .ghost()
                        .with_size(Size::XSmall)
                        .label(crate::i18n::tr("common.copy"))
                        .tooltip("Copy redacted diagnostic logs")
                        .on_click(move |_, _, cx| {
                            let report = diagnostics::format_log_report(
                                &copy_entries,
                                &copy_note,
                                Utc::now(),
                            );
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(report));
                            copy_entity.update(cx, |s, cx| {
                                s.push_toast(
                                    "Diagnostic logs copied (redacted)",
                                    ToastTone::Success,
                                    cx,
                                );
                            });
                        }),
                )
                .child(
                    Button::new("logs-export")
                        .ghost()
                        .with_size(Size::XSmall)
                        .label(crate::i18n::tr("common.export"))
                        .tooltip("Export redacted diagnostics file")
                        .on_click(move |_, _, cx| {
                            if mock {
                                export_entity.update(cx, |s, cx| {
                                    s.push_toast(
                                        "Log export is disabled in mock mode",
                                        ToastTone::Warning,
                                        cx,
                                    );
                                });
                                return;
                            }
                            let prefs_dir = crate::prefs::prefs_path()
                                .and_then(|p| p.parent().map(|d| d.to_path_buf()));
                            match diagnostics::export_log_file(
                                &export_entries,
                                &export_note,
                                prefs_dir.as_deref(),
                                Utc::now(),
                            ) {
                                Ok(path) => export_entity.update(cx, |s, cx| {
                                    s.push_toast(
                                        format!("Diagnostics exported: {}", path.display()),
                                        ToastTone::Success,
                                        cx,
                                    );
                                }),
                                Err(err) => export_entity.update(cx, |s, cx| {
                                    s.push_toast(
                                        format!("Export failed: {err}"),
                                        ToastTone::Error,
                                        cx,
                                    );
                                }),
                            }
                        }),
                ),
        );

    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .size_full()
        .child(controls);
    if state_entity.read(cx).logs.is_empty() {
        col = col.child(empty_drawer_note("No events recorded yet.", theme));
    } else if filtered.is_empty() {
        col = col.child(empty_drawer_note(
            "No log entries match this filter.",
            theme,
        ));
    } else {
        col = col.child(
            div()
                .flex_1()
                .min_h_0()
                .child(List::new(logs_list).size_full()),
        );
    }
    gpui::IntoElement::into_any_element(col)
}

/// Virtualized list delegate backing the Activity drawer Logs tab.
#[derive(Default)]
pub struct LogsDelegate {
    entries: Vec<LogEntry>,
    selected: Option<IndexPath>,
}

impl LogsDelegate {
    /// Replaces the filtered log rows rendered by the list.
    pub fn set_entries(&mut self, entries: Vec<LogEntry>) {
        self.entries = entries;
    }
}

impl ListDelegate for LogsDelegate {
    type Item = ListItem;

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.entries.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let entry = self.entries.get(ix.row)?;
        let theme = cx.theme();
        let color = log_badge_color(entry.level, theme);
        let selected = self.selected.is_some_and(|sel| sel.row == ix.row);
        Some(
            ListItem::new(("drawer-log", ix.row))
                .selected(selected)
                .h(px(40.0))
                .w_full()
                .px(px(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .w_full()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_xs()
                                        .text_color(color)
                                        .child(entry.level.label().to_uppercase()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_xs()
                                        .text_color(theme.colors.foreground)
                                        .child(entry.message.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format_relative(entry.at, Utc::now())),
                        ),
                ),
        )
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix;
    }
}

fn empty_drawer_note(
    text: &'static str,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    gpui::IntoElement::into_any_element(
        div()
            .py(px(24.0))
            .flex()
            .justify_center()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(text),
    )
}
