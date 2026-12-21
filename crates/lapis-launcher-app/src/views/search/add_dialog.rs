//! gpui-kit Dialog asking how a Discover candidate should be added to the library.

use gpui::{
    App, ClickEvent, Entity, InteractiveElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_kit::component::{ActiveTheme, WindowExt, theme::Theme};

use super::SearchView;
use crate::state::LauncherState;

/// How an "Add" choice from Discover should persist the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AddMode {
    /// Add the game as a catalogue entry only (no acquisition or download).
    Catalogue,
    /// Add the game and open the Smart Install wizard to acquire it.
    Acquire,
}

#[allow(clippy::too_many_arguments)]
fn choice(
    id: &'static str,
    title: &'static str,
    desc: &'static str,
    accent: gpui::Hsla,
    theme: &Theme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(px(2.0))
        .w_full()
        .p(px(12.0))
        .rounded(px(9.0))
        .border_1()
        .border_color(accent.opacity(0.4))
        .bg(accent.opacity(0.08))
        .cursor_pointer()
        .hover(move |s| s.border_color(accent).bg(accent.opacity(0.16)))
        .on_click(on_click)
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.colors.foreground)
                .child(title),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(desc),
        )
}

/// Opens the "how do you want to add this game?" dialog for a Discover candidate.
pub(super) fn open_add_dialog(
    window: &mut Window,
    cx: &mut App,
    view: Entity<SearchView>,
    state: Entity<LauncherState>,
    canonical_id: String,
    title: String,
) {
    let dialog_title = SharedString::from(format!("Add {title}"));
    window.open_dialog(cx, move |dialog, _, cx| {
        let theme = cx.theme().clone();
        let accent = theme.colors.primary;

        let v_cat = view.clone();
        let cid_cat = canonical_id.clone();
        let title_cat = title.clone();
        let catalogue = choice(
            "search-add-catalogue",
            "Add to catalogue",
            "Keep it in your library without downloading or installing anything yet.",
            accent,
            &theme,
            move |_, window, cx| {
                window.close_dialog(cx);
                let cid = cid_cat.clone();
                let title = title_cat.clone();
                v_cat.update(cx, |this, cx| {
                    this.add_candidate(cid, title, AddMode::Catalogue, cx)
                });
            },
        );

        let v_acq = view.clone();
        let cid_acq = canonical_id.clone();
        let title_acq = title.clone();
        let acquire = choice(
            "search-add-acquire",
            "Add and acquire",
            "Add it to your library and open the Smart Install wizard to acquire it now.",
            accent,
            &theme,
            move |_, window, cx| {
                window.close_dialog(cx);
                let cid = cid_acq.clone();
                let title = title_acq.clone();
                v_acq.update(cx, |this, cx| this.add_candidate(cid, title, AddMode::Acquire, cx));
            },
        );

        let _ = state;
        dialog
            .title(dialog_title.clone())
            .w(px(450.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!(
                                "Choose how to add \"{title}\" to your library. You can also just view it without adding it."
                            )),
                    )
                    .child(catalogue)
                    .child(acquire),
            )
    });
}
