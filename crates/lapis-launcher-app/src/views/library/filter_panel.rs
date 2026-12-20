//! Collapsible advanced filter builder for the Library view.

use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use gpui_kit::component::{
    IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};

use super::LibraryView;
use super::query::{LibraryQuery, STATE_FACETS, toggle_facet};

const PLAY_TIME_PRESETS: &[(&str, Option<u64>, Option<u64>)] = &[
    ("Unplayed", None, Some(0)),
    ("< 1h", None, Some(3_599)),
    ("1\u{2013}10h", Some(3_600), Some(36_000)),
    ("10\u{2013}100h", Some(36_000), Some(360_000)),
    ("100h+", Some(360_000), None),
];

const YEAR_PRESETS: &[(&str, Option<i32>, Option<i32>)] = &[
    ("2024+", Some(2024), None),
    ("2020+", Some(2020), None),
    ("2015\u{2013}2019", Some(2015), Some(2019)),
    ("2010\u{2013}2014", Some(2010), Some(2014)),
    ("Pre-2010", None, Some(2009)),
];

const SIZE_PRESETS: &[(&str, Option<u64>, Option<u64>)] = &[
    ("< 1 GB", None, Some(1_000_000_000)),
    ("1\u{2013}10 GB", Some(1_000_000_000), Some(10_000_000_000)),
    (
        "10\u{2013}50 GB",
        Some(10_000_000_000),
        Some(50_000_000_000),
    ),
    ("50 GB+", Some(50_000_000_000), None),
];

impl LibraryView {
    pub(super) fn update_query(
        &mut self,
        cx: &mut Context<Self>,
        mutate: impl FnOnce(&mut LibraryQuery),
    ) {
        mutate(&mut self.query);
        let query = self.query.clone();
        self.state
            .update(cx, |s, cx| s.set_library_query(query, cx));
        cx.notify();
    }

    pub(super) fn render_filter_panel(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let facets = {
            let state = self.state.read(cx);
            super::query::LibraryFacets::collect(&state.games)
        };

        let mut panel = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w_full()
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.secondary.opacity(0.55));

        let mut toggles = div().flex().items_center().flex_wrap().gap(px(6.0));
        let fav_active = self.query.favorites_only;
        toggles = toggles.child(
            facet_chip("filter-fav", 0, "Favorites only", fav_active, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    let next = !this.query.favorites_only;
                    this.update_query(cx, |q| q.favorites_only = next);
                },
            )),
        );
        let unplayed_active = self.query.unplayed_only;
        toggles = toggles.child(
            facet_chip(
                "filter-unplayed",
                0,
                "Unplayed only",
                unplayed_active,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let next = !this.query.unplayed_only;
                this.update_query(cx, |q| q.unplayed_only = next);
            })),
        );
        let has_query = !self.query.is_empty();
        if has_query {
            toggles = toggles.child(
                Button::new("lib-clear-advanced")
                    .ghost()
                    .with_size(Size::XSmall)
                    .icon(IconName::Close)
                    .label("Clear advanced filters")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.update_query(cx, |q| q.clear());
                    })),
            );
        }
        panel = panel.child(section_row("Quick", theme, toggles));

        // State facets.
        let mut states = div().flex().items_center().flex_wrap().gap(px(6.0));
        for (idx, (key, label)) in STATE_FACETS.iter().enumerate() {
            let active = self
                .query
                .states
                .iter()
                .any(|s| s.eq_ignore_ascii_case(key));
            let key_owned = (*key).to_string();
            states = states.child(
                facet_chip("filter-state", idx, label, active, theme).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let value = key_owned.clone();
                        this.update_query(cx, |q| toggle_facet(&mut q.states, &value));
                    },
                )),
            );
        }
        panel = panel.child(section_row("State", theme, states));

        panel = panel.child(self.render_facet_group(
            "filter-genre",
            "Genre",
            theme,
            cx,
            &facets.genres,
            &self.query.genres,
            |q| &mut q.genres,
            24,
        ));
        panel = panel.child(self.render_facet_group(
            "filter-tag",
            "Tag",
            theme,
            cx,
            &facets.tags,
            &self.query.tags,
            |q| &mut q.tags,
            24,
        ));
        panel = panel.child(self.render_facet_group(
            "filter-developer",
            "Developer",
            theme,
            cx,
            &facets.developers,
            &self.query.developers,
            |q| &mut q.developers,
            16,
        ));
        panel = panel.child(self.render_facet_group(
            "filter-publisher",
            "Publisher",
            theme,
            cx,
            &facets.publishers,
            &self.query.publishers,
            |q| &mut q.publishers,
            16,
        ));
        if !facets.platforms.is_empty() {
            panel = panel.child(self.render_facet_group(
                "filter-platform",
                "Platform",
                theme,
                cx,
                &facets.platforms,
                &self.query.platforms,
                |q| &mut q.platforms,
                12,
            ));
        }

        // Playtime presets.
        let mut playtime = div().flex().items_center().flex_wrap().gap(px(6.0));
        let current_playtime = (self.query.min_playtime_secs, self.query.max_playtime_secs);
        for (idx, (label, min, max)) in PLAY_TIME_PRESETS.iter().enumerate() {
            let active = current_playtime == (*min, *max);
            let (min, max) = (*min, *max);
            playtime = playtime.child(
                facet_chip("filter-playtime", idx, label, active, theme).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let clear = this.query.min_playtime_secs == min
                            && this.query.max_playtime_secs == max;
                        this.update_query(cx, |q| {
                            q.min_playtime_secs = if clear { None } else { min };
                            q.max_playtime_secs = if clear { None } else { max };
                        });
                    },
                )),
            );
        }
        panel = panel.child(section_row("Playtime", theme, playtime));

        // Release year presets.
        let mut years = div().flex().items_center().flex_wrap().gap(px(6.0));
        let current_year = (self.query.year_from, self.query.year_to);
        for (idx, (label, from, to)) in YEAR_PRESETS.iter().enumerate() {
            let active = current_year == (*from, *to);
            let (from, to) = (*from, *to);
            years = years.child(
                facet_chip("filter-year", idx, label, active, theme).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let clear = this.query.year_from == from && this.query.year_to == to;
                        this.update_query(cx, |q| {
                            q.year_from = if clear { None } else { from };
                            q.year_to = if clear { None } else { to };
                        });
                    },
                )),
            );
        }
        panel = panel.child(section_row("Release year", theme, years));

        // Size presets.
        let mut sizes = div().flex().items_center().flex_wrap().gap(px(6.0));
        let current_size = (self.query.min_size_bytes, self.query.max_size_bytes);
        for (idx, (label, min, max)) in SIZE_PRESETS.iter().enumerate() {
            let active = current_size == (*min, *max);
            let (min, max) = (*min, *max);
            sizes = sizes.child(
                facet_chip("filter-size", idx, label, active, theme).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let clear =
                            this.query.min_size_bytes == min && this.query.max_size_bytes == max;
                        this.update_query(cx, |q| {
                            q.min_size_bytes = if clear { None } else { min };
                            q.max_size_bytes = if clear { None } else { max };
                        });
                    },
                )),
            );
        }
        panel = panel.child(section_row("Size on disk", theme, sizes));

        panel
    }

    #[allow(clippy::too_many_arguments)]
    fn render_facet_group(
        &self,
        tag: &'static str,
        title: &'static str,
        theme: &Theme,
        cx: &mut Context<Self>,
        values: &[String],
        selected: &[String],
        pick: fn(&mut LibraryQuery) -> &mut Vec<String>,
        limit: usize,
    ) -> Div {
        let mut row = div().flex().items_center().flex_wrap().gap(px(6.0));
        if values.is_empty() {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("No metadata in library"),
            );
        }
        for (idx, value) in values.iter().take(limit).enumerate() {
            let active = selected.iter().any(|s| s.eq_ignore_ascii_case(value));
            let value_owned = value.clone();
            row = row.child(
                facet_chip(tag, idx, value, active, theme).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let value = value_owned.clone();
                        this.update_query(cx, |q| toggle_facet(pick(q), &value));
                    },
                )),
            );
        }
        if values.len() > limit {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(format!("+{} more", values.len() - limit)),
            );
        }
        section_row(title, theme, row)
    }
}

fn section_row(label: &'static str, theme: &Theme, content: Div) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(8.0))
        .child(
            div()
                .w(px(96.0))
                .flex_shrink_0()
                .pt(px(3.0))
                .text_xs()
                .font_medium()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(div().flex_1().min_w_0().child(content))
}

fn facet_chip(
    tag: &'static str,
    idx: usize,
    label: &str,
    active: bool,
    theme: &Theme,
) -> gpui::Stateful<Div> {
    div()
        .id((tag, idx))
        .px(px(9.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(if active {
            theme.colors.primary.opacity(0.55)
        } else {
            theme.colors.border
        })
        .bg(if active {
            theme.colors.primary.opacity(0.16)
        } else {
            theme.colors.secondary
        })
        .text_xs()
        .text_color(if active {
            theme.colors.primary
        } else {
            theme.colors.muted_foreground
        })
        .cursor_pointer()
        .hover(|s| s.border_color(theme.colors.primary.opacity(0.6)))
        .child(label.to_string())
}
