//! Catalog search candidate grid and library-status action cards.

use std::collections::HashMap;

use gpui::{
    AnyElement, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, div, img, linear_color_stop, linear_gradient,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::GameEntity;
use lapis_engine::{LibraryCandidate, SearchResult};
use uuid::Uuid;

use super::add_dialog::open_add_dialog;
use super::{ArtState, SearchView, header::notice_card};
use crate::state::{LauncherState, Route};
use crate::theme::game_accent_color;
use crate::views::library::filter::game_monogram;
use crate::widgets::{LapisIcon, lucide, status_pill};

/// Renders the catalog search results section (header, empty state, or candidate card grid).
#[allow(clippy::too_many_arguments)]
pub(super) fn render_results(
    results: &SearchResult,
    active_tag_name: Option<&str>,
    games: &[GameEntity],
    adding_canonical_id: Option<&str>,
    art_cache: &HashMap<String, ArtState>,
    view: &Entity<SearchView>,
    state: &Entity<LauncherState>,
    theme: &Theme,
) -> AnyElement {
    let heading: SharedString = match active_tag_name {
        Some(tag) => format!("Tag: {tag}").into(),
        None => "Catalog Results".into(),
    };
    let count_label = match results.candidates.len() {
        1 => "1 title".to_string(),
        n => format!("{n} titles"),
    };

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_lg()
                        .font_semibold()
                        .text_color(theme.colors.foreground)
                        .child(heading),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(count_label),
                ),
        )
        .child(store_pill(results.provider.clone(), theme));

    if results.candidates.is_empty() {
        let empty = notice_card(
            theme,
            None,
            Some((LapisIcon::Cartridge, theme.colors.primary)),
            "No catalog matches found",
            "Try another search query or choose a different discovery tag.",
            None,
        );
        return div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(header)
            .child(empty)
            .into_any_element();
    }

    let mut grid = div().flex().flex_wrap().gap(px(14.0));
    for (idx, item) in results.candidates.iter().enumerate() {
        let library_id = games
            .iter()
            .find(|g| g.canonical_id == item.candidate.canonical_id)
            .map(|g| g.id);
        grid = grid.child(render_candidate_card(
            idx,
            item,
            library_id,
            adding_canonical_id,
            art_cache,
            view,
            state,
            theme,
        ));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(header)
        .child(grid)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_candidate_card(
    idx: usize,
    item: &LibraryCandidate,
    library_id: Option<Uuid>,
    adding_canonical_id: Option<&str>,
    art_cache: &HashMap<String, ArtState>,
    view: &Entity<SearchView>,
    state: &Entity<LauncherState>,
    theme: &Theme,
) -> AnyElement {
    let candidate = &item.candidate;
    let canonical_id = candidate.canonical_id.to_string();
    let is_adding = adding_canonical_id == Some(canonical_id.as_str());
    let any_adding = adding_canonical_id.is_some();
    let art_url = candidate
        .artwork
        .capsule_url
        .as_deref()
        .or(candidate.artwork.header_url.as_deref())
        .or(candidate.artwork.cover_url.as_deref());
    let accent = game_accent_color(&candidate.title, idx as u64);
    let banner: AnyElement = match art_url.and_then(|u| art_cache.get(u)) {
        Some(ArtState::Ready(render_img)) => div()
            .w_full()
            .h(px(148.0))
            .overflow_hidden()
            .bg(theme.colors.background)
            .child(
                img(render_img.clone())
                    .w_full()
                    .h(px(148.0))
                    .object_fit(ObjectFit::Cover),
            )
            .into_any_element(),
        _ => div()
            .w_full()
            .h(px(148.0))
            .bg(accent.opacity(0.18))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .px(px(14.0))
                    .py(px(8.0))
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(accent.opacity(0.45))
                    .bg(theme.colors.overlay.opacity(0.25))
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(accent)
                    .child(game_monogram(&candidate.title)),
            )
            .into_any_element(),
    };

    let summary = candidate
        .short_description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("No catalog summary provided.")
        .to_string();

    let meta_row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(store_pill(candidate.canonical_id.to_string(), theme))
        .when_some(candidate.release_year, |row, year| {
            row.child(
                div()
                    .px(px(7.0))
                    .py(px(2.0))
                    .rounded(px(6.0))
                    .bg(theme.colors.accent)
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .flex_shrink_0()
                    .child(year.to_string()),
            )
        });

    let mut tags_row = div().flex().flex_wrap().gap(px(6.0)).min_w(px(0.0));
    for tag in candidate.tags.iter().take(3) {
        tags_row = tags_row.child(
            div()
                .px(px(7.0))
                .py(px(2.0))
                .rounded(px(5.0))
                .border_1()
                .border_color(accent.opacity(0.35))
                .bg(accent.opacity(0.10))
                .text_xs()
                .text_color(accent)
                .min_w(px(0.0))
                .overflow_hidden()
                .text_ellipsis()
                .child(tag.clone()),
        );
    }

    let view_entity = view.clone();
    let candidate_for_view = candidate.clone();
    let view_btn = Button::new(("search-view-game", idx))
        .outline()
        .with_size(Size::XSmall)
        .label("View")
        .on_click(move |_, _, cx| {
            view_entity.update(cx, |this, cx| {
                this.view_candidate(candidate_for_view.clone(), cx)
            });
        });

    let footer: AnyElement = match library_id {
        Some(game_id) => {
            let nav_state = state.clone();
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(status_pill("In library", theme.colors.success))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(view_btn)
                        .child(
                            Button::new(("search-open-game", idx))
                                .primary()
                                .with_size(Size::XSmall)
                                .label("Open")
                                .on_click(move |_, _, cx| {
                                    nav_state.update(cx, |s, cx| {
                                        s.navigate(Route::GameDetail(game_id), cx)
                                    });
                                }),
                        ),
                )
                .into_any_element()
        }
        None => {
            let view_entity = view.clone();
            let state_entity = state.clone();
            let add_cid = canonical_id;
            let add_title = candidate.title.clone();
            let accent_fg: gpui::Hsla = gpui::rgb(0x050811).into();
            let add_btn = div()
                .id(("search-add-game", idx))
                .flex()
                .items_center()
                .gap(px(5.0))
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(7.0))
                .bg(accent)
                .text_xs()
                .font_medium()
                .text_color(accent_fg)
                .when(!any_adding, |b| {
                    b.cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .on_click(move |_, window, cx| {
                            open_add_dialog(
                                window,
                                cx,
                                view_entity.clone(),
                                state_entity.clone(),
                                add_cid.clone(),
                                add_title.clone(),
                            );
                        })
                })
                .when(any_adding, |b| b.opacity(0.55))
                .child(
                    lucide("icons/plus.svg")
                        .with_size(px(12.0))
                        .text_color(accent_fg),
                )
                .child(if is_adding { "Adding…" } else { "Add" });
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(6.0))
                .child(view_btn)
                .child(add_btn)
                .into_any_element()
        }
    };

    div()
        .w(px(310.0))
        .rounded(px(12.0))
        .overflow_hidden()
        .border_1()
        .border_color(accent.opacity(0.35))
        .bg(theme.colors.secondary)
        .flex()
        .flex_col()
        .hover(move |s| s.border_color(accent))
        .child(
            div().relative().child(banner).child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(48.0))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(theme.colors.overlay.opacity(0.0), 0.0),
                        linear_color_stop(theme.colors.overlay.opacity(0.7), 1.0),
                    )),
            ),
        )
        .child(
            div()
                .flex_1()
                .p(px(14.0))
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(7.0))
                        .min_w(px(0.0))
                        .child(meta_row)
                        .child(
                            div()
                                .min_w(px(0.0))
                                .w_full()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_base()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .child(candidate.title.clone()),
                        )
                        .child(
                            div()
                                .min_w(px(0.0))
                                .w_full()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(summary),
                        )
                        .when(!candidate.tags.is_empty(), |this| this.child(tags_row)),
                )
                .child(footer),
        )
        .into_any_element()
}

fn store_pill(label: impl Into<SharedString>, theme: &Theme) -> impl IntoElement {
    div()
        .px(px(8.0))
        .py(px(2.0))
        .rounded_full()
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.accent)
        .text_xs()
        .text_color(theme.colors.muted_foreground)
        .min_w(px(0.0))
        .overflow_hidden()
        .text_ellipsis()
        .child(label.into())
}
