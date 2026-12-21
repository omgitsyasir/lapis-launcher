//! Library view: smart shelves, advanced filters, saved filters, bulk actions, and cards.

pub mod activity;
pub mod banner;
pub mod banner_bar;
pub mod batch_patch;
pub mod bulk_bar;
pub mod card_parts;
pub mod context_menu;
pub mod filter;
pub mod filter_panel;
pub mod grid;
pub mod header;
pub mod keyboard;
pub mod list;
pub mod ops;
pub mod prefs_ops;
pub mod query;
pub mod search;
pub mod shelves;
pub mod states;
pub mod steam_grid;

use std::collections::{HashMap, HashSet};

use gpui::prelude::FluentBuilder;
use gpui::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Subscription, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme,
    input::{InputEvent, InputState},
    scroll::ScrollableElement,
    slider::{SliderEvent, SliderState},
    status_bar::StatusBar,
};
use uuid::Uuid;

use crate::anim;
use crate::i18n;
use crate::image_cache::CachedImage;
use crate::routes::ToastTone;
use crate::runtime::spawn_with_result;
use crate::state::LauncherState;
pub use filter::{LibraryFilter, LibrarySort, LibraryViewMode};

use card_parts::LibraryRenderCtx;
use query::{LibraryQuery, SavedLibraryFilter};
use search::SearchScope;
use shelves::SmartShelf;

/// Main game library view supporting both all-games and installed-only routes.
pub struct LibraryView {
    pub(super) state: Entity<LauncherState>,
    pub(super) installed_only: bool,
    pub(super) filter: LibraryFilter,
    pub(super) sort: LibrarySort,
    pub(super) sort_asc: bool,
    pub(super) shelf: SmartShelf,
    pub(super) query: LibraryQuery,
    pub(super) scope: SearchScope,
    pub(super) search_input: Entity<InputState>,
    pub(super) search_query: String,
    pub(super) save_input: Entity<InputState>,
    pub(super) saving_filter: bool,
    pub(super) tag_input: Entity<InputState>,
    pub(super) advanced_open: bool,
    /// Whether the compact display-options drawer (size, density, art, hover, badges) is open.
    pub(super) banner_controls_open: bool,
    pub(super) clear_save_input: bool,
    pub(super) clear_tag_input: bool,
    pub(super) poster_slider: Entity<SliderState>,
    pub(super) batch_patch_dialog: Option<Entity<batch_patch::BatchPatchDialog>>,
    pub(super) focus_handle: FocusHandle,
    /// Keyboard cursor game highlighted by arrow navigation.
    pub(super) cursor: Option<Uuid>,
    /// Last rendered filtered game order used for cursor movement.
    pub(super) visible_ids: Vec<Uuid>,
    /// Approximate grid columns for up/down navigation.
    pub(super) columns: usize,
    /// Set by chip/search handlers to return focus to the library root after render.
    pub(super) refocus: bool,
    /// Decoded artwork for remote artwork URLs (user overrides and store addresses).
    pub(super) art_cache: HashMap<String, CachedImage>,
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
            InputState::new(window, cx).placeholder("Search title, studio, genre, or tags\u{2026}")
        });
        let input_sub =
            cx.subscribe(
                &search_input,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        this.search_query = input.read(cx).value().to_string();
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        let query = this.search_query.clone();
                        this.state
                            .update(cx, |s, cx| s.push_search_recent(&query, cx));
                        this.refocus = true;
                        cx.notify();
                    }
                    _ => {}
                },
            );
        let save_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Name this smart filter\u{2026}"));
        let save_sub = cx.subscribe(&save_input, |this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.save_current_filter(cx);
            }
        });
        let tag_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Add tag\u{2026} (Enter)"));
        let tag_sub = cx.subscribe(&tag_input, |this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.apply_bulk_tag(cx);
            }
        });
        let state_sub = cx.observe(&state, |this, _, cx| {
            this.sync_art(cx);
            cx.notify();
        });
        let initial_poster_scale = state.read(cx).poster_scale;
        let poster_slider = cx.new(|_| {
            SliderState::new()
                .min(crate::prefs::POSTER_SCALE_MIN)
                .max(crate::prefs::POSTER_SCALE_MAX)
                .step(0.05)
                .default_value(initial_poster_scale)
        });
        let slider_sub = cx.subscribe(
            &poster_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(value) => {
                    let scale = crate::prefs::clamp_poster_scale(value.start());
                    this.state.update(cx, |s, cx| {
                        s.poster_scale = scale;
                        cx.notify();
                    });
                }
                SliderEvent::Release(value) => {
                    let scale = value.start();
                    this.state.update(cx, |s, cx| s.set_poster_scale(scale, cx));
                }
            },
        );

        let (filter, sort, sort_asc, query, scope) = if installed_only {
            (
                LibraryFilter::Installed,
                LibrarySort::Title,
                true,
                LibraryQuery::default(),
                SearchScope::All,
            )
        } else {
            let s = state.read(cx);
            (
                s.library_filter,
                s.library_sort,
                s.library_sort_asc,
                s.library_query.clone(),
                s.library_search_scope,
            )
        };

        let mut view = Self {
            state,
            installed_only,
            art_cache: HashMap::new(),
            filter,
            sort,
            sort_asc,
            shelf: SmartShelf::All,
            query,
            scope,
            search_input,
            search_query: String::new(),
            save_input,
            saving_filter: false,
            tag_input,
            advanced_open: false,
            banner_controls_open: false,
            clear_save_input: false,
            clear_tag_input: false,
            poster_slider,
            batch_patch_dialog: None,
            focus_handle: cx.focus_handle(),
            cursor: None,
            visible_ids: Vec::new(),
            columns: 1,
            refocus: false,
            _subscriptions: vec![input_sub, save_sub, tag_sub, state_sub, slider_sub],
        };
        view.sync_art(cx);
        view
    }

    /// Loads the remote artwork of the library's games, so custom URL overrides show on
    /// poster, capsule and row art once they decode.
    fn sync_art(&mut self, cx: &mut Context<Self>) {
        let (data_dir, wanted) = {
            let state = self.state.read(cx);
            let data_dir = state.backend.data_dir();
            let media_root = state.backend.media_root();
            let wanted: Vec<String> = state
                .games
                .iter()
                .flat_map(|game| {
                    crate::views::artwork::remote_urls(
                        game,
                        media_root.as_deref(),
                        &crate::views::artwork::CARD_KINDS,
                    )
                })
                .collect();
            (data_dir, wanted)
        };
        for url in wanted {
            if self.art_cache.contains_key(&url) {
                continue;
            }
            self.art_cache.insert(url.clone(), CachedImage::Loading);
            let fetch_url = url.clone();
            let cache_dir = data_dir.clone();
            let weak = cx.entity().downgrade();
            spawn_with_result(
                cx,
                async move {
                    tokio::task::spawn_blocking(move || {
                        crate::image_cache::load_render_image_cached(
                            &fetch_url,
                            cache_dir.as_deref(),
                        )
                    })
                    .await
                    .ok()
                    .flatten()
                },
                move |maybe_image, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        if matches!(this.art_cache.get(&url), Some(CachedImage::Loading)) {
                            this.art_cache.insert(
                                url,
                                maybe_image.map_or(CachedImage::Failed, CachedImage::Ready),
                            );
                            cx.notify();
                        }
                    });
                },
            );
        }
    }

    /// Persists the current main-library filter/sort/query state if this is the main view.
    pub(super) fn persist_view_prefs(&self, cx: &mut Context<Self>) {
        if self.installed_only {
            return;
        }
        let (filter, sort, sort_asc, query, scope) = (
            self.filter,
            self.sort,
            self.sort_asc,
            self.query.clone(),
            self.scope,
        );
        self.state.update(cx, |s, cx| {
            s.library_filter = filter;
            s.library_sort = sort;
            s.library_sort_asc = sort_asc;
            s.library_query = query;
            s.library_search_scope = scope;
            s.persist_prefs();
            cx.notify();
        });
    }

    pub(super) fn clear_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filter = if self.installed_only {
            LibraryFilter::Installed
        } else {
            LibraryFilter::All
        };
        self.shelf = SmartShelf::All;
        self.query.clear();
        self.scope = SearchScope::All;
        self.search_query.clear();
        self.search_input.update(cx, |input, cx| {
            input.set_value("", window, cx);
        });
        self.state.update(cx, |s, cx| s.clear_selection(cx));
        self.persist_view_prefs(cx);
        cx.notify();
    }

    pub(super) fn save_current_filter(&mut self, cx: &mut Context<Self>) {
        let raw_entity = self.save_input.clone();
        let name = raw_entity.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        let mut saved = SavedLibraryFilter::new(name.clone());
        saved.filter = self.filter;
        saved.shelf = self.shelf.clone();
        saved.query = self.query.clone();
        saved.sort = self.sort;
        saved.sort_asc = self.sort_asc;
        saved.search = self.search_query.trim().to_string();
        saved.scope = self.scope;
        self.saving_filter = false;
        self.clear_save_input = true;
        self.state.update(cx, |s, cx| {
            s.save_library_filter(saved, cx);
            s.push_toast(format!("Saved filter: {name}"), ToastTone::Info, cx);
        });
        cx.notify();
    }

    pub(super) fn apply_saved_filter(
        &mut self,
        saved: &SavedLibraryFilter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.filter = saved.filter;
        self.shelf = saved.shelf.clone();
        self.query = saved.query.clone();
        self.sort = saved.sort;
        self.sort_asc = saved.sort_asc;
        self.scope = saved.scope;
        self.search_query = saved.search.clone();
        let text = saved.search.clone();
        self.search_input.update(cx, |input, cx| {
            input.set_value(text, window, cx);
        });
        self.state.update(cx, |s, cx| s.clear_selection(cx));
        self.persist_view_prefs(cx);
        cx.notify();
    }

    pub(super) fn open_batch_patch(&mut self, cx: &mut Context<Self>) {
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|_| {
            batch_patch::BatchPatchDialog::new(
                state,
                std::rc::Rc::new(move |_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.batch_patch_dialog = None;
                        cx.notify();
                    });
                }),
            )
        });
        self.batch_patch_dialog = Some(dlg);
        cx.notify();
    }

    pub(super) fn apply_bulk_tag(&mut self, cx: &mut Context<Self>) {
        let tag = self.tag_input.read(cx).value().trim().to_string();
        if tag.is_empty() {
            return;
        }
        let ids: Vec<Uuid> = self
            .state
            .read(cx)
            .library_selection
            .iter()
            .copied()
            .collect();
        if ids.is_empty() {
            return;
        }
        ops::add_tag_many(&self.state, ids, &tag, cx);
        self.clear_tag_input = true;
        cx.notify();
    }
}

pub(crate) use crate::views::launch_picker::launch_or_stop_game;

impl Render for LibraryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.clear_save_input {
            self.clear_save_input = false;
            self.save_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        if self.clear_tag_input {
            self.clear_tag_input = false;
            self.tag_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        let theme = cx.theme().clone();
        if self.refocus {
            self.refocus = false;
            window.focus(&self.focus_handle, cx);
        }
        let viewport_width: f32 = window.viewport_size().width.into();
        let sidebar_est = if self.state.read(cx).sidebar_collapsed {
            60.0
        } else {
            240.0
        };
        let usable = (viewport_width - sidebar_est - 64.0).max(240.0);
        let scale = self.state.read(cx).poster_scale;
        let grid_columns = ((usable / (178.0 * scale + 16.0 * scale)).floor() as usize).max(1);

        let (body, filtered_count, total_games, visible_ids) = {
            let state = self.state.read(cx);
            let engine_error = state
                .engine_status
                .as_ref()
                .and_then(|s| s.error.as_ref())
                .map(|e| e.message.clone());
            let total_games = state.games.len();
            let conflict_ids: HashSet<Uuid> = state.conflicts.iter().map(|c| c.game_id).collect();
            let media_root = state.backend.media_root();
            let view_mode = state.library_view_mode;
            let poster_scale = state.poster_scale;
            let now = chrono::Utc::now();
            let banner = state.banner_config();
            let pinned = state.pinned_games.clone();
            let selected = state.library_selection.clone();
            let playtime_days = state.playtime_days.clone();
            let shelf = self.shelf.clone();
            let include_hidden =
                self.filter == LibraryFilter::Hidden || shelf == SmartShelf::Hidden;

            let mut filtered = filter::filter_and_sort_games_scoped(
                &state.games,
                &conflict_ids,
                self.filter,
                self.sort,
                &self.search_query,
                self.scope,
                &self.query,
                include_hidden,
            );
            if shelf != SmartShelf::All {
                filtered.retain(|game| shelf.matches(game, pinned.contains(&game.id), now));
            }
            if !self.sort_asc {
                filtered.reverse();
            }
            let filtered_count = filtered.len();
            let visible_ids: Vec<Uuid> = filtered.iter().map(|game| game.id).collect();

            let highlights: HashMap<Uuid, Vec<usize>> = if self.search_query.trim().is_empty()
                || !matches!(self.scope, SearchScope::All | SearchScope::Title)
            {
                HashMap::new()
            } else {
                filtered
                    .iter()
                    .filter_map(|game| {
                        let indices =
                            search::title_highlight_indices(&game.title, &self.search_query);
                        (!indices.is_empty()).then_some((game.id, indices))
                    })
                    .collect()
            };

            let ctx = LibraryRenderCtx {
                conflict_ids: &conflict_ids,
                media_root: media_root.as_deref(),
                art_cache: &self.art_cache,
                state: &self.state,
                theme: &theme,
                highlights: &highlights,
                selected: &selected,
                cursor: self.cursor,
                pinned: &pinned,
                banner,
                playtime_days: &playtime_days,
                now,
            };

            let body: gpui::AnyElement = if let Some(err_msg) = engine_error {
                states::render_error_state(err_msg, &theme, cx).into_any_element()
            } else if total_games == 0 {
                states::render_empty_library(&theme, cx).into_any_element()
            } else if filtered.is_empty() {
                states::render_no_matches(&theme, cx).into_any_element()
            } else {
                match view_mode {
                    LibraryViewMode::Grid => {
                        grid::render_grid(&filtered, &ctx, poster_scale).into_any_element()
                    }
                    LibraryViewMode::Steam => {
                        steam_grid::render_steam_grid(&filtered, &ctx, poster_scale)
                            .into_any_element()
                    }
                    LibraryViewMode::List => list::render_list(&filtered, &ctx).into_any_element(),
                }
            };
            (body, filtered_count, total_games, visible_ids)
        };

        self.visible_ids = visible_ids.clone();
        let view_mode = self.state.read(cx).library_view_mode;
        self.columns = match view_mode {
            LibraryViewMode::Grid => grid_columns,
            _ => 1,
        };
        self.sync_cursor();
        let theme_key = self.state.read(cx).theme_preset as u64;
        let has_cursor = self.cursor.is_some();
        let input_focused = self.input_focused(window, cx);
        let has_selection = !self.state.read(cx).library_selection.is_empty();
        let title = if self.installed_only {
            "Installed"
        } else {
            "Library"
        };
        let header = self.render_header(
            title,
            filtered_count,
            total_games,
            &visible_ids,
            &theme,
            window,
            cx,
        );
        let body_key = ((view_mode as u64) << 24)
            | ((self.filter as u64) << 16)
            | ((self.sort as u64) << 8)
            | theme_key;
        let bulk = if has_selection {
            Some(self.render_bulk_bar(&theme, cx))
        } else {
            None
        };

        div()
            .id("library-keyboard-root")
            .when(!input_focused, |root| root.key_context("LapisLibrary"))
            .track_focus(&self.focus_handle)
            .on_action(
                cx.listener(|this, _: &crate::views::shell::NavUp, window, cx| {
                    this.handle_nav(0, -1, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::views::shell::NavDown, window, cx| {
                    this.handle_nav(0, 1, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::views::shell::NavLeft, window, cx| {
                    this.handle_nav(-1, 0, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::views::shell::NavRight, window, cx| {
                    this.handle_nav(1, 0, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::views::shell::OpenSelected, window, cx| {
                    this.open_cursor(window, cx)
                }),
            )
            .on_action(cx.listener(
                |this, _: &crate::views::shell::TogglePlaySelected, window, cx| {
                    this.toggle_play_cursor(window, cx)
                },
            ))
            .on_action(cx.listener(
                |this, _: &crate::views::shell::ToggleFavoriteSelected, window, cx| {
                    this.toggle_favorite_cursor(window, cx)
                },
            ))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .p(px(24.0))
            .overflow_y_scrollbar()
            .child(header)
            .when_some(bulk, |root, bar| root.child(bar))
            .child(anim::fade_in(
                ("library-body", body_key),
                div().w_full().child(body),
            ))
            .child(
                StatusBar::new().left(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground.opacity(if has_cursor {
                            0.95
                        } else {
                            0.65
                        }))
                        .child(i18n::tr("library.cursor_hint")),
                ),
            )
            .when_some(self.batch_patch_dialog.clone(), |root, dlg| root.child(dlg))
    }
}
