//! Visual editor for the global `lapis-discord` privacy `rules` array.

use gpui::{Context, Div, ParentElement, Styled, Window, div, px};
use gpui_kit::component::{
    Disableable, Sizable, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};
use lapis_domain::EffectiveDetails;

use super::discord_config::{DiscordForm, MAX_RULES, validate_rule};
use super::discord_ui::{error_box, option_button, tag_badge};
use super::{SettingsView, card_title, settings_card};
use crate::state::ToastTone;

fn privacy_color(privacy: &str, theme: &Theme) -> gpui::Hsla {
    match privacy {
        "full" => theme.colors.info,
        "gameOnly" => theme.colors.primary,
        "generic" => theme.colors.warning,
        _ => theme.colors.danger,
    }
}

/// Unique tag/collection suggestions gathered from the local library records.
fn suggestions(view: &SettingsView, cx: &gpui::App) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for game in &view.state.read(cx).games {
        let details = EffectiveDetails::of(game);
        for tag in details.tags.iter().chain(game.metadata.collections.iter()) {
            let value = tag.trim();
            if value.is_empty() {
                continue;
            }
            let is_collection = game.metadata.collections.iter().any(|c| c == tag);
            let kind = if is_collection { "collection" } else { "tag" };
            if out
                .iter()
                .any(|(k, v)| k == kind && v.eq_ignore_ascii_case(value))
            {
                continue;
            }
            out.push((kind.to_owned(), value.to_owned()));
            if out.len() >= 10 {
                return out;
            }
        }
    }
    out
}

/// Renders the Privacy Rules card (list, add, remove).
pub(super) fn render_rules_card(
    view: &SettingsView,
    form: &DiscordForm,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut card = settings_card(theme)
        .child(card_title(
            "Privacy Rules",
            Some(
                "Global lapis-discord rules: games with a matching tag (case-insensitive) or collection get at least the chosen privacy (Full < Game only < Generic < Off). At most 64 rules are kept. Per-game overrides stay in each game's Discord tab.",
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
                        .child(format!("Configured rules ({}/{MAX_RULES})", form.rules.len())),
                ),
        );

    if form.rules.is_empty() {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No rules yet. Without rules, every game follows the global privacy level above."),
        );
    }
    for (index, rule) in form.rules.iter().enumerate() {
        let kind_label = if rule.kind == "tag" {
            "Tag"
        } else {
            "Collection"
        };
        let privacy = super::discord_preview_model::privacy_label(&rule.privacy);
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
                .child(tag_badge(kind_label, theme.colors.info))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(theme.colors.foreground)
                        .child(rule.value.clone()),
                )
                .child(tag_badge(
                    format!("At least {privacy}").as_str(),
                    privacy_color(&rule.privacy, theme),
                ))
                .child(
                    Button::new(("discord-rule-remove", index))
                        .danger()
                        .outline()
                        .with_size(gpui_kit::component::Size::XSmall)
                        .disabled(view.busy_discord)
                        .label("Remove")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_discord_rule(index, cx);
                        })),
                ),
        );
    }

    if form.rules.len() >= MAX_RULES {
        return card.child(
            div()
                .text_xs()
                .text_color(theme.colors.warning)
                .child(format!(
                    "Rule limit reached ({MAX_RULES}). Remove a rule before adding another."
                )),
        );
    }

    let ui = &view.discord_ui;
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
                .child("Add rule"),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("Match"),
                )
                .child(
                    option_button(("discord-rule-kind", 0usize), "Tag", ui.rule_kind == "tag")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.discord_ui.rule_kind = "tag".to_owned();
                            this.discord_ui.rule_error = None;
                            cx.notify();
                        })),
                )
                .child(
                    option_button(
                        ("discord-rule-kind", 1usize),
                        "Collection",
                        ui.rule_kind == "collection",
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.discord_ui.rule_kind = "collection".to_owned();
                        this.discord_ui.rule_error = None;
                        cx.notify();
                    })),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("→ at least"),
                )
                .children(
                    [
                        ("Full", "full"),
                        ("Game only", "gameOnly"),
                        ("Generic", "generic"),
                        ("Off", "off"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (label, value))| {
                        let selected = ui.rule_privacy == value;
                        option_button(("discord-rule-privacy", idx), label, selected).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.discord_ui.rule_privacy = value.to_owned();
                                this.discord_ui.rule_error = None;
                                cx.notify();
                            }),
                        )
                    }),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(280.0))
                        .max_w_full()
                        .child(Input::new(&view.discord_ui.rule_value_input).cleanable(false)),
                )
                .child(
                    Button::new("discord-rule-add")
                        .primary()
                        .with_size(gpui_kit::component::Size::XSmall)
                        .label("Add rule")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.add_discord_rule(window, cx);
                        })),
                ),
        );

    let suggestions = suggestions(view, cx);
    if !suggestions.is_empty() {
        add = add.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("From your library (click to fill):"),
                )
                .child(
                    div().flex().flex_wrap().gap(px(6.0)).children(
                        suggestions
                            .into_iter()
                            .enumerate()
                            .map(|(idx, (kind, value))| {
                                let label = value.clone();
                                Button::new(("discord-rule-suggest", idx))
                                    .outline()
                                    .with_size(gpui_kit::component::Size::XSmall)
                                    .label(label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.fill_rule_suggestion(&kind, &value, window, cx);
                                    }))
                            }),
                    ),
                ),
        );
    }

    if let Some(err) = view.discord_ui.rule_error.as_deref() {
        add = add.child(error_box(err, theme));
    }
    card.child(add)
}

/// Short rule summary used in toasts.
fn rule_summary(rule: &super::discord_config::DiscordRule) -> String {
    format!(
        "{} “{}” → {}",
        if rule.kind == "tag" {
            "Tag"
        } else {
            "Collection"
        },
        rule.value,
        super::discord_preview_model::privacy_label(&rule.privacy)
    )
}

impl SettingsView {
    fn add_discord_rule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self
            .discord_ui
            .rule_value_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        let kind = self.discord_ui.rule_kind.clone();
        let privacy = self.discord_ui.rule_privacy.clone();
        let Some(form) = self.discord_form.as_ref() else {
            return;
        };
        if form.rules.len() >= MAX_RULES {
            self.discord_ui.rule_error = Some(format!(
                "At most {MAX_RULES} rules are kept by lapis-discord."
            ));
            cx.notify();
            return;
        }
        let rule = match validate_rule(&kind, &value, &privacy) {
            Ok(rule) => rule,
            Err(err) => {
                self.discord_ui.rule_error = Some(err);
                cx.notify();
                return;
            }
        };
        let duplicate = form.rules.iter().any(|existing| {
            existing.kind == rule.kind
                && if rule.kind == "tag" {
                    existing
                        .value
                        .trim()
                        .eq_ignore_ascii_case(rule.value.trim())
                } else {
                    existing.value.trim() == rule.value.trim()
                }
        });
        if duplicate {
            self.discord_ui.rule_error = Some(
                "A rule for this value already exists. Remove it before adding another.".to_owned(),
            );
            cx.notify();
            return;
        }
        let summary = rule_summary(&rule);
        if let Some(form) = self.discord_form.as_mut() {
            form.rules.push(rule);
        }
        self.discord_ui.rule_error = None;
        self.discord_ui
            .rule_value_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.queue_discord_save(cx);
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Privacy rule added: {summary}"),
                ToastTone::Success,
                cx,
            );
        });
        cx.notify();
    }

    fn remove_discord_rule(&mut self, index: usize, cx: &mut Context<Self>) {
        let removed = self
            .discord_form
            .as_mut()
            .and_then(|form| (index < form.rules.len()).then(|| form.rules.remove(index)));
        let Some(rule) = removed else {
            return;
        };
        self.discord_ui.rule_error = None;
        self.queue_discord_save(cx);
        self.state.update(cx, |s, cx| {
            s.push_toast(
                format!("Privacy rule removed: {}", rule_summary(&rule)),
                ToastTone::Info,
                cx,
            );
        });
        cx.notify();
    }

    fn fill_rule_suggestion(
        &mut self,
        kind: &str,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.discord_ui.rule_kind = kind.to_owned();
        self.discord_ui.rule_error = None;
        let value = value.to_owned();
        self.discord_ui
            .rule_value_input
            .update(cx, |input, cx| input.set_value(value, window, cx));
        cx.notify();
    }
}
