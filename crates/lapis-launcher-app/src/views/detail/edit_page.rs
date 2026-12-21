//! Sidebar-tabbed Edit page for a game: details, artwork, saves/launch, Discord, emulator,
//! and scripts. Keeps the main Game Detail tabs clean (Overview, Achievements, Media & DLC).

use gpui::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Sizable, StyledExt,
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    button::Button,
};
use lapis_domain::GameEntity;

use super::inline_edit::InlineEditState;
use super::{
    GameDetailView, artwork_tab, detail_card, discord_tab, emulator_tab, inline_edit, lucide_icon,
    saves_launch, scripts_tab,
};
use crate::state::Route;

/// Tabs shown in the Edit page sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditTab {
    #[default]
    Details,
    Artwork,
    SavesLaunch,
    Discord,
    Emulator,
    Scripts,
}

impl EditTab {
    pub const ALL: &'static [Self] = &[
        Self::Details,
        Self::Artwork,
        Self::SavesLaunch,
        Self::Discord,
        Self::Emulator,
        Self::Scripts,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Details => "Details",
            Self::Artwork => "Artwork",
            Self::SavesLaunch => "Saves & Launch",
            Self::Discord => "Discord",
            Self::Emulator => "Emulator",
            Self::Scripts => "Scripts",
        }
    }
}

impl GameDetailView {
    /// Opens the Edit page on `tab`, seeding the inline details editor when needed.
    pub(super) fn open_edit_page(
        &mut self,
        tab: EditTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(game) = self.game(cx) else {
            return;
        };
        self.edit_open = true;
        self.edit_tab = tab;
        if tab == EditTab::Details && self.inline_edit.is_none() {
            self.inline_edit = Some(InlineEditState::new(&game, window, cx));
            self.inline_error = None;
        }
        cx.notify();
    }

    pub(super) fn set_edit_tab(
        &mut self,
        tab: EditTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit_tab = tab;
        if tab == EditTab::Details
            && self.inline_edit.is_none()
            && let Some(game) = self.game(cx)
        {
            self.inline_edit = Some(InlineEditState::new(&game, window, cx));
            self.inline_error = None;
        }
        cx.notify();
    }

    pub(super) fn close_edit_page(&mut self, cx: &mut Context<Self>) {
        self.edit_open = false;
        self.edit_tab = EditTab::Details;
        self.inline_edit = None;
        self.inline_error = None;
        cx.notify();
    }
}

pub(super) fn render_edit_page(
    view: &GameDetailView,
    game: &GameEntity,
    accent: Hsla,
    window: &mut Window,
    cx: &mut Context<GameDetailView>,
) -> AnyElement {
    let theme = cx.theme().clone();
    let scale = view.state.read(cx).ui_scale;
    let active = view.edit_tab;
    const ROW_H: f32 = 36.0;
    const ROW_GAP: f32 = 4.0;
    let active_idx = EditTab::ALL.iter().position(|t| *t == active).unwrap_or(0) as f32;
    let indicator_y = crate::anim::slide_to(
        "detail-edit-nav-y",
        active_idx * (ROW_H + ROW_GAP),
        220,
        window,
        cx,
    );

    let mut nav = div().relative().flex().flex_col().gap(px(ROW_GAP)).w_full();
    nav = nav
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(indicator_y))
                .h(px(ROW_H))
                .rounded(px(8.0))
                .bg(theme.colors.sidebar_accent),
        )
        .child(
            div()
                .absolute()
                .left(px(-16.0))
                .top(px(indicator_y))
                .h(px(ROW_H))
                .w(px(3.0))
                .rounded_full()
                .bg(accent),
        );
    for tab in EditTab::ALL {
        let t = *tab;
        let selected = active == t;
        let fg = if selected {
            theme.colors.foreground
        } else {
            theme.colors.muted_foreground
        };
        nav = nav.child(
            div()
                .id(("detail-edit-tab", t as usize))
                .relative()
                .flex()
                .items_center()
                .h(px(ROW_H))
                .px(px(10.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .hover(|s| s.bg(theme.colors.sidebar_accent.opacity(0.45)))
                .active(|s| s.opacity(0.84))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_edit_tab(t, window, cx);
                }))
                .child(
                    div()
                        .text_sm()
                        .font_weight(if selected {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(fg)
                        .child(t.label()),
                ),
        );
    }

    let body: AnyElement = match active {
        EditTab::Details => {
            let advanced = detail_card(theme.colors.secondary, theme.colors.border)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.colors.foreground)
                                .child("Install location & store link"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Change the install folder or relink a canonical store ID."),
                        ),
                )
                .child(
                    div().flex().justify_end().child(
                        Button::new("detail-edit-install-link")
                            .outline()
                            .small()
                            .label("Edit install & store link")
                            .on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.open_edit_dialog(window, cx)
                                }),
                            ),
                    ),
                );
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .w_full()
                .child(inline_edit::render_inline_edit(view, cx))
                .child(advanced)
                .into_any_element()
        }
        EditTab::Artwork => artwork_tab::render_artwork_tab(view, game, cx).into_any_element(),
        EditTab::SavesLaunch => {
            saves_launch::render_saves_launch(view, game, cx).into_any_element()
        }
        EditTab::Discord => discord_tab::render_discord_tab(view, game, cx).into_any_element(),
        EditTab::Emulator => emulator_tab::render_emulator_tab(view, game, cx).into_any_element(),
        EditTab::Scripts => scripts_tab::render_scripts_tab(view, game, cx).into_any_element(),
    };

    let sidebar = div()
        .w(px(220.0 * scale))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .p(px(16.0))
        .border_r_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.sidebar.opacity(0.7))
        .child(
            div()
                .px(px(6.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_base()
                        .font_bold()
                        .text_color(theme.colors.foreground)
                        .child("Edit game"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("Details, artwork & integrations"),
                ),
        )
        .child(
            Button::new("detail-edit-back")
                .outline()
                .small()
                .icon(lucide_icon("icons/arrow-left.svg", 13.0).text_color(theme.colors.foreground))
                .label("Back to game")
                .on_click(cx.listener(|this, _, _, cx| this.close_edit_page(cx))),
        )
        .child(nav);

    let state_crumb = view.state.clone();
    let view_crumb = cx.entity();
    let breadcrumb = Breadcrumb::new()
        .id("detail-edit-breadcrumb")
        .child(BreadcrumbItem::new("Library").on_click(move |_, _, cx| {
            state_crumb.update(cx, |s, cx| s.navigate(Route::Library, cx));
        }))
        .child(
            BreadcrumbItem::new(game.title.clone()).on_click(move |_, _, cx| {
                view_crumb.update(cx, |this, cx| this.close_edit_page(cx));
            }),
        )
        .child(BreadcrumbItem::new("Edit"));

    let content = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().px(px(28.0)).pt(px(18.0)).child(breadcrumb))
        .child(
            div()
                .p(px(28.0))
                .child(div().w_full().max_w(px(880.0)).child(crate::anim::fade_in(
                    ("detail-edit-body", active as u64),
                    body,
                ))),
        );

    div()
        .w_full()
        .flex()
        .flex_row()
        .items_stretch()
        .border_t_1()
        .border_color(theme.colors.border)
        .child(sidebar)
        .child(content)
        .into_any_element()
}
