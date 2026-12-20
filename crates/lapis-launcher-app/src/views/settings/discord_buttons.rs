//! Button builder for the `lapis-discord` `buttons` array (up to two link buttons).

use gpui::{Context, Div, ParentElement, Styled, Window, div, px};
use gpui_kit::component::{
    Disableable, Sizable, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};

use super::discord_config::{DiscordButton, DiscordForm, MAX_BUTTONS, validate_button};
use super::discord_ui::{error_box, option_button, tag_badge};
use super::{SettingsView, card_title, settings_card};
use crate::state::ToastTone;

const KINDS: [(&str, &str); 4] = [
    ("Store", "store"),
    ("Website", "website"),
    ("PCGamingWiki", "pcgamingwiki"),
    ("Custom", "custom"),
];

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "store" => "Store",
        "website" => "Website",
        "pcgamingwiki" => "PCGamingWiki",
        "custom" => "Custom",
        _ => "None",
    }
}

fn button_summary(button: &DiscordButton) -> String {
    match button.kind.as_str() {
        "store" => "Uses the game's store link".to_owned(),
        "website" => "Uses the game's website/official link".to_owned(),
        "pcgamingwiki" => "Uses the game's PCGamingWiki link or Steam App ID lookup".to_owned(),
        "custom" => format!("{} · {}", button.label, button.url),
        other => format!("Unsupported kind “{other}”"),
    }
}

/// Renders the Card Buttons card (list, remove, add with validation).
pub(super) fn render_buttons_card(
    view: &SettingsView,
    form: &DiscordForm,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut card = settings_card(theme)
        .child(card_title(
            "Card Buttons",
            Some(
                "Up to two link buttons under the Discord card (only other users see buttons). Store, Website, and PCGamingWiki resolve against the selected game's links; a Custom button needs a label of 1–32 characters and an https:// URL of at most 512 bytes.",
            ),
            theme,
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "Buttons ({}/{MAX_BUTTONS}) — first listed is shown first",
                            form.buttons.len()
                        )),
                ),
        );

    if form.buttons.is_empty() {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No buttons configured. Discord shows no link buttons under the card."),
        );
    }
    for (index, button) in form.buttons.iter().enumerate() {
        let (color, label) = if button.kind == "custom" {
            (theme.colors.primary, kind_label(&button.kind))
        } else {
            (theme.colors.info, kind_label(&button.kind))
        };
        card = card.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .w_full()
                .p(px(8.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border.opacity(0.8))
                .bg(theme.colors.muted.opacity(0.6))
                .child(tag_badge(label, color))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_xs()
                        .text_color(theme.colors.foreground)
                        .child(button_summary(button)),
                )
                .child(
                    Button::new(("discord-button-remove", index))
                        .danger()
                        .outline()
                        .with_size(gpui_kit::component::Size::XSmall)
                        .disabled(view.busy_discord)
                        .label("Remove")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_discord_button(index, cx);
                        })),
                ),
        );
    }

    if form.buttons.len() >= MAX_BUTTONS {
        return card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(
                    "Two buttons configured — remove one to add another (Discord's limit is two).",
                ),
        );
    }

    let ui = &view.discord_ui;
    let is_custom = ui.btn_kind == "custom";
    let mut add = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .w_full()
        .pt(px(10.0))
        .border_t_1()
        .border_color(theme.colors.border.opacity(0.6))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(theme.colors.foreground)
                .child("Add button"),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .children(KINDS.into_iter().enumerate().map(|(idx, (label, value))| {
                    option_button(("discord-button-kind", idx), label, ui.btn_kind == value)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.discord_ui.btn_kind = value.to_owned();
                            this.discord_ui.btn_error = None;
                            cx.notify();
                        }))
                })),
        );
    if is_custom {
        add = add
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w(px(220.0))
                            .child(Input::new(&view.discord_ui.btn_label_input).cleanable(false)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(220.0))
                            .child(Input::new(&view.discord_ui.btn_url_input).cleanable(false)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Custom label: 1–32 characters. URL: https:// only, max 512 bytes, no spaces."),
            );
    } else {
        add = add.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(format!(
                    "{} — the button only appears when the previewed game/sample has a matching link.",
                    kind_label(&ui.btn_kind)
                )),
        );
    }
    add = add.child(
        div().flex().items_center().gap(px(8.0)).child(
            Button::new("discord-button-add")
                .primary()
                .with_size(gpui_kit::component::Size::XSmall)
                .label("Add button")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.add_discord_button(window, cx);
                })),
        ),
    );
    if let Some(err) = view.discord_ui.btn_error.as_deref() {
        add = add.child(error_box(err, theme));
    }
    card.child(add)
}

impl SettingsView {
    fn add_discord_button(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kind = self.discord_ui.btn_kind.clone();
        let label = self
            .discord_ui
            .btn_label_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        let url = self
            .discord_ui
            .btn_url_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        let Some(form) = self.discord_form.as_ref() else {
            return;
        };
        if form.buttons.len() >= MAX_BUTTONS {
            self.discord_ui.btn_error = Some(format!(
                "Discord shows at most {MAX_BUTTONS} buttons; remove one first."
            ));
            cx.notify();
            return;
        }
        let button = match validate_button(&kind, &label, &url) {
            Ok(button) => button,
            Err(err) => {
                self.discord_ui.btn_error = Some(err);
                cx.notify();
                return;
            }
        };
        let summary = button_summary(&button);
        if let Some(form) = self.discord_form.as_mut() {
            form.buttons.push(button);
        }
        self.discord_ui.btn_error = None;
        if kind == "custom" {
            self.discord_ui
                .btn_label_input
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.discord_ui
                .btn_url_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.queue_discord_save(cx);
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Card button added: {} ({summary})", kind_label(&kind)),
                ToastTone::Success,
                cx,
            );
        });
        cx.notify();
    }

    fn remove_discord_button(&mut self, index: usize, cx: &mut Context<Self>) {
        let removed = self
            .discord_form
            .as_mut()
            .and_then(|form| (index < form.buttons.len()).then(|| form.buttons.remove(index)));
        let Some(button) = removed else {
            return;
        };
        self.discord_ui.btn_error = None;
        self.queue_discord_save(cx);
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Card button removed: {}", kind_label(&button.kind)),
                ToastTone::Info,
                cx,
            );
        });
        cx.notify();
    }
}
