//! Library toolbar rendering: chips, search, shelves, saved filters, sort, and scale controls.

use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, px,
};
use gpui_kit::component::{
    IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants, Toggle, ToggleGroup},
    input::Input,
    menu::{DropdownMenu, PopupMenuItem},
    slider::{Slider, SliderValue},
    theme::Theme,
};
use uuid::Uuid;

use super::LibraryView;
use super::banner_bar;
use super::filter::{LibraryFilter, LibrarySort, LibraryViewMode};
use super::shelves::{SmartShelf, collect_tag_shelves};
use crate::anim;
use crate::widgets::{count_pill, lucide};

fn chip_style(active: bool, theme: &Theme) -> (gpui::Hsla, gpui::Hsla, gpui::Hsla) {
    if active {
        (
            theme.colors.primary,
            theme.colors.primary.opacity(0.16),
            theme.colors.primary.opacity(0.45),
        )
    } else {
        (
            theme.colors.muted_foreground,
            theme.colors.secondary,
            theme.colors.border,
        )
    }
}

impl LibraryView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_header(
        &self,
        title: &'static str,
        filtered_count: usize,
        total_games: usize,
        visible_ids: &[Uuid],
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let top_row =
            self.render_top_row(title, filtered_count, total_games, visible_ids, theme, cx);
        let filter_row = self.render_filter_row(theme, window, cx);
        let meta_row = self.render_meta_row(theme, cx);
        let shelves_row = self.render_shelves_row(theme, window, cx);
        let scale_row = self.render_scale_and_banner_row(theme, cx);
        let panel = if self.advanced_open {
            Some(self.render_filter_panel(theme, cx))
        } else {
            None
        };

        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w_full()
            .child(top_row)
            .child(filter_row)
            .when_some(meta_row, |col, row| col.child(row))
            .when_some(shelves_row, |col, row| col.child(row))
            .when_some(scale_row, |col, row| col.child(row))
            .when_some(panel, |col, panel| col.child(panel))
    }

    fn render_top_row(
        &self,
        title: &'static str,
        filtered_count: usize,
        total_games: usize,
        visible_ids: &[Uuid],
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let view_mode = self.state.read(cx).library_view_mode;
        let selection_count = self.state.read(cx).library_selection.len();
        let selection = self.state.read(cx).library_selection.clone();
        let all_selected =
            !visible_ids.is_empty() && visible_ids.iter().all(|id| selection.contains(id));
        let visible_owned = visible_ids.to_vec();

        let mode_group = {
            let view_state = self.state.clone();
            let modes = [
                LibraryViewMode::Grid,
                LibraryViewMode::Steam,
                LibraryViewMode::List,
            ];
            ToggleGroup::new("lib-view-mode")
                .segmented()
                .single()
                .with_size(Size::Small)
                .child(
                    Toggle::new("lib-view-grid")
                        .icon(IconName::LayoutDashboard)
                        .tooltip("Poster cards")
                        .checked(view_mode == LibraryViewMode::Grid),
                )
                .child(
                    Toggle::new("lib-view-steam")
                        .icon(IconName::GalleryVerticalEnd)
                        .tooltip("Steam-style landscape banners")
                        .checked(view_mode == LibraryViewMode::Steam),
                )
                .child(
                    Toggle::new("lib-view-list")
                        .icon(IconName::Menu)
                        .tooltip("Compact list")
                        .checked(view_mode == LibraryViewMode::List),
                )
                .on_click(move |states: &Vec<bool>, _, cx| {
                    if let Some(idx) = states.iter().position(|checked| *checked)
                        && let Some(mode) = modes.get(idx).copied()
                    {
                        view_state.update(cx, |s, cx| s.set_library_view_mode(mode, cx));
                    }
                })
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(10.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_base()
                            .font_semibold()
                            .text_color(theme.colors.foreground)
                            .child(title),
                    )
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
                    .flex_wrap()
                    .justify_end()
                    .gap(px(8.0))
                    .child({
                        let weak = cx.entity().downgrade();
                        let current = self.sort;
                        Button::new("lib-sort")
                            .outline()
                            .with_size(Size::Small)
                            .icon(IconName::ChevronsUpDown)
                            .label(format!("Sort: {}", current.label()))
                            .dropdown_menu(move |mut menu, _, _| {
                                for sort in LibrarySort::ALL.iter().copied() {
                                    let weak = weak.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(sort.label())
                                            .checked(current == sort)
                                            .on_click(move |_, _, cx| {
                                                let _ = weak.update(cx, |this, cx| {
                                                    this.sort = sort;
                                                    this.persist_view_prefs(cx);
                                                    cx.notify();
                                                });
                                            }),
                                    );
                                }
                                menu
                            })
                    })
                    .child(
                        Button::new("lib-sort-dir")
                            .outline()
                            .with_size(Size::Small)
                            .tooltip("Toggle sort direction")
                            .label(if self.sort_asc {
                                "\u{2191}"
                            } else {
                                "\u{2193}"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sort_asc = !this.sort_asc;
                                this.persist_view_prefs(cx);
                                cx.notify();
                            })),
                    )
                    .when(total_games > 0, |row| {
                        row.child(
                            Button::new("lib-select-all")
                                .outline()
                                .with_size(Size::Small)
                                .tooltip("Select all visible games")
                                .icon(lucide("icons/square-check.svg"))
                                .label(if all_selected {
                                    "Clear".to_string()
                                } else if selection_count > 0 {
                                    format!("{selection_count} selected")
                                } else {
                                    "Select".to_string()
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if all_selected {
                                        this.state.update(cx, |s, cx| s.clear_selection(cx));
                                    } else {
                                        this.state.update(cx, |s, cx| {
                                            s.set_selection(visible_owned.clone(), cx)
                                        });
                                    }
                                })),
                        )
                    })
                    .child(mode_group)
                    .when(view_mode != LibraryViewMode::List, |row| {
                        let open = self.banner_controls_open;
                        let icon_color = if open {
                            theme.colors.primary
                        } else {
                            theme.colors.muted_foreground
                        };
                        row.child(
                            div()
                                .id("lib-display-toggle")
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(3.0))
                                .h(px(24.0))
                                .px(px(7.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(if open {
                                    theme.colors.primary.opacity(0.55)
                                } else {
                                    theme.colors.border
                                })
                                .bg(if open {
                                    theme.colors.primary.opacity(0.16)
                                } else {
                                    theme.colors.secondary
                                })
                                .cursor_pointer()
                                .hover(|s| s.border_color(theme.colors.primary.opacity(0.7)))
                                .tooltip(|window, cx| {
                                    gpui_kit::component::tooltip::Tooltip::new("Display options")
                                        .build(window, cx)
                                })
                                .child(
                                    lucide("icons/image.svg")
                                        .with_size(px(13.0))
                                        .text_color(icon_color),
                                )
                                .child(
                                    lucide(if open {
                                        "icons/chevron-right.svg"
                                    } else {
                                        "icons/chevron-left.svg"
                                    })
                                    .with_size(px(12.0))
                                    .text_color(icon_color),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.banner_controls_open = !this.banner_controls_open;
                                    cx.notify();
                                })),
                        )
                    })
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
            )
    }

    fn render_filter_row(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut chips = div().flex().items_center().flex_wrap().gap(px(6.0));
        for chip in LibraryFilter::ALL.iter().copied() {
            let active = self.filter == chip;
            let (fg, bg, border) = chip_style(active, theme);
            let idx = chip as usize;
            let fg = crate::anim::animate_color(format!("lib-chip-fg-{idx}"), fg, 180, window, cx);
            let bg = crate::anim::animate_color(format!("lib-chip-bg-{idx}"), bg, 180, window, cx);
            let border = crate::anim::animate_color(
                format!("lib-chip-border-{idx}"),
                border,
                180,
                window,
                cx,
            );
            chips = chips.child(
                div()
                    .id(("lib-chip", idx))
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
                    .hover(|s| s.border_color(theme.colors.primary.opacity(0.65)))
                    .active(|s| s.opacity(0.82))
                    .child(chip.label())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter = if this.filter == chip {
                            if this.installed_only {
                                LibraryFilter::Installed
                            } else {
                                LibraryFilter::All
                            }
                        } else {
                            chip
                        };
                        this.refocus = true;
                        this.persist_view_prefs(cx);
                        cx.notify();
                    })),
            );
        }
        if self.filter == LibraryFilter::Hidden {
            chips = chips.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Hidden games are only shown here; unhide from the card menu."),
            );
        }

        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(10.0))
            .w_full()
            .child(div().flex_1().min_w_0().child(chips))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .flex_shrink_0()
                    .child(
                        div().w(px(240.0)).max_w_full().child(
                            Input::new(&self.search_input)
                                .prefix(IconName::Search)
                                .cleanable(true),
                        ),
                    )
                    .child({
                        let weak = cx.entity().downgrade();
                        let current = self.scope;
                        Button::new("lib-search-scope")
                            .outline()
                            .with_size(Size::Small)
                            .tooltip("Search fields")
                            .label(current.label())
                            .dropdown_menu(move |mut menu, _, _| {
                                for scope in super::search::SearchScope::ALL.iter().copied() {
                                    let weak = weak.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(scope.label())
                                            .checked(current == scope)
                                            .on_click(move |_, _, cx| {
                                                let _ = weak.update(cx, |this, cx| {
                                                    this.scope = scope;
                                                    this.persist_view_prefs(cx);
                                                    cx.notify();
                                                });
                                            }),
                                    );
                                }
                                menu
                            })
                    }),
            )
    }

    fn render_meta_row(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let state = self.state.read(cx);
        let recents = state.library_search_recents.clone();
        let saved_filters = state.saved_library_filters.clone();
        let advanced_count = self.query.active_count();
        let show_recents = self.search_query.trim().is_empty() && !recents.is_empty();
        let has_saved_or_recents = !saved_filters.is_empty() || show_recents;
        let has_active = self.filter != LibraryFilter::All
            || self.shelf != SmartShelf::All
            || advanced_count > 0
            || !self.search_query.trim().is_empty()
            || self.scope != super::search::SearchScope::All;

        let mut left = div().flex().items_center().flex_wrap().gap(px(6.0));
        if !saved_filters.is_empty() {
            left = left.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Saved:"),
            );
            for (idx, saved) in saved_filters.iter().enumerate() {
                let saved_for_click = saved.clone();
                let saved_id = saved.id.clone();
                left = left.child(
                    div()
                        .id(("lib-saved", idx))
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .px(px(9.0))
                        .py(px(3.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.secondary)
                        .text_xs()
                        .text_color(theme.colors.foreground)
                        .cursor_pointer()
                        .hover(|s| s.border_color(theme.colors.primary.opacity(0.6)))
                        .child(format!("\u{2605} {}", saved.name))
                        .child(
                            div()
                                .id(("lib-saved-x", idx))
                                .ml(px(2.0))
                                .text_color(theme.colors.muted_foreground)
                                .cursor_pointer()
                                .hover(|s| s.text_color(theme.colors.danger))
                                .child("\u{00d7}")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    let id = saved_id.clone();
                                    this.state
                                        .update(cx, |s, cx| s.remove_library_filter(&id, cx));
                                })),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_saved_filter(&saved_for_click, window, cx);
                        })),
                );
            }
        }
        if show_recents {
            left = left.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Recent:"),
            );
            for (idx, recent) in recents.iter().enumerate() {
                let query = recent.clone();
                left = left.child(
                    div()
                        .id(("lib-recent", idx))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(6.0))
                        .bg(theme.colors.secondary)
                        .border_1()
                        .border_color(theme.colors.border)
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .cursor_pointer()
                        .hover(|s| s.text_color(theme.colors.foreground))
                        .child(recent.clone())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.search_query = query.clone();
                            let value = query.clone();
                            this.search_input.update(cx, |input, cx| {
                                input.set_value(value, window, cx);
                            });
                            cx.notify();
                        })),
                );
            }
        }

        let mut right = div().flex().items_center().flex_wrap().gap(px(6.0));
        if has_active {
            right = right.child(
                Button::new("lib-reset-filters")
                    .ghost()
                    .with_size(Size::Small)
                    .icon(IconName::Close)
                    .label("Reset")
                    .tooltip("Clear all filters, shelves, and search")
                    .on_click(cx.listener(|this, _, window, cx| this.clear_filters(window, cx))),
            );
        }
        right = right.child(
            Button::new("lib-advanced-toggle")
                .map(|b| {
                    if self.advanced_open || advanced_count > 0 {
                        b.primary()
                    } else {
                        b.outline()
                    }
                })
                .with_size(Size::Small)
                .icon(lucide("icons/sliders-horizontal.svg"))
                .label(if advanced_count > 0 {
                    format!("Filters ({advanced_count})")
                } else {
                    "Filters".to_string()
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.advanced_open = !this.advanced_open;
                    cx.notify();
                })),
        );
        if self.saving_filter {
            right = right
                .child(
                    div()
                        .w(px(190.0))
                        .child(Input::new(&self.save_input).cleanable(false)),
                )
                .child(
                    Button::new("lib-save-filter-confirm")
                        .primary()
                        .with_size(Size::Small)
                        .label("Save")
                        .on_click(cx.listener(|this, _, _, cx| this.save_current_filter(cx))),
                )
                .child(
                    Button::new("lib-save-filter-cancel")
                        .ghost()
                        .with_size(Size::Small)
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.saving_filter = false;
                            cx.notify();
                        })),
                );
        } else {
            right = right.child(
                Button::new("lib-save-filter")
                    .outline()
                    .with_size(Size::Small)
                    .icon(lucide("icons/bookmark.svg"))
                    .label("Save filter")
                    .tooltip("Save the current filter, shelf, search, and sort as a smart filter")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.saving_filter = true;
                        this.save_input
                            .update(cx, |input, cx| input.set_value("", window, cx));
                        cx.notify();
                    })),
            );
        }

        if !has_saved_or_recents && !has_active && !self.saving_filter && !self.advanced_open {
            return None;
        }
        Some(
            div()
                .flex()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap(px(8.0))
                .w_full()
                .child(div().flex_1().min_w_0().child(left))
                .child(right),
        )
    }

    fn render_shelves_row(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let games = self.state.read(cx).games.clone();
        let tag_shelves = collect_tag_shelves(&games);
        let mut row = div().flex().items_center().flex_wrap().gap(px(6.0));

        for (idx, shelf) in SmartShelf::BUILTIN.iter().enumerate() {
            let active = &self.shelf == shelf;
            let (fg, bg, border) = chip_style(active, theme);
            let fg = crate::anim::animate_color(format!("lib-shelf-fg-{idx}"), fg, 180, window, cx);
            let bg = crate::anim::animate_color(format!("lib-shelf-bg-{idx}"), bg, 180, window, cx);
            let border = crate::anim::animate_color(
                format!("lib-shelf-border-{idx}"),
                border,
                180,
                window,
                cx,
            );
            let target = shelf.clone();
            row = row.child(
                div()
                    .id(("lib-shelf-smart", idx))
                    .px(px(9.0))
                    .py(px(3.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_xs()
                    .font_medium()
                    .text_color(fg)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.colors.primary.opacity(0.65)))
                    .active(|s| s.opacity(0.82))
                    .child(shelf.label())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.shelf = if this.shelf == target {
                            SmartShelf::All
                        } else {
                            target.clone()
                        };
                        this.refocus = true;
                        cx.notify();
                    })),
            );
        }
        if !tag_shelves.is_empty() {
            row = row.child(
                div()
                    .w(px(1.0))
                    .h(px(16.0))
                    .mx(px(2.0))
                    .bg(theme.colors.border),
            );
        }
        for (idx, name) in tag_shelves.iter().take(20).enumerate() {
            let active = self.shelf == SmartShelf::Tag(name.clone());
            let (fg, bg, border) = chip_style(active, theme);
            let fg = crate::anim::animate_color(format!("lib-tag-fg-{idx}"), fg, 180, window, cx);
            let bg = crate::anim::animate_color(format!("lib-tag-bg-{idx}"), bg, 180, window, cx);
            let border = crate::anim::animate_color(
                format!("lib-tag-border-{idx}"),
                border,
                180,
                window,
                cx,
            );
            let target = SmartShelf::Tag(name.clone());
            row = row.child(
                div()
                    .id(("lib-shelf-tag", idx))
                    .px(px(9.0))
                    .py(px(3.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_xs()
                    .text_color(fg)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.colors.primary.opacity(0.65)))
                    .active(|s| s.opacity(0.82))
                    .child(name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.shelf = if this.shelf == target {
                            SmartShelf::All
                        } else {
                            target.clone()
                        };
                        this.refocus = true;
                        cx.notify();
                    })),
            );
        }
        Some(row)
    }

    fn render_scale_and_banner_row(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let (view_mode, banner) = {
            let state = self.state.read(cx);
            (state.library_view_mode, state.banner_config())
        };
        if !self.banner_controls_open || view_mode == LibraryViewMode::List {
            return None;
        }
        let mut row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(14.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(if view_mode == LibraryViewMode::Steam {
                                "Banner size"
                            } else {
                                "Poster size"
                            }),
                    )
                    .child(self.render_poster_scale(theme, cx)),
            );
        if view_mode == LibraryViewMode::Steam {
            row = row.child(banner_bar::render_banner_controls(
                &self.state,
                banner,
                theme,
            ));
        }
        let panel = div()
            .w_full()
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.secondary.opacity(0.45))
            .child(row);
        Some(div().w_full().child(anim::enter_right(
            ("lib-display-panel", view_mode as u64),
            panel,
        )))
    }

    fn render_poster_scale(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let poster_scale = self.state.read(cx).poster_scale;
        let pct = format!("{}%", (poster_scale * 100.0).round() as i32);
        div()
            .flex()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .gap(px(4.0))
            .px(px(8.0))
            .py(px(4.0))
            .rounded_full()
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.secondary)
            .child(
                Button::new("lib-poster-minus")
                    .ghost()
                    .with_size(Size::XSmall)
                    .label("\u{2212}")
                    .tooltip("Smaller")
                    .on_click(cx.listener(|this, _, window, cx| {
                        let next = crate::prefs::clamp_poster_scale(
                            this.state.read(cx).poster_scale - 0.05,
                        );
                        this.state.update(cx, |s, cx| s.set_poster_scale(next, cx));
                        this.poster_slider.update(cx, |slider, cx| {
                            slider.set_value(SliderValue::Single(next), window, cx)
                        });
                    })),
            )
            .child(
                div().w(px(140.0)).flex_shrink_0().child(
                    Slider::new(&self.poster_slider)
                        .horizontal()
                        .accessibility_label("Poster size"),
                ),
            )
            .child(
                Button::new("lib-poster-plus")
                    .ghost()
                    .with_size(Size::XSmall)
                    .label("+")
                    .tooltip("Larger")
                    .on_click(cx.listener(|this, _, window, cx| {
                        let next = crate::prefs::clamp_poster_scale(
                            this.state.read(cx).poster_scale + 0.05,
                        );
                        this.state.update(cx, |s, cx| s.set_poster_scale(next, cx));
                        this.poster_slider.update(cx, |slider, cx| {
                            slider.set_value(SliderValue::Single(next), window, cx)
                        });
                    })),
            )
            .child(
                div()
                    .w(px(50.0))
                    .flex_shrink_0()
                    .text_right()
                    .text_sm()
                    .font_medium()
                    .text_color(theme.colors.foreground)
                    .child(pct),
            )
    }
}
