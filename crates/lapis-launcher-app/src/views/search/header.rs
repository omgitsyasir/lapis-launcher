//! Search header, tag discovery chips, and status notice cards for Discover view.

use gpui::{
    AnyElement, Entity, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    Disableable, Icon, Sizable, Size,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    spinner::Spinner,
    theme::Theme,
};
use lapis_engine::TagCatalog;

use super::SearchView;
use crate::state::{LauncherState, Route};
use crate::widgets::LapisIcon;

/// Renders the top Discover title bar, "Add from disk" hook, and search input bar.
pub(super) fn render_header(
    query_input: &Entity<InputState>,
    results_loading: bool,
    searching_by_tag: bool,
    can_clear: bool,
    state: &Entity<LauncherState>,
    view: &Entity<SearchView>,
    theme: &Theme,
) -> AnyElement {
    let disk_state = state.clone();
    let search_view = view.clone();
    let clear_view = view.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.muted_foreground)
                        .child("Browse genres or search connected metadata catalogs to add games."),
                )
                .child(
                    Button::new("search-add-from-disk")
                        .secondary()
                        .with_size(Size::Small)
                        .icon(Icon::new(LapisIcon::Cartridge))
                        .label("Add from disk")
                        .on_click(move |_, _, cx| {
                            disk_state.update(cx, |s, cx| s.open_add_game(cx));
                        }),
                ),
        )
        .child(
            div()
                .p(px(12.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div().flex_1().min_w_0().child(
                        Input::new(query_input)
                            .prefix(
                                Icon::new(LapisIcon::ArcadeCompass)
                                    .with_size(px(15.0))
                                    .text_color(theme.colors.muted_foreground),
                            )
                            .cleanable(false),
                    ),
                )
                .child(
                    Button::new("search-submit")
                        .primary()
                        .with_size(Size::Small)
                        .icon(Icon::new(LapisIcon::ArcadeCompass))
                        .label("Search")
                        .loading(results_loading && !searching_by_tag)
                        .on_click(move |_, _, cx| {
                            search_view.update(cx, |this, cx| this.submit_search(cx));
                        }),
                )
                .child(
                    Button::new("search-clear")
                        .ghost()
                        .with_size(Size::Small)
                        .label("Clear")
                        .disabled(!can_clear)
                        .on_click(move |_, window, cx| {
                            clear_view.update(cx, |this, cx| this.clear_search(window, cx));
                        }),
                ),
        )
        .into_any_element()
}

/// Renders clickable genre/mood discovery tag chips when a tag catalog is available.
pub(super) fn render_tags(
    tags: Option<&TagCatalog>,
    tags_loading: bool,
    active_tag_id: Option<&str>,
    view: &Entity<SearchView>,
    theme: &Theme,
) -> Option<AnyElement> {
    if tags_loading {
        return Some(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(
                    Spinner::new()
                        .with_size(Size::Small)
                        .color(theme.colors.primary),
                )
                .child("Loading discovery tags…")
                .into_any_element(),
        );
    }

    let catalog = tags?;
    if catalog.groups.is_empty() {
        return None;
    }

    let mut sections = div().flex().flex_col().gap(px(10.0));
    let mut chip_seq = 0usize;
    for group in &catalog.groups {
        if group.tags.is_empty() {
            continue;
        }
        let mut chips = div().flex().flex_wrap().gap(px(8.0));
        for tag in &group.tags {
            let selected = active_tag_id == Some(tag.id.as_str());
            let tag_id = tag.id.clone();
            let tag_name = tag.name.clone();
            let click_view = view.clone();
            let label = match tag.game_count {
                Some(count) => format!("{} ({})", tag.name, format_compact_count(count)),
                None => tag.name.clone(),
            };
            chips = chips.child(
                Button::new(("discover-tag", chip_seq))
                    .with_size(Size::XSmall)
                    .when(selected, |b| b.primary())
                    .when(!selected, |b| b.secondary())
                    .label(label)
                    .on_click(move |_, _, cx| {
                        let id = tag_id.clone();
                        let name = tag_name.clone();
                        click_view.update(cx, |this, cx| this.select_tag(id, name, cx));
                    }),
            );
            chip_seq += 1;
        }
        sections = sections.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.colors.muted_foreground)
                        .child(group.title.clone()),
                )
                .child(chips),
        );
    }
    Some(sections.into_any_element())
}

/// Renders the notice card shown when no metadata provider extension is active.
pub(super) fn render_provider_unavailable(
    state: &Entity<LauncherState>,
    view: &Entity<SearchView>,
    theme: &Theme,
) -> AnyElement {
    let ext_state = state.clone();
    let retry_view = view.clone();
    let actions = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .pt(px(4.0))
        .child(
            Button::new("search-open-extensions")
                .primary()
                .with_size(Size::Small)
                .icon(Icon::new(LapisIcon::ModChip))
                .label("Open Extensions")
                .on_click(move |_, _, cx| {
                    ext_state.update(cx, |s, cx| s.navigate(Route::Extensions, cx));
                }),
        )
        .child(
            Button::new("search-retry-tags")
                .secondary()
                .with_size(Size::Small)
                .label("Retry")
                .on_click(move |_, _, cx| {
                    retry_view.update(cx, |this, cx| this.load_tags(cx));
                }),
        )
        .into_any_element();

    notice_card(
        theme,
        None,
        Some((LapisIcon::ModChip, theme.colors.warning)),
        "No metadata extension active",
        "Enable a metadata provider extension to search the catalog and browse discovery tags.",
        Some(actions),
    )
}

/// Renders a consistent bordered notice card for loading, empty, and error states.
pub(super) fn notice_card(
    theme: &Theme,
    spinner: Option<AnyElement>,
    icon: Option<(LapisIcon, Hsla)>,
    title: impl Into<SharedString>,
    body: impl Into<SharedString>,
    actions: Option<AnyElement>,
) -> AnyElement {
    div()
        .p(px(24.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .children(spinner)
        .when_some(icon, |this, (ic, color)| {
            this.child(Icon::new(ic).with_size(px(24.0)).text_color(color))
        })
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.colors.foreground)
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child(body.into()),
        )
        .children(actions)
        .into_any_element()
}

fn format_compact_count(count: u64) -> String {
    if count >= 1_000 {
        format!("{:.1}k", count as f64 / 1_000.0)
    } else {
        count.to_string()
    }
}
