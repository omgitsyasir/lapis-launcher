//! Library view: poster grid and compact list with filters, sort cycling, and quick actions.

pub mod filter;
mod grid;
mod list;
mod states;

use std::collections::HashSet;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_engine::LaunchRequestDto;
use uuid::Uuid;

use crate::routes::ToastTone;
use crate::runtime::{BackendGlobal, spawn_with_result};
use crate::state::LauncherState;
use crate::widgets::count_pill;
pub use filter::{LibraryFilter, LibrarySort, LibraryViewMode, filter_and_sort_games};

/// Main game library view supporting both all-games and installed-only routes.
pub struct LibraryView {
    state: Entity<LauncherState>,
    installed_only: bool,
    filter: LibraryFilter,
    sort: LibrarySort,
    view_mode: LibraryViewMode,
    search_input: Entity<InputState>,
    search_query: String,
    /// Hook flag toggled by `"Add game"` so Phase 4 can open the Add Game wizard directly.
    #[allow(dead_code)]
    pub open_add_game: bool,
    _subscriptions: Vec<Subscription>,
}

impl LibraryView {
    /// Creates a new [`LibraryView`] bound to `state`.
    pub fn new(
        state: Entity<LauncherState>,
        installed_only: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Filter by title, studio, or genre...")
        });
        let input_sub = cx.subscribe(&search_input, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_query = input.read(cx).value().to_string();
                cx.notify();
            }
        });
        let state_sub = cx.observe(&state, |_, _, cx| cx.notify());

        Self {
            state,
            installed_only,
            filter: if installed_only {
                LibraryFilter::Installed
            } else {
                LibraryFilter::All
            },
            sort: LibrarySort::Title,
            view_mode: LibraryViewMode::Grid,
            search_input,
            search_query: String::new(),
            open_add_game: false,
            _subscriptions: vec![input_sub, state_sub],
        }
    }

    /// Triggers the Add Game from Disk wizard overlay.
    pub fn request_add_game(&mut self, cx: &mut Context<Self>) {
        self.open_add_game = true;
        self.state.update(cx, |s, cx| s.open_add_game(cx));
        cx.notify();
    }

    fn clear_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filter = if self.installed_only {
            LibraryFilter::Installed
        } else {
            LibraryFilter::All
        };
        self.search_query.clear();
        self.search_input.update(cx, |input, cx| {
            input.set_value("", window, cx);
        });
        cx.notify();
    }
}

/// Launches or stops a game through the global backend and reports the result as a toast.
pub(crate) fn launch_or_stop_game(
    state_entity: Entity<LauncherState>,
    game_id: Uuid,
    title: String,
    is_running: bool,
    cx: &mut App,
) {
    let Some(backend) = cx.try_global::<BackendGlobal>().map(|g| g.0.clone()) else {
        return;
    };
    spawn_with_result(
        cx,
        async move {
            if is_running {
                backend.stop_game(game_id).await.map(|()| "Stopped")
            } else {
                let req = LaunchRequestDto {
                    game_id,
                    ..LaunchRequestDto::default()
                };
                backend.launch_game(req).await.map(|_| "Launched")
            }
        },
        move |res, cx| {
            state_entity.update(cx, |s, cx| match res {
                Ok(verb) => {
                    s.log_event(format!("{verb} {title}"));
                    s.push_toast(format!("{verb} {title}"), ToastTone::Success, cx);
                    s.refresh_games(cx);
                }
                Err(err) => {
                    s.log_event(format!("Action failed for {title}: {}", err.message));
                    s.push_toast(format!("{title}: {}", err.message), ToastTone::Error, cx);
                }
            });
        },
    );
}

impl Render for LibraryView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.state.read(cx);
        let engine_error = state
            .engine_status
            .as_ref()
            .and_then(|s| s.error.as_ref())
            .map(|e| e.message.clone());
        let total_games = state.games.len();
        let conflict_ids: HashSet<Uuid> = state.conflicts.iter().map(|c| c.game_id).collect();
        let media_root = state.backend.media_root();
        let filtered = filter_and_sort_games(
            &state.games,
            &conflict_ids,
            self.filter,
            self.sort,
            &self.search_query,
        );
        let filtered_count = filtered.len();

        let title = if self.installed_only {
            "Installed"
        } else {
            "Library"
        };

        let body: gpui::AnyElement = if let Some(err_msg) = engine_error {
            states::render_error_state(err_msg, &theme, cx).into_any_element()
        } else if total_games == 0 {
            states::render_empty_library(&theme, cx).into_any_element()
        } else if filtered.is_empty() {
            states::render_no_matches(&theme, cx).into_any_element()
        } else {
            match self.view_mode {
                LibraryViewMode::Grid => grid::render_grid(
                    &filtered,
                    &conflict_ids,
                    media_root.as_deref(),
                    state.ui_scale,
                    &self.state,
                    &theme,
                )
                .into_any_element(),
                LibraryViewMode::List => list::render_list(
                    &filtered,
                    &conflict_ids,
                    media_root.as_deref(),
                    &self.state,
                    &theme,
                )
                .into_any_element(),
            }
        };

        let header = self.render_header(title, filtered_count, total_games, &theme, cx);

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

impl LibraryView {
    fn render_header(
        &self,
        _title: &'static str,
        filtered_count: usize,
        total_games: usize,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut chips = div().flex().items_center().flex_wrap().gap(px(6.0));
        for chip in LibraryFilter::ALL.iter().copied() {
            let active = self.filter == chip;
            let fg = if active {
                theme.colors.primary
            } else {
                theme.colors.muted_foreground
            };
            let bg = if active {
                theme.colors.primary.opacity(0.16)
            } else {
                theme.colors.secondary
            };
            let border = if active {
                theme.colors.primary.opacity(0.45)
            } else {
                theme.colors.border
            };
            chips = chips.child(
                div()
                    .id(("lib-chip", chip as usize))
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded_full()
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_xs()
                    .font_medium()
                    .text_color(fg)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.colors.primary.opacity(0.6)))
                    .child(chip.label())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter = chip;
                        cx.notify();
                    })),
            );
        }

        let top_row = div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(count_pill(filtered_count, theme.colors.primary, true))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!("of {total_games} titles")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("lib-sort")
                            .outline()
                            .with_size(Size::Small)
                            .icon(IconName::ChevronsUpDown)
                            .label(format!("Sort: {}", self.sort.label()))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sort = this.sort.next();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lib-view-grid")
                            .with_size(Size::Small)
                            .map(|b| {
                                if self.view_mode == LibraryViewMode::Grid {
                                    b.primary()
                                } else {
                                    b.outline()
                                }
                            })
                            .icon(IconName::LayoutDashboard)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.view_mode = LibraryViewMode::Grid;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lib-view-list")
                            .with_size(Size::Small)
                            .map(|b| {
                                if self.view_mode == LibraryViewMode::List {
                                    b.primary()
                                } else {
                                    b.outline()
                                }
                            })
                            .icon(IconName::Menu)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.view_mode = LibraryViewMode::List;
                                cx.notify();
                            })),
                    )
                    .when(total_games > 0, |row| {
                        row.child(
                            Button::new("lib-add-game")
                                .primary()
                                .with_size(Size::Small)
                                .icon(IconName::Plus)
                                .label("Add game")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.request_add_game(cx);
                                })),
                        )
                    }),
            );

        let filter_row = div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(12.0))
            .child(chips)
            .child(
                div().w(px(280.0)).flex_shrink_0().child(
                    Input::new(&self.search_input)
                        .prefix(IconName::Search)
                        .cleanable(true),
                ),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(top_row)
            .child(filter_row)
    }
}
