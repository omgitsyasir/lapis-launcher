//! Discord presence profiles card: built-ins, saved profiles, save/apply/delete.

use gpui::{Context, Div, ParentElement, Styled, Window, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    Disableable, Sizable, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};

use super::discord_preview_model::privacy_label;
use super::discord_profiles::{
    BUILTIN_PROFILES, MAX_PRESENCE_PROFILES, PresenceProfile, builtin_form, find_profile,
};
use super::discord_ui::{error_box, tag_badge};
use super::{SettingsView, card_title, settings_card};
use crate::state::ToastTone;

fn profile_summary(profile: &PresenceProfile) -> String {
    format!(
        "Privacy {} · {} rule(s) · {} button(s) · lines {}/{} · timer {}",
        privacy_label(&profile.form.privacy),
        profile.form.rules.len(),
        profile.form.buttons.len(),
        profile.form.line1_preset,
        profile.form.line2_preset,
        profile.form.timer
    )
}

/// Renders the Presence Profiles card.
pub(super) fn render_profiles_card(
    view: &SettingsView,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let current = view.read_discord_form(cx);
    let (profiles, active_name) = {
        let state = view.state.read(cx);
        (
            state.discord_presence_profiles.clone(),
            state.active_presence_profile.clone(),
        )
    };
    let mut card = settings_card(theme)
        .child(card_title(
            "Presence Profiles",
            Some(
                "Named Discord presence configurations stored in preferences. Applying a profile writes it to the lapis-discord config and saves. Built-ins create/overwrite Standard, Streaming, or Private; custom profiles capture the current form.",
            ),
            theme,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child("Built-in profiles"),
                )
                .children(BUILTIN_PROFILES.iter().enumerate().map(|(idx, builtin)| {
                    let id = builtin.id;
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .w_full()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(theme.colors.foreground)
                                        .child(builtin.name),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.colors.muted_foreground)
                                        .child(builtin.description),
                                ),
                        )
                        .child(
                            Button::new(("discord-builtin-profile", idx))
                                .outline()
                                .with_size(gpui_kit::component::Size::XSmall)
                                .disabled(view.busy_discord)
                                .label("Apply & save")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.apply_builtin_presence_profile(id, window, cx);
                                })),
                        )
                })),
        )
        .child(
            div()
                .w_full()
                .pt(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.6))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child(format!(
                            "Saved profiles ({}/{MAX_PRESENCE_PROFILES})",
                            profiles.len()
                        )),
                ),
        );

    if profiles.is_empty() {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(
                    "No saved profiles yet. Name the current settings below or apply a built-in.",
                ),
        );
    }
    for (index, profile) in profiles.iter().enumerate() {
        let name = profile.name.clone();
        let apply_name = name.clone();
        let delete_name = name.clone();
        let is_active = active_name
            .as_deref()
            .is_some_and(|active| active.eq_ignore_ascii_case(&profile.name));
        let matches = current
            .as_ref()
            .is_some_and(|form| profile.matches_form(form));
        let summary = profile_summary(profile);
        card = card.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .w_full()
                .p(px(9.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(if is_active && matches {
                    theme.colors.success.opacity(0.5)
                } else {
                    theme.colors.border.opacity(0.8)
                })
                .bg(theme.colors.muted.opacity(0.55))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(220.0))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .text_color(theme.colors.foreground)
                                        .child(name),
                                )
                                .when(is_active && matches, |row| {
                                    row.child(tag_badge("Active", theme.colors.success))
                                })
                                .when(is_active && !matches, |row| {
                                    row.child(tag_badge("Active · modified", theme.colors.warning))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(summary),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Button::new(("discord-profile-apply", index))
                                .primary()
                                .with_size(gpui_kit::component::Size::XSmall)
                                .disabled(view.busy_discord)
                                .label("Apply")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.apply_presence_profile(apply_name.clone(), window, cx);
                                })),
                        )
                        .child(
                            Button::new(("discord-profile-delete", index))
                                .danger()
                                .outline()
                                .with_size(gpui_kit::component::Size::XSmall)
                                .disabled(view.busy_discord)
                                .label("Delete")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_presence_profile(delete_name.clone(), cx);
                                })),
                        ),
                ),
        );
    }

    let mut save_row = div()
        .w_full()
        .pt(px(10.0))
        .border_t_1()
        .border_color(theme.colors.border.opacity(0.6))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(260.0))
                        .child(Input::new(&view.discord_ui.profile_name_input).cleanable(false)),
                )
                .child(
                    Button::new("discord-profile-save")
                        .primary()
                        .with_size(gpui_kit::component::Size::XSmall)
                        .disabled(view.busy_discord)
                        .label("Save current as profile")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.save_current_presence_profile(window, cx);
                        })),
                ),
        );
    if let Some(err) = view.discord_ui.profile_error.as_deref() {
        save_row = save_row.child(error_box(err, theme));
    }
    card.child(save_row)
}

impl SettingsView {
    fn save_current_presence_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .discord_ui
            .profile_name_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        if name.is_empty() {
            self.discord_ui.profile_error = Some("Enter a profile name first.".to_owned());
            cx.notify();
            return;
        }
        let Some(form) = self.read_discord_form(cx) else {
            return;
        };
        let profile = PresenceProfile::new(name.clone(), form);
        let saved = self
            .state
            .update(cx, |s, cx| s.save_presence_profile(profile, cx));
        if !saved {
            self.discord_ui.profile_error = Some(format!(
                "Could not save “{name}”: the profile list is full ({MAX_PRESENCE_PROFILES}). Delete one first."
            ));
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "Presence profile list is full — delete one first",
                    ToastTone::Warning,
                    cx,
                );
            });
            cx.notify();
            return;
        }
        self.discord_ui.profile_error = None;
        self.discord_ui
            .profile_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Presence profile saved: {name}"),
                ToastTone::Success,
                cx,
            );
        });
        cx.notify();
    }

    fn apply_presence_profile(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let profile = {
            let state = self.state.read(cx);
            find_profile(&state.discord_presence_profiles, &name).cloned()
        };
        let Some(profile) = profile else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    format!("Presence profile not found: {name}"),
                    ToastTone::Warning,
                    cx,
                );
            });
            return;
        };
        let applied_name = profile.name.clone();
        self.discord_ui.profile_error = None;
        self.apply_discord_form(profile.form, window, cx);
        self.state.update(cx, |s, cx| {
            s.set_active_presence_profile(Some(applied_name.clone()), cx)
        });
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Presence profile applied: {applied_name}"),
                ToastTone::Success,
                cx,
            );
        });
        cx.notify();
    }

    fn delete_presence_profile(&mut self, name: String, cx: &mut Context<Self>) {
        self.state
            .update(cx, |s, cx| s.delete_presence_profile(&name, cx));
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Presence profile deleted: {name}"),
                ToastTone::Info,
                cx,
            );
        });
        cx.notify();
    }

    fn apply_builtin_presence_profile(
        &mut self,
        id: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.read_discord_form(cx) else {
            return;
        };
        let Some((name, form)) = builtin_form(id, &current) else {
            return;
        };
        let profile = PresenceProfile::new(name.clone(), form.clone());
        let saved = self
            .state
            .update(cx, |s, cx| s.save_presence_profile(profile, cx));
        if !saved {
            self.discord_ui.profile_error = Some(format!(
                "Could not save “{name}”: the profile list is full ({MAX_PRESENCE_PROFILES}). Delete one first."
            ));
            cx.notify();
            return;
        }
        self.discord_ui.profile_error = None;
        self.apply_discord_form(form, window, cx);
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Presence profile applied: {name}"),
                ToastTone::Success,
                cx,
            );
        });
        cx.notify();
    }
}
