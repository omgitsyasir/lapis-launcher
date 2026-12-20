//! Inline details editor on the Overview tab: title, description, tags, release date,
//! developers, publishers and custom links, saved through `set_title` / `set_user_details`.

use chrono::NaiveDate;
use gpui::{
    AppContext, Context, Div, Entity, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState, Textarea, TextareaState},
};
use lapis_domain::{EffectiveDetails, GameEntity, GameLink};

use super::dialogs::make_input;
use super::{GameDetailView, detail_card, lucide_icon};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;

struct LinkRow {
    label: Entity<InputState>,
    url: Entity<InputState>,
}

/// All inputs of the inline details editor plus the values it opened with.
pub(crate) struct InlineEditState {
    title: Entity<InputState>,
    description: Entity<TextareaState>,
    tags: Entity<InputState>,
    release_date: Entity<InputState>,
    developers: Entity<InputState>,
    publishers: Entity<InputState>,
    links: Vec<LinkRow>,
    orig_title: String,
    orig_description: String,
    orig_tags: String,
    orig_date: String,
    orig_developers: String,
    orig_publishers: String,
    orig_links: Vec<GameLink>,
}

fn make_textarea(
    initial: &str,
    window: &mut Window,
    cx: &mut Context<GameDetailView>,
) -> Entity<TextareaState> {
    let text = initial.to_owned();
    cx.new(|cx| {
        let mut state = TextareaState::new(window, cx);
        state.set_placeholder("Game description", window, cx);
        if !text.is_empty() {
            state.set_value(text, window, cx);
        }
        state
    })
}

impl InlineEditState {
    fn new(game: &GameEntity, window: &mut Window, cx: &mut Context<GameDetailView>) -> Self {
        let eff = EffectiveDetails::of(game);
        let title = game.title.clone();
        let description = eff.description.clone().unwrap_or_default();
        let tags = eff.tags.join(", ");
        let date = eff
            .released_on
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        let developers = eff.developers.join(", ");
        let publishers = eff.publishers.join(", ");
        let existing_links = game.user.links.clone();
        let mut links = Vec::new();
        for link in &existing_links {
            links.push(LinkRow {
                label: make_input("Link label", &link.label, window, cx),
                url: make_input("https://…", &link.url, window, cx),
            });
        }
        for _ in 0..(existing_links.len().max(2) + 1 - existing_links.len()) {
            links.push(LinkRow {
                label: make_input("Link label", "", window, cx),
                url: make_input("https://…", "", window, cx),
            });
        }
        Self {
            title: make_input("Game title", &title, window, cx),
            description: make_textarea(&description, window, cx),
            tags: make_input("Tag, Tag, …", &tags, window, cx),
            release_date: make_input("YYYY-MM-DD", &date, window, cx),
            developers: make_input("Developer, Developer, …", &developers, window, cx),
            publishers: make_input("Publisher, Publisher, …", &publishers, window, cx),
            links,
            orig_title: title,
            orig_description: description,
            orig_tags: tags,
            orig_date: date,
            orig_developers: developers,
            orig_publishers: publishers,
            orig_links: existing_links,
        }
    }
}

impl GameDetailView {
    pub(super) fn open_inline_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else {
            return;
        };
        self.inline_edit = Some(InlineEditState::new(&game, window, cx));
        self.inline_error = None;
        self.active_tab = super::DetailTab::Overview;
        cx.notify();
    }

    pub(super) fn close_inline_edit(&mut self, cx: &mut Context<Self>) {
        self.inline_edit = None;
        self.inline_error = None;
        cx.notify();
    }

    pub(super) fn save_inline_edit(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.inline_edit.as_ref() else {
            return;
        };
        let Some(game) = self.game(cx) else {
            return;
        };
        let new_title = edit.title.read(cx).value().trim().to_string();
        if new_title.is_empty() {
            self.inline_error = Some("Title cannot be empty.".into());
            cx.notify();
            return;
        }
        let new_description = edit.description.read(cx).value().trim().to_string();
        let new_tags_raw = edit.tags.read(cx).value().trim().to_string();
        let new_tags = crate::user_details::split_csv(&new_tags_raw);
        let new_date_raw = edit.release_date.read(cx).value().trim().to_string();
        let parsed_date = if new_date_raw.is_empty() {
            None
        } else {
            match NaiveDate::parse_from_str(&new_date_raw, "%Y-%m-%d") {
                Ok(date) => Some(date),
                Err(_) => {
                    self.inline_error =
                        Some("Release date must be a valid YYYY-MM-DD date.".into());
                    cx.notify();
                    return;
                }
            }
        };
        let new_developers = crate::user_details::split_csv(&edit.developers.read(cx).value());
        let new_publishers = crate::user_details::split_csv(&edit.publishers.read(cx).value());
        let mut new_links = Vec::new();
        for row in &edit.links {
            let label = row.label.read(cx).value().trim().to_string();
            let url = row.url.read(cx).value().trim().to_string();
            if label.is_empty() && url.is_empty() {
                continue;
            }
            if label.is_empty() || url.is_empty() {
                self.inline_error = Some("Every link needs both a label and a URL.".into());
                cx.notify();
                return;
            }
            let lower = url.to_ascii_lowercase();
            if !(lower.starts_with("http://")
                || lower.starts_with("https://")
                || lower.starts_with("file://"))
            {
                self.inline_error =
                    Some("Link URLs must start with http://, https:// or file://.".into());
                cx.notify();
                return;
            }
            new_links.push(GameLink { label, url });
        }

        let title_changed = new_title != edit.orig_title;
        let desc_changed = new_description != edit.orig_description;
        let tags_changed = new_tags_raw != edit.orig_tags;
        let date_changed = new_date_raw != edit.orig_date;
        let dev_changed = edit.developers.read(cx).value().trim() != edit.orig_developers;
        let pub_changed = edit.publishers.read(cx).value().trim() != edit.orig_publishers;
        let links_changed = new_links != edit.orig_links;
        let user_changed = desc_changed
            || tags_changed
            || date_changed
            || dev_changed
            || pub_changed
            || links_changed;
        if !title_changed && !user_changed {
            self.close_inline_edit(cx);
            return;
        }
        self.inline_error = None;
        let mut input = crate::user_details::user_details_input(&game);
        if desc_changed {
            input.description = Some(new_description);
        }
        if tags_changed {
            input.tags = Some(new_tags);
        }
        if date_changed {
            input.released_on = parsed_date;
        }
        if dev_changed {
            input.developers = Some(new_developers);
        }
        if pub_changed {
            input.publishers = Some(new_publishers);
        }
        if links_changed {
            input.links = new_links;
        }
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move {
                if title_changed {
                    let _ = backend.set_title(game_id, new_title).await?;
                }
                if user_changed {
                    let _ = backend.set_user_details(game_id, input).await?;
                }
                Ok::<(), lapis_engine::EngineError>(())
            },
            move |res, cx| {
                entity.update(cx, |this, cx| match res {
                    Ok(()) => {
                        this.inline_edit = None;
                        this.inline_error = None;
                        cx.notify();
                        this.reload_all(cx);
                        state.update(cx, |s, cx| {
                            s.refresh_games(cx);
                            s.push_toast("Game details saved", ToastTone::Success, cx);
                        });
                    }
                    Err(err) => {
                        this.inline_error = Some(err.message);
                        cx.notify();
                    }
                });
            },
        );
    }
}

fn edit_field(
    label: &'static str,
    input: impl IntoElement,
    theme: &gpui_kit::component::theme::Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(input)
}

pub(super) fn render_inline_edit(view: &GameDetailView, cx: &mut Context<GameDetailView>) -> Div {
    let theme = cx.theme().clone();
    let (border, fg, muted) = (
        theme.colors.border,
        theme.colors.foreground,
        theme.colors.muted_foreground,
    );
    let Some(edit) = view.inline_edit.as_ref() else {
        return div();
    };
    detail_card(theme.colors.secondary, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            lucide_icon("icons/pencil.svg", 15.0).text_color(theme.colors.primary),
                        )
                        .child(div().text_base().text_color(fg).child("Edit Details")),
                )
                .child(div().text_xs().text_color(muted).child(
                    "Blank list fields clear the value; blank release date uses the store date.",
                )),
        )
        .child(edit_field("Title", Input::new(&edit.title), &theme))
        .child(edit_field(
            "Description",
            div().child(Textarea::new(&edit.description).h(px(120.0))),
            &theme,
        ))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.0))
                .child(edit_field(
                    "Release date",
                    Input::new(&edit.release_date),
                    &theme,
                ))
                .child(edit_field(
                    "Tags (comma separated)",
                    Input::new(&edit.tags),
                    &theme,
                )),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.0))
                .child(edit_field(
                    "Developers (comma separated)",
                    Input::new(&edit.developers),
                    &theme,
                ))
                .child(edit_field(
                    "Publishers (comma separated)",
                    Input::new(&edit.publishers),
                    &theme,
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Custom links (empty rows are ignored)"),
                )
                .children(edit.links.iter().enumerate().map(|(i, row)| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(24.0))
                                .text_xs()
                                .text_color(muted)
                                .child(format!("{}", i + 1)),
                        )
                        .child(div().w(px(180.0)).child(Input::new(&row.label)))
                        .child(div().flex_1().child(Input::new(&row.url)))
                })),
        )
        .when_some(view.inline_error.as_deref(), |c, err| {
            c.child(
                div()
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(7.0))
                    .bg(theme.colors.danger.opacity(0.14))
                    .border_1()
                    .border_color(theme.colors.danger.opacity(0.4))
                    .text_xs()
                    .text_color(theme.colors.danger)
                    .child(err.to_owned()),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .child(
                    Button::new("inline-edit-cancel")
                        .ghost()
                        .small()
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| this.close_inline_edit(cx))),
                )
                .child(
                    Button::new("inline-edit-save")
                        .primary()
                        .small()
                        .label("Save Details")
                        .on_click(cx.listener(|this, _, _, cx| this.save_inline_edit(cx))),
                ),
        )
}
