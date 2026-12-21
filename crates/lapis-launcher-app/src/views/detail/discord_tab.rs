//! Per-game Discord tab: effective `lapis-discord` settings for this game and the overrides
//! stored on the game record, with a dialog to edit or reset them.

use gpui::{
    AppContext, Context, Div, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use lapis_domain::GameEntity;
use serde_json::{Map, Value};

use super::discord_dialog::DiscordOverrideDialog;
use super::discord_override::{
    DISCORD_EXT, bool_or, buttons_summary, json_preview, line_preset, line_template, str_or,
};
use super::{GameDetailView, detail_card, lucide_icon};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;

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

    pub(super) fn open_discord_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
                move |window, cx| {
                    window.close_dialog(cx);
                    let _ = weak.update(cx, |this, cx| {
                        this.reload_all(cx);
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Discord Overrides for This Game")
                .w(px(720.0))
                .child(dlg.clone())
        });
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
                    entity.update(cx, |this, cx| this.reload_all(cx));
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

fn fact(label: &'static str, value: String, fg: gpui::Hsla, muted: gpui::Hsla) -> Div {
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
                .flex_shrink_0()
                .w(px(150.0))
                .text_xs()
                .text_color(muted)
                .child(label),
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
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Button::new("discord-tab-reset")
                                .outline()
                                .small()
                                .disabled(overrides.is_empty())
                                .label("Reset all overrides")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.reset_discord_overrides(cx)
                                })),
                        )
                        .child(
                            Button::new("discord-tab-edit")
                                .primary()
                                .small()
                                .label("Edit overrides")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_discord_dialog(window, cx)
                                })),
                        ),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child("Overrides apply only to this game. Anything left on \"Inherit\" follows the global lapis-discord settings in Settings → Discord."),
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
        .unwrap_or_else(|| "—".to_owned());
    let line1 = line_summary(eff, "line1", "status");
    let line2 = line_summary(eff, "line2", "none");
    let steam_fields = str_or(eff, "steamFields", "none");
    let steam_fields_text = if steam_fields == "keys" {
        format!("keys · {steam_keys}")
    } else {
        steam_fields
    };
    let unresolved = str_or(eff, "unresolved", "hide");
    let fallback = str_or(eff, "fallbackText", "—");
    let effective_card = detail_card(card_bg, border)
        .child(
            div()
                .text_base()
                .text_color(fg)
                .child("Effective settings for this game"),
        )
        .child(fact(
            "Show presence",
            if bool_or(eff, "enabled", true) {
                "Shown".to_owned()
            } else {
                "Hidden".to_owned()
            },
            fg,
            muted,
        ))
        .child(fact("Privacy", str_or(eff, "privacy", "full"), fg, muted))
        .child(fact("Game name", str_or(eff, "name", "game"), fg, muted))
        .child(fact("Application ID", app_id, fg, muted))
        .child(fact("Line 1", line1, fg, muted))
        .child(fact("Line 2", line2, fg, muted))
        .child(fact(
            "Member list",
            str_or(eff, "memberList", "name"),
            fg,
            muted,
        ))
        .child(fact("Timer", str_or(eff, "timer", "session"), fg, muted))
        .child(fact(
            "Large image",
            format!("{} · {}", str_or(eff, "largeImage", "cover"), large_text),
            fg,
            muted,
        ))
        .child(fact(
            "Small image",
            format!("{} · {}", str_or(eff, "smallImage", "lapis"), small_text),
            fg,
            muted,
        ))
        .child(fact(
            "Clickable",
            str_or(eff, "clickable", "off"),
            fg,
            muted,
        ))
        .child(fact(
            "Party size",
            if bool_or(eff, "party", true) {
                "Shown".to_owned()
            } else {
                "Hidden".to_owned()
            },
            fg,
            muted,
        ))
        .child(fact(
            "Hide adult games",
            if bool_or(eff, "hideAdult", false) {
                "Yes"
            } else {
                "No"
            }
            .to_owned(),
            fg,
            muted,
        ))
        .child(fact(
            "Hide when unfocused",
            if bool_or(eff, "hideUnfocused", false) {
                "Yes"
            } else {
                "No"
            }
            .to_owned(),
            fg,
            muted,
        ))
        .child(fact("Idle hide", idle_text(eff), fg, muted))
        .child(fact("Achievement flash", flash_text(eff), fg, muted))
        .child(fact("Steam fields", steam_fields_text, fg, muted))
        .child(fact(
            "Unreadable tokens",
            format!("{unresolved} · fallback: {fallback}"),
            fg,
            muted,
        ))
        .child(fact("Buttons", buttons_summary(eff), fg, muted));
    stack = stack.child(effective_card);

    let overrides_card = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_base()
                        .text_color(fg)
                        .child(format!("Per-game overrides ({})", overrides.len())),
                )
                .when(overrides.is_empty(), |r| {
                    r.child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("Inheriting everything"),
                    )
                }),
        )
        .map(|card| {
            if overrides.is_empty() {
                card.child(div().text_sm().text_color(muted).child(
                    "No overrides stored. This game uses the global Discord presence settings.",
                ))
            } else {
                let mut keys: Vec<&String> = overrides.keys().collect();
                keys.sort();
                card.children(keys.into_iter().map(|key| {
                    let value = overrides.get(key).map(json_preview).unwrap_or_default();
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.0))
                        .py(px(5.0))
                        .border_b_1()
                        .border_color(border.opacity(0.5))
                        .child(
                            div()
                                .w(px(170.0))
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(accent)
                                .child(key.clone()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_xs()
                                .text_color(muted)
                                .child(value),
                        )
                }))
            }
        });
    stack.child(overrides_card)
}
