//! Activity template library card: one-click presets that apply form fields and save.

use gpui::{Context, Div, ParentElement, Styled, Window, div, px};
use gpui_kit::component::{Disableable, Sizable, StyledExt, button::Button, theme::Theme};

use super::discord_templates::{TEMPLATES, apply_template};
use super::{SettingsView, card_title, settings_card};
use crate::state::ToastTone;

/// Renders the Activity Templates card.
pub(super) fn render_templates_card(
    view: &SettingsView,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut card = settings_card(theme)
        .child(card_title(
            "Activity Templates",
            Some(
                "Ready-made Rich Presence looks. Applying a template updates the behavior, lines, timer, images, and clickable fields below and saves to lapis-discord. Your privacy rules and card buttons are kept.",
            ),
            theme,
        ));
    for (index, template) in TEMPLATES.iter().enumerate() {
        let id = template.id;
        card = card.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .w_full()
                .p(px(9.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border.opacity(0.8))
                .bg(theme.colors.muted.opacity(0.55))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(theme.colors.foreground)
                                .child(template.name),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(template.description),
                        ),
                )
                .child(
                    Button::new(("discord-template-apply", index))
                        .outline()
                        .with_size(gpui_kit::component::Size::XSmall)
                        .disabled(view.busy_discord)
                        .label("Apply")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_discord_template(id, window, cx);
                        })),
                ),
        );
    }
    card
}

impl SettingsView {
    fn apply_discord_template(
        &mut self,
        id: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(template) = super::discord_templates::template_by_id(id) else {
            return;
        };
        let Some(mut form) = self.read_discord_form(cx) else {
            return;
        };
        if !apply_template(&mut form, id) {
            return;
        }
        let name = template.name;
        self.apply_discord_form(form, window, cx);
        self.discord_ui.profile_error = None;
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Activity template applied: {name}"),
                ToastTone::Success,
                cx,
            );
        });
        cx.notify();
    }
}
