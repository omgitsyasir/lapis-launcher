//! Multi-select bulk action bar for the Library view.

use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use gpui_kit::component::{
    IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};
use lapis_domain::EffectiveDetails;

use super::filter::is_installed_state;
use super::{LibraryView, ops};
use crate::routes::ToastTone;
use crate::widgets::lucide;

impl LibraryView {
    pub(super) fn render_bulk_bar(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let state = self.state.read(cx);
        let ids: Vec<uuid::Uuid> = state.library_selection.iter().copied().collect();
        let selected_games: Vec<_> = state.games.iter().filter(|g| ids.contains(&g.id)).collect();
        let count = selected_games.len();
        let all_favorites = !selected_games.is_empty()
            && selected_games
                .iter()
                .all(|g| EffectiveDetails::of(g).favorite);
        let all_hidden = !selected_games.is_empty()
            && selected_games
                .iter()
                .all(|g| EffectiveDetails::of(g).hidden);
        let all_pinned = !selected_games.is_empty()
            && selected_games
                .iter()
                .all(|g| state.pinned_games.contains(&g.id));
        let any_installed = selected_games.iter().any(|g| is_installed_state(g.state));
        let any_installable = selected_games.iter().any(|g| {
            !is_installed_state(g.state)
                && g.sources.iter().any(|s| {
                    matches!(
                        s.kind,
                        lapis_domain::GameSourceKind::Depot | lapis_domain::GameSourceKind::Server
                    )
                })
        });
        let _ = state;

        let fav_ids = ids.clone();
        let hide_ids = ids.clone();
        let pin_ids = ids.clone();
        let install_ids = ids.clone();
        let uninstall_ids = ids.clone();
        let refresh_ids = ids.clone();

        let mut actions = div().flex().items_center().flex_wrap().gap(px(6.0));
        actions = actions
            .child(
                Button::new("bulk-fav")
                    .outline()
                    .with_size(Size::Small)
                    .icon(IconName::Star)
                    .label(if all_favorites {
                        "Unfavorite"
                    } else {
                        "Favorite"
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        ops::set_favorite_many(&this.state, fav_ids.clone(), !all_favorites, cx);
                    })),
            )
            .child(
                Button::new("bulk-pin")
                    .outline()
                    .with_size(Size::Small)
                    .icon(lucide("icons/pin.svg"))
                    .label(if all_pinned { "Unpin" } else { "Pin" })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let ids = pin_ids.clone();
                        let unpin = all_pinned;
                        this.state.update(cx, |s, cx| {
                            for id in &ids {
                                if unpin {
                                    s.pinned_games.remove(id);
                                } else {
                                    s.pinned_games.insert(*id);
                                }
                            }
                            s.persist_prefs();
                            s.push_toast(
                                if unpin {
                                    format!("Unpinned {} game(s)", ids.len())
                                } else {
                                    format!("Pinned {} game(s)", ids.len())
                                },
                                ToastTone::Info,
                                cx,
                            );
                            cx.notify();
                        });
                    })),
            )
            .child(
                Button::new("bulk-hide")
                    .outline()
                    .with_size(Size::Small)
                    .icon(if all_hidden {
                        IconName::Eye
                    } else {
                        IconName::EyeOff
                    })
                    .label(if all_hidden { "Unhide" } else { "Hide" })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        ops::set_hidden_many(&this.state, hide_ids.clone(), !all_hidden, cx);
                    })),
            )
            .when(any_installable, |row| {
                row.child(
                    Button::new("bulk-install")
                        .outline()
                        .with_size(Size::Small)
                        .icon(lucide("icons/download.svg"))
                        .label("Install")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            ops::install_many(&this.state, install_ids.clone(), cx);
                        })),
                )
            })
            .when(any_installed, |row| {
                row.child(
                    Button::new("bulk-uninstall")
                        .outline()
                        .with_size(Size::Small)
                        .icon(lucide("icons/trash.svg"))
                        .label("Uninstall")
                        .tooltip("Remove installed files (saves and records are kept)")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            ops::uninstall_many(&this.state, uninstall_ids.clone(), cx);
                        })),
                )
            })
            .child(
                Button::new("bulk-steamless")
                    .outline()
                    .with_size(Size::Small)
                    .icon(lucide("icons/mod-chip.svg"))
                    .label("Steamless")
                    .tooltip("Batch enable and run the Steamless processor with optional flags on the selected installed games")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_batch_patch(cx);
                    })),
            )
            .child(
                Button::new("bulk-refresh")
                    .outline()
                    .with_size(Size::Small)
                    .icon(IconName::RefreshCw)
                    .label("Refresh")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        ops::refresh_metadata_many(&this.state, refresh_ids.clone(), cx);
                    })),
            );

        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(10.0))
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.primary.opacity(0.45))
            .bg(theme.colors.primary.opacity(0.08))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(theme.colors.primary)
                            .child(format!("{count} selected")),
                    )
                    .child(
                        div()
                            .id("bulk-tag-wrap")
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .on_click(|_, _, cx| cx.stop_propagation())
                            .child(
                                div()
                                    .w(px(150.0))
                                    .child(Input::new(&self.tag_input).cleanable(false)),
                            )
                            .child(
                                Button::new("bulk-tag-add")
                                    .outline()
                                    .with_size(Size::Small)
                                    .icon(lucide("icons/tag-plus.svg"))
                                    .label("Add tag")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.apply_bulk_tag(cx);
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(actions)
                    .child(
                        Button::new("bulk-clear")
                            .ghost()
                            .with_size(Size::Small)
                            .icon(IconName::Close)
                            .label("Clear")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.update(cx, |s, cx| s.clear_selection(cx));
                            })),
                    ),
            )
    }
}
