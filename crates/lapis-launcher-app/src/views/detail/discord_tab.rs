//! Per-game Discord tab: effective `lapis-discord` settings for this game and the overrides
//! stored on the game record, with a dialog to edit or reset them.

use gpui::{
    AppContext, Context, Div, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, button::Button};
use lapis_domain::GameEntity;
use serde_json::{Map, Value};

use super::discord_dialog::DiscordOverrideDialog;
use super::discord_override::{
    DISCORD_EXT, bool_or, buttons_summary, line_preset, line_template, str_or,
};
use super::{GameDetailView, detail_card, lucide_icon};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::status_pill;

impl GameDetailView {
    pub(super) fn load_discord_settings(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let game_id = self.game_id;
        let generation = self.reload_gen;
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move {
                let overrides = backend
                    .game_extension_settings(game_id, DISCORD_EXT.to_owned())
                    .await;
                let effective = backend
                    .effective_game_extension_settings(game_id, DISCORD_EXT.to_owned())
                    .await;
                (overrides, effective)
            },
            move |(overrides, effective), cx| {
                entity.update(cx, |this, cx| {
                    if this.reload_gen != generation {
                        return;
                    }
                    match (overrides, effective) {
                        (Ok(overrides), Ok(effective)) => {
                            this.discord_overrides = overrides;
                            this.discord_effective = effective;
                            this.discord_error = None;
                        }
                        (Err(err), _) | (_, Err(err)) => {
                            this.discord_error = Some(err.message);
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    pub(super) fn ensure_discord_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.discord_editor.is_some() {
            return;
        }
        let state = self.state.clone();
        let game_id = self.game_id;
        let original = self.discord_overrides.clone();
        let effective = self.discord_effective.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            DiscordOverrideDialog::new(
                state,
                game_id,
                original,
                effective,
                move |_window, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.discord_editor = None;
                        this.reload_all(cx);
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        self.discord_editor = Some(dlg);
    }

    pub(super) fn reset_discord_overrides(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move {
                backend
                    .set_game_extension_settings(game_id, DISCORD_EXT.to_owned(), Map::new())
                    .await
            },
            move |res, cx| match res {
                Ok(_) => {
                    state.update(cx, |s, cx| {
                        s.push_toast("Discord overrides reset", ToastTone::Info, cx);
                    });
                    entity.update(cx, |this, cx| {
                        this.discord_editor = None;
                        this.reload_all(cx);
                    });
                }
                Err(err) => {
                    state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Reset failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    });
                }
            },
        );
    }
}

fn line_summary(map: &Map<String, Value>, key: &str, fallback: &str) -> String {
    let preset = line_preset(map, key, fallback);
    if preset == "custom" {
        let template = line_template(map, key);
        if template.is_empty() {
            "Custom (empty template)".to_owned()
        } else {
            format!("Custom · {template}")
        }
    } else {
        preset
    }
}

fn idle_text(map: &Map<String, Value>) -> String {
    match map.get("idleHideMinutes") {
        Some(Value::Number(n)) => format!("Hide after {n} min"),
        Some(Value::Null) => "Never (disabled)".to_owned(),
        _ => "Never".to_owned(),
    }
}

fn flash_text(map: &Map<String, Value>) -> String {
    match map.get("achievementFlashSeconds") {
        Some(Value::Number(n)) => format!("{n} s"),
        Some(Value::Null) => "Off (disabled)".to_owned(),
        _ => "Off".to_owned(),
    }
}

pub fn render_discord_tab(
    view: &GameDetailView,
    game: &GameEntity,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let (card_bg, border, fg, muted) = (
        theme.colors.secondary,
        theme.colors.border,
        theme.colors.foreground,
        theme.colors.muted_foreground,
    );
    let accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);
    let eff = &view.discord_effective;
    let overrides = &view.discord_overrides;

    let header = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(lucide_icon("icons/discord.svg", 16.0).text_color(accent))
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
                                .child("Discord Rich Presence"),
                        ),
                )
                .child(
                    Button::new("discord-tab-reset")
                        .outline()
                        .small()
                        .disabled(overrides.is_empty())
                        .label("Reset all overrides")
                        .on_click(cx.listener(|this, _, _, cx| this.reset_discord_overrides(cx))),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child("Overrides apply only to this game. Edit them right here in the Effective settings card; anything left on \"Inherit\" follows the global lapis-discord settings in Settings → Discord."),
        );

    let mut stack = div().flex().flex_col().gap(px(16.0)).w_full().child(header);
    if let Some(err) = view.discord_error.clone() {
        stack = stack.child(
            detail_card(card_bg, border)
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.warning)
                        .child("Discord settings unavailable"),
                )
                .child(div().text_xs().text_color(muted).child(err)),
        );
    }

    let account = view
        .state
        .read(cx)
        .identity
        .as_ref()
        .map(|id| id.account_name.clone())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "Player".to_owned());
    let preview = crate::views::settings::discord_preview::render_game_discord_preview(
        game, eff, &account, None, accent, &theme,
    );
    stack =
        stack.child(
            detail_card(card_bg, border)
                .child(div().text_base().text_color(fg).child("Preview"))
                .child(div().text_xs().text_color(muted).child(
                    "What other Discord users see in the popout card for this game right now.",
                ))
                .child(div().flex().justify_center().py(px(8.0)).child(preview)),
        );

    let mut effective_card = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_base()
                        .text_color(fg)
                        .child("Effective settings for this game"),
                )
                .when(!overrides.is_empty(), |row| {
                    row.child(status_pill(
                        format!("{} override(s)", overrides.len()),
                        accent,
                    ))
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child("Edit any setting below; values set here override the global Discord settings for this game."),
        );
    if let Some(editor) = view.discord_editor.clone() {
        effective_card = effective_card.child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(border.opacity(0.7))
                .bg(theme.colors.background.opacity(0.35))
                .child(editor),
        );
    }

    let app_id = str_or(
        eff,
        "applicationId",
        "Host application (Settings → Discord)",
    );
    let large_text = str_or(eff, "largeImageText", "{title}");
    let small_text = str_or(eff, "smallImageText", "Lapis");
    let steam_keys = eff
        .get("steamKeys")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "-".to_owned());
    let line1 = line_summary(eff, "line1", "status");
    let line2 = line_summary(eff, "line2", "none");
    let steam_fields = str_or(eff, "steamFields", "none");
    let steam_fields_text = if steam_fields == "keys" {
        format!("keys · {steam_keys}")
    } else {
        steam_fields
    };
    let unresolved = str_or(eff, "unresolved", "hide");
    let fallback = str_or(eff, "fallbackText", "-");

    let rows: Vec<(&'static str, &'static str, String)> = vec![
        (
            "Show presence",
            "enabled",
            if bool_or(eff, "enabled", true) {
                "Shown"
            } else {
                "Hidden"
            }
            .to_owned(),
        ),
        ("Privacy", "privacy", str_or(eff, "privacy", "full")),
        ("Game name", "name", str_or(eff, "name", "game")),
        ("Application ID", "applicationId", app_id),
        ("Line 1", "line1", line1),
        ("Line 2", "line2", line2),
        (
            "Member list",
            "memberList",
            str_or(eff, "memberList", "name"),
        ),
        ("Timer", "timer", str_or(eff, "timer", "session")),
        (
            "Large image",
            "largeImageText",
            format!("{} · {}", str_or(eff, "largeImage", "cover"), large_text),
        ),
        (
            "Small image",
            "smallImageText",
            format!("{} · {}", str_or(eff, "smallImage", "lapis"), small_text),
        ),
        ("Clickable", "clickable", str_or(eff, "clickable", "off")),
        (
            "Party size",
            "party",
            if bool_or(eff, "party", true) {
                "Shown"
            } else {
                "Hidden"
            }
            .to_owned(),
        ),
        (
            "Hide adult games",
            "hideAdult",
            if bool_or(eff, "hideAdult", false) {
                "Yes"
            } else {
                "No"
            }
            .to_owned(),
        ),
        (
            "Hide when unfocused",
            "hideUnfocused",
            if bool_or(eff, "hideUnfocused", false) {
                "Yes"
            } else {
                "No"
            }
            .to_owned(),
        ),
        ("Idle hide", "idleHideMinutes", idle_text(eff)),
        (
            "Achievement flash",
            "achievementFlashSeconds",
            flash_text(eff),
        ),
        ("Steam fields", "steamFields", steam_fields_text),
        (
            "Unreadable tokens",
            "unresolved",
            format!("{unresolved} · fallback: {fallback}"),
        ),
        ("Buttons", "buttons", buttons_summary(eff)),
    ];
    for (label, key, value) in rows {
        let overridden = overrides.contains_key(key)
            || (label == "Large image"
                && (overrides.contains_key("largeImage")
                    || overrides.contains_key("largeImageText")))
            || (label == "Small image"
                && (overrides.contains_key("smallImage")
                    || overrides.contains_key("smallImageText")))
            || (label == "Steam fields" && overrides.contains_key("steamKeys"))
            || (label == "Unreadable tokens" && overrides.contains_key("fallbackText"));
        effective_card =
            effective_card.child(fact_override(label, value, overridden, accent, fg, muted));
    }
    stack.child(effective_card)
}

fn fact_override(
    label: &'static str,
    value: String,
    overridden: bool,
    accent: gpui::Hsla,
    fg: gpui::Hsla,
    muted: gpui::Hsla,
) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.0))
        .py(px(5.0))
        .border_b_1()
        .border_color(muted.opacity(0.15))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .flex_shrink_0()
                .w(px(190.0))
                .text_xs()
                .text_color(if overridden { accent } else { muted })
                .child(label)
                .when(overridden, |row| {
                    row.child(
                        gpui_kit::component::tag::Tag::custom(
                            accent.opacity(0.14),
                            accent,
                            accent.opacity(0.4),
                        )
                        .with_size(gpui_kit::component::Size::XSmall)
                        .child("Overridden"),
                    )
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(fg)
                .child(value),
        )
}
