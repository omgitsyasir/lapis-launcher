//! UI-only state and shared controls for the Discord Rich Presence settings cards.

use gpui::{
    Context, Div, Entity, ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_kit::component::{
    Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    switch::Switch,
    theme::Theme,
};

use super::discord_config::DiscordForm;
use super::{SettingsView, choice_chip, setting_block, setting_row};

type Chip<T> = (&'static str, T);

/// Editing/draft state for the new Discord settings cards.
pub(crate) struct DiscordUi {
    /// Preview target: `sample:<id>`, `browsing`, `current`, or `game:<uuid>`.
    pub preview_choice: String,
    /// Preview scenario toggles (pretend unfocused / idle / private run).
    pub preview_unfocused: bool,
    pub preview_idle: bool,
    pub preview_private: bool,
    /// Rule builder draft.
    pub rule_kind: String,
    pub rule_privacy: String,
    pub rule_value_input: Entity<InputState>,
    pub rule_error: Option<String>,
    /// Button builder draft.
    pub btn_kind: String,
    pub btn_label_input: Entity<InputState>,
    pub btn_url_input: Entity<InputState>,
    pub btn_error: Option<String>,
    /// Art asset manager inputs.
    pub art_key_input: Entity<InputState>,
    pub art_name_input: Entity<InputState>,
    pub art_url_input: Entity<InputState>,
    pub art_error: Option<String>,
    /// Presence profile name input.
    pub profile_name_input: Entity<InputState>,
    pub profile_error: Option<String>,
}

impl DiscordUi {
    pub(super) fn new(window: &mut Window, cx: &mut Context<SettingsView>) -> Self {
        Self {
            preview_choice: "sample:hollow-knight".to_owned(),
            preview_unfocused: false,
            preview_idle: false,
            preview_private: false,
            rule_kind: "tag".to_owned(),
            rule_privacy: "generic".to_owned(),
            rule_value_input: super::make_input("Tag or collection name…", "", window, cx),
            rule_error: None,
            btn_kind: "store".to_owned(),
            btn_label_input: super::make_input(
                "Button label (custom, max 32 chars)",
                "",
                window,
                cx,
            ),
            btn_url_input: super::make_input("https://… (custom button URL)", "", window, cx),
            btn_error: None,
            art_key_input: super::make_input("Asset key, e.g. platform-steam", "", window, cx),
            art_name_input: super::make_input("External image name…", "", window, cx),
            art_url_input: super::make_input("https://… image URL", "", window, cx),
            art_error: None,
            profile_name_input: super::make_input("Profile name, e.g. Standard…", "", window, cx),
            profile_error: None,
        }
    }
}

/// A labelled text block wrapping an input.
pub(super) fn text_block(
    theme: &Theme,
    title: &str,
    desc: &str,
    input: &Entity<InputState>,
) -> Div {
    setting_block(
        title,
        Some(desc),
        div()
            .w_full()
            .max_w(px(480.0))
            .child(Input::new(input).cleanable(false)),
        theme,
    )
}

/// A switch row bound to a boolean on the Discord form.
#[allow(clippy::too_many_arguments)]
pub(super) fn bool_row(
    theme: &Theme,
    id: &'static str,
    title: &'static str,
    desc: &'static str,
    checked: bool,
    set: fn(&mut DiscordForm, bool),
    cx: &mut Context<SettingsView>,
) -> Div {
    setting_row(
        title,
        Some(desc),
        Switch::new(id)
            .checked(checked)
            .on_change(cx.listener(move |this, &next, _, cx| {
                if let Some(form) = this.discord_form.as_mut() {
                    set(form, next);
                }
                this.queue_discord_save(cx);
                cx.notify();
            })),
        theme,
    )
}

/// A compact single-choice chip row bound to a string field on the Discord form.
pub(super) fn chip_group(
    theme: &Theme,
    prefix: &'static str,
    options: &[Chip<&'static str>],
    selected: &str,
    apply: fn(&mut DiscordForm, &'static str),
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut row = div().flex().items_center().flex_wrap().gap(px(6.0));
    for (idx, (label, value)) in options.iter().enumerate() {
        let value = *value;
        row = row.child(
            choice_chip((prefix, idx), label, value == selected, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    if let Some(form) = this.discord_form.as_mut() {
                        apply(form, value);
                    }
                    this.queue_discord_save(cx);
                    cx.notify();
                },
            )),
        );
    }
    row
}

/// A compact single-choice chip row bound to a nullable number field on the Discord form.
pub(super) fn chip_group_count(
    theme: &Theme,
    prefix: &'static str,
    options: &[Chip<Option<u32>>],
    selected: Option<u32>,
    apply: fn(&mut DiscordForm, Option<u32>),
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut row = div().flex().items_center().flex_wrap().gap(px(6.0));
    for (idx, (label, value)) in options.iter().enumerate() {
        let value = *value;
        row = row.child(
            choice_chip((prefix, idx), label, selected == value, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    if let Some(form) = this.discord_form.as_mut() {
                        apply(form, value);
                    }
                    this.queue_discord_save(cx);
                    cx.notify();
                },
            )),
        );
    }
    row
}

/// A styled inline error message.
pub(super) fn error_box(message: &str, theme: &Theme) -> Div {
    div()
        .w_full()
        .p(px(8.0))
        .rounded(px(7.0))
        .border_1()
        .border_color(theme.colors.danger.opacity(0.45))
        .bg(theme.colors.danger.opacity(0.08))
        .text_xs()
        .text_color(theme.colors.danger)
        .child(message.to_owned())
}

/// A styled informational box.
pub(super) fn info_box(message: &str, theme: &Theme) -> Div {
    div()
        .w_full()
        .p(px(8.0))
        .rounded(px(7.0))
        .border_1()
        .border_color(theme.colors.info.opacity(0.35))
        .bg(theme.colors.info.opacity(0.07))
        .text_xs()
        .text_color(theme.colors.muted_foreground)
        .child(message.to_owned())
}

/// A small selectable button chip used by builders outside the form-bound helpers.
pub(super) fn option_button(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    active: bool,
) -> Button {
    let button = Button::new(id).xsmall().label(label);
    if active {
        button.primary()
    } else {
        button.outline()
    }
}

/// A small non-interactive pill label.
pub(super) fn tag_badge(label: &str, color: gpui::Hsla) -> Div {
    div()
        .px(px(7.0))
        .py(px(2.0))
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.35))
        .bg(color.opacity(0.12))
        .text_xs()
        .text_color(color)
        .flex_shrink_0()
        .child(label.to_owned())
}

impl SettingsView {
    /// Reads the form together with the live text inputs (templates and hover texts).
    pub(super) fn read_discord_form(&self, cx: &gpui::App) -> Option<DiscordForm> {
        let mut form = self.discord_form.clone()?;
        form.line1_template = self
            .discord_line1_template_input
            .read(cx)
            .value()
            .to_string();
        form.line2_template = self
            .discord_line2_template_input
            .read(cx)
            .value()
            .to_string();
        form.large_image_text = self.discord_large_text_input.read(cx).value().to_string();
        form.small_image_text = self.discord_small_text_input.read(cx).value().to_string();
        Some(form)
    }

    /// Replaces the form (template/profile/reset), syncs the text inputs, and queues a save.
    pub(super) fn apply_discord_form(
        &mut self,
        form: DiscordForm,
        window: &mut Window,
        cx: &mut Context<SettingsView>,
    ) {
        let (l1, l2, large, small) = (
            form.line1_template.clone(),
            form.line2_template.clone(),
            form.large_image_text.clone(),
            form.small_image_text.clone(),
        );
        self.discord_line1_template_input
            .update(cx, |input, cx| input.set_value(l1, window, cx));
        self.discord_line2_template_input
            .update(cx, |input, cx| input.set_value(l2, window, cx));
        self.discord_large_text_input
            .update(cx, |input, cx| input.set_value(large, window, cx));
        self.discord_small_text_input
            .update(cx, |input, cx| input.set_value(small, window, cx));
        self.discord_form = Some(form);
        self.queue_discord_save(cx);
        cx.notify();
    }
}
