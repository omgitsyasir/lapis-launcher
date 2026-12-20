//! Discord art asset manager: uploaded vs missing asset keys, external image URLs, validation.

use gpui::{Context, Div, ParentElement, Styled, Window, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    Sizable, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};

use super::discord_art::{
    EXTERNAL_ART_HINT, MAX_ASSET_KEY_CHARS, validate_asset_key, validate_external_art,
};
use super::discord_config::{DiscordForm, url_is_sendable};
use super::discord_preview::preview_output;
use super::discord_preview_model::{PreviewFacts, PreviewImage, required_asset_keys};
use super::discord_ui::{chip_group, error_box, info_box, tag_badge};
use super::{SettingsView, card_title, settings_card};
use crate::state::ToastTone;

fn choice_label(choice: &str) -> &'static str {
    match choice {
        "cover" => "Cover",
        "hero" => "Hero",
        "icon" => "Icon",
        "logo" => "Logo",
        "lapis" => "Lapis logo",
        "platform" => "Platform",
        "device" => "Device",
        "none" => "None",
        _ => "Cover",
    }
}

fn image_source(image: &PreviewImage) -> String {
    if image.is_url {
        format!("external URL {}", image.value)
    } else {
        format!("asset key “{}”", image.value)
    }
}

fn slot_row(label: &str, chosen: bool, url: &Option<String>, theme: &Theme) -> Div {
    let (status, color, detail) = match url.as_deref() {
        Some(url) if url_is_sendable(url) => {
            ("External URL usable", theme.colors.success, url.to_owned())
        }
        Some(url) => (
            "Not usable (needs https, max 512 bytes)",
            theme.colors.warning,
            url.to_owned(),
        ),
        None => (
            "No remote URL (local files are never sent)",
            theme.colors.muted_foreground,
            "—".to_owned(),
        ),
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .w_full()
        .p(px(8.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(if chosen {
            theme.colors.primary.opacity(0.55)
        } else {
            theme.colors.border.opacity(0.7)
        })
        .bg(theme.colors.muted.opacity(0.5))
        .child(
            div()
                .w(px(64.0))
                .flex_shrink_0()
                .text_xs()
                .font_medium()
                .text_color(theme.colors.foreground)
                .child(label.to_owned()),
        )
        .child(tag_badge(status, color))
        .when(chosen, |row| {
            row.child(tag_badge("Large image choice", theme.colors.primary))
        })
        .child(
            div()
                .flex_1()
                .min_w(px(140.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(detail),
        )
}

/// Renders the Art Assets & Image Sources card.
pub(super) fn render_art_card(
    view: &SettingsView,
    form: &DiscordForm,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let state = view.state.read(cx);
    let uploaded = state.discord_uploaded_assets.clone();
    let external = state.discord_external_art.clone();
    let (selection, output) = preview_output(view, form, cx);
    let facts: &PreviewFacts = &selection.facts;
    let required = required_asset_keys(form, facts);
    let is_uploaded = |key: &str| {
        uploaded
            .iter()
            .any(|have| have.trim().eq_ignore_ascii_case(key))
    };

    let mut card = settings_card(theme)
        .child(card_title(
            "Art Assets & Image Sources",
            Some(
                "Discord takes the large image from an external https artwork URL when one is available, otherwise from an uploaded asset key. Small badges always use uploaded asset keys. Upload keys in Discord Developer Portal → your app → Rich Presence → Art Assets; external URLs need no upload. This panel tracks which keys you marked as uploaded and keeps external URL notes for the current preview sample.",
            ),
            theme,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child(format!("Current choices for {}", selection.label)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Large image choice"),
                        )
                        .child(chip_group(
                            theme,
                            "discord-art-large-choice",
                            &[("Cover", "cover"), ("Hero", "hero"), ("Icon", "icon"), ("Logo", "logo")],
                            form.large_image.as_str(),
                            |f, v| f.large_image = v.to_owned(),
                            cx,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Small badge choice"),
                        )
                        .child(chip_group(
                            theme,
                            "discord-art-small-choice",
                            &[("Lapis logo", "lapis"), ("Platform", "platform"), ("Device", "device"), ("None", "none")],
                            form.small_image.as_str(),
                            |f, v| f.small_image = v.to_owned(),
                            cx,
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "Large: {} → {}",
                            choice_label(&form.large_image),
                            image_source(&output.large_image)
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(match &output.small_image {
                            Some(image) => format!(
                                "Small: {} → {}",
                                choice_label(&form.small_image),
                                image_source(image)
                            ),
                            None => format!("Small: {} → no badge", choice_label(&form.small_image)),
                        }),
                ),
        );

    let slots: [(&str, bool, &Option<String>); 4] = [
        ("Cover", form.large_image == "cover", &facts.cover),
        ("Hero", form.large_image == "hero", &facts.hero),
        ("Icon", form.large_image == "icon", &facts.icon),
        ("Logo", form.large_image == "logo", &facts.logo),
    ];
    card = card.child(
        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .w_full()
            .child(
                div()
                    .text_xs()
                    .font_medium()
                    .text_color(theme.colors.foreground)
                    .child("Artwork URLs from the preview sample"),
            )
            .children(
                slots
                    .into_iter()
                    .map(|(label, chosen, url)| slot_row(label, chosen, url, theme)),
            ),
    );

    let mut keys_section = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .w_full()
        .pt(px(8.0))
        .border_t_1()
        .border_color(theme.colors.border.opacity(0.6))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(theme.colors.foreground)
                .child("Required asset keys (uploaded vs missing)"),
        );
    for (req_idx, (key, purpose)) in required.iter().enumerate() {
        let have = is_uploaded(key);
        let key_click = key.clone();
        keys_section = keys_section.child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(8.0))
                .w_full()
                .p(px(8.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(if have {
                    theme.colors.success.opacity(0.4)
                } else {
                    theme.colors.warning.opacity(0.5)
                })
                .bg(theme.colors.muted.opacity(0.5))
                .child(tag_badge("Asset key", theme.colors.info))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(theme.colors.foreground)
                        .child(key.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(160.0))
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child((*purpose).to_owned()),
                )
                .child(if have {
                    tag_badge("Uploaded (marked)", theme.colors.success)
                } else {
                    tag_badge("Missing — upload in portal or mark", theme.colors.warning)
                })
                .child(
                    Button::new(("discord-art-key-toggle", req_idx))
                        .outline()
                        .with_size(gpui_kit::component::Size::XSmall)
                        .label(if have { "Unmark" } else { "Mark uploaded" })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if have {
                                this.remove_discord_asset_key(key_click.clone(), cx);
                            } else {
                                this.mark_discord_asset_key(key_click.clone(), cx);
                            }
                        })),
                ),
        );
    }
    let extra: Vec<String> = uploaded
        .iter()
        .filter(|key| {
            !required
                .iter()
                .any(|(req, _)| req.eq_ignore_ascii_case(key))
        })
        .cloned()
        .collect();
    if !extra.is_empty() {
        keys_section = keys_section.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Other keys you marked as uploaded (not used by the current preview):"),
        );
        for (idx, key) in extra.into_iter().enumerate() {
            let key_click = key.clone();
            keys_section = keys_section.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .w_full()
                    .child(tag_badge("Uploaded asset key", theme.colors.success))
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(theme.colors.foreground)
                            .child(key),
                    )
                    .child(
                        Button::new(("discord-art-extra-remove", idx))
                            .danger()
                            .outline()
                            .with_size(gpui_kit::component::Size::XSmall)
                            .label("Remove")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_discord_asset_key(key_click.clone(), cx);
                            })),
                    ),
            );
        }
    }
    keys_section = keys_section.child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .w(px(250.0))
                    .child(Input::new(&view.discord_ui.art_key_input).cleanable(false)),
            )
            .child(
                Button::new("discord-art-key-add")
                    .primary()
                    .with_size(gpui_kit::component::Size::XSmall)
                    .label("Mark uploaded key")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.add_discord_asset_key(window, cx);
                    })),
            ),
    );
    keys_section = keys_section.child(
        div()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(format!(
                "Asset keys use letters, digits, hyphens, and underscores (lowercase), up to {MAX_ASSET_KEY_CHARS} characters — e.g. lapis, device, platform-steam."
            )),
    );
    card = card.child(keys_section);

    let mut ext_section = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .w_full()
        .pt(px(8.0))
        .border_t_1()
        .border_color(theme.colors.border.opacity(0.6))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(theme.colors.foreground)
                .child("External image URLs (https)"),
        )
        .child(info_box(EXTERNAL_ART_HINT, theme));
    if external.is_empty() {
        ext_section = ext_section.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No saved external image URLs yet. Save notes for direct image links your Discord app can fetch."),
        );
    }
    for (idx, art) in external.iter().enumerate() {
        ext_section = ext_section.child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(8.0))
                .w_full()
                .p(px(8.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border.opacity(0.7))
                .bg(theme.colors.muted.opacity(0.5))
                .child(tag_badge("External URL", theme.colors.info))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child(art.name.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(160.0))
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(art.url.clone()),
                )
                .child(
                    Button::new(("discord-external-art-remove", idx))
                        .danger()
                        .outline()
                        .with_size(gpui_kit::component::Size::XSmall)
                        .label("Remove")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_discord_external_art(idx, cx);
                        })),
                ),
        );
    }
    ext_section = ext_section.child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .w(px(170.0))
                    .child(Input::new(&view.discord_ui.art_name_input).cleanable(false)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(220.0))
                    .child(Input::new(&view.discord_ui.art_url_input).cleanable(false)),
            )
            .child(
                Button::new("discord-external-art-add")
                    .primary()
                    .with_size(gpui_kit::component::Size::XSmall)
                    .label("Save external URL")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.add_discord_external_art(window, cx);
                    })),
            ),
    );
    card = card.child(ext_section);
    if let Some(err) = view.discord_ui.art_error.as_deref() {
        card = card.child(error_box(err, theme));
    }
    card
}

impl SettingsView {
    fn mark_discord_asset_key(&mut self, key: String, cx: &mut Context<Self>) {
        self.state.update(cx, |s, cx| {
            if !s
                .discord_uploaded_assets
                .iter()
                .any(|have| have.eq_ignore_ascii_case(&key))
            {
                s.discord_uploaded_assets.push(key.clone());
                s.persist_prefs();
            }
            s.push_toast(
                format!("Asset key marked as uploaded: {key}"),
                ToastTone::Success,
                cx,
            );
            cx.notify();
        });
        self.discord_ui.art_error = None;
        cx.notify();
    }

    fn remove_discord_asset_key(&mut self, key: String, cx: &mut Context<Self>) {
        self.state.update(cx, |s, cx| {
            s.discord_uploaded_assets
                .retain(|have| !have.eq_ignore_ascii_case(&key));
            s.persist_prefs();
            s.push_toast(
                format!("Asset key removed from uploaded list: {key}"),
                ToastTone::Info,
                cx,
            );
            cx.notify();
        });
        self.discord_ui.art_error = None;
        cx.notify();
    }

    fn add_discord_asset_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self
            .discord_ui
            .art_key_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        let key = match validate_asset_key(&raw) {
            Ok(key) => key,
            Err(err) => {
                self.discord_ui.art_error = Some(err);
                cx.notify();
                return;
            }
        };
        if self
            .state
            .read(cx)
            .discord_uploaded_assets
            .iter()
            .any(|have| have.eq_ignore_ascii_case(&key))
        {
            self.discord_ui.art_error =
                Some(format!("Asset key “{key}” is already marked uploaded."));
            cx.notify();
            return;
        }
        self.discord_ui.art_error = None;
        self.discord_ui
            .art_key_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.mark_discord_asset_key(key, cx);
    }

    fn add_discord_external_art(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .discord_ui
            .art_name_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        let url = self
            .discord_ui
            .art_url_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        let art = match validate_external_art(&name, &url) {
            Ok(art) => art,
            Err(err) => {
                self.discord_ui.art_error = Some(err);
                cx.notify();
                return;
            }
        };
        if self
            .state
            .read(cx)
            .discord_external_art
            .iter()
            .any(|have| have.url == art.url)
        {
            self.discord_ui.art_error = Some(format!(
                "That external URL is already saved (“{}”).",
                art.name
            ));
            cx.notify();
            return;
        }
        self.discord_ui.art_error = None;
        self.discord_ui
            .art_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.discord_ui
            .art_url_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.state.update(cx, |s, cx| {
            s.discord_external_art.push(art);
            s.persist_prefs();
            cx.notify();
        });
        self.state.update(cx, |s, cx| {
            s.push_toast(
                "External image URL saved to your art notes",
                ToastTone::Success,
                cx,
            );
        });
        cx.notify();
    }

    fn remove_discord_external_art(&mut self, index: usize, cx: &mut Context<Self>) {
        let removed = self.state.update(cx, |s, cx| {
            if index >= s.discord_external_art.len() {
                return None;
            }
            let art = s.discord_external_art.remove(index);
            s.persist_prefs();
            cx.notify();
            Some(art)
        });
        if let Some(art) = removed {
            self.discord_ui.art_error = None;
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    format!("External image URL removed: {}", art.name),
                    ToastTone::Info,
                    cx,
                );
            });
            cx.notify();
        }
    }
}
