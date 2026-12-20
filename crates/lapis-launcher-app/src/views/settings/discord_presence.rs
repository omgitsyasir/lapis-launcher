//! Discord Rich Presence settings page: live status/preview, profiles, templates, behavior,
//! lines, artwork, buttons, rules, art assets, diagnostics, and local activity feed.

use gpui::{Context, Div, ParentElement, Styled, div, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};
use lapis_engine::EngineError;
use serde_json::Value;

use super::discord_config::{self, DiscordForm, LoadedDiscordConfig};
use super::discord_ui::{bool_row, chip_group, chip_group_count, text_block};
use super::{SettingsView, card_title, divided_row, section_header, setting_block, settings_card};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::LapisIcon;

type Chip<T> = (&'static str, T);

const LINE_PRESETS: &[Chip<&'static str>] = &[
    ("Title", "title"),
    ("Status", "status"),
    ("Achievements", "achievements"),
    ("Playtime", "playtime"),
    ("None", "none"),
    ("Custom", "custom"),
];
const IDLE_OPTIONS: &[Chip<Option<u32>>] = &[
    ("Never", None),
    ("5 min", Some(5)),
    ("15 min", Some(15)),
    ("30 min", Some(30)),
    ("60 min", Some(60)),
    ("120 min", Some(120)),
];
const FLASH_OPTIONS: &[Chip<Option<u32>>] = &[
    ("Off", None),
    ("5 s", Some(5)),
    ("10 s", Some(10)),
    ("30 s", Some(30)),
];

/// Renders the Discord Rich Presence section.
pub(super) fn render_discord(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let status = view.state.read(cx).discord_status.clone();
    let busy = view.busy_discord;
    let has_form = view.discord_form.is_some();

    let header = div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.0))
        .w_full()
        .child(
            div().flex_1().min_w_0().child(section_header(
                "Discord Rich Presence",
                "Live diagnostics, a live presence preview, your Discord App ID, and presence options for the lapis-discord extension.",
                &theme,
            )),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("discord-test-presence")
                        .outline()
                        .with_size(Size::Small)
                        .disabled(busy || !has_form)
                        .icon(Icon::new(LapisIcon::Discord).with_size(px(13.0)))
                        .label("Test presence")
                        .on_click(cx.listener(|this, _, _, cx| this.test_discord_presence(cx))),
                )
                .child(
                    Button::new("discord-reset-settings")
                        .outline()
                        .with_size(Size::Small)
                        .disabled(busy || !has_form)
                        .label("Reset defaults")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.reset_discord_form(window, cx);
                        })),
                )
                .child(
                    Button::new("discord-save-settings")
                        .primary()
                        .with_size(Size::Small)
                        .loading(busy)
                        .disabled(!has_form)
                        .icon(Icon::new(IconName::Check))
                        .label("Save settings")
                        .on_click(cx.listener(|this, _, _, cx| this.queue_discord_save(cx))),
                ),
        );

    let page = div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(header)
        .child(super::discord_diag_ui::render_status_card(
            status.as_ref(),
            &theme,
            cx,
        ))
        .child(render_app_id_card(view, &theme, cx));

    match view.discord_form.as_ref() {
        Some(form) => page
            .child(super::discord_preview::render_preview_card(
                view, form, &theme, cx,
            ))
            .child(super::discord_templates_ui::render_templates_card(
                view, &theme, cx,
            ))
            .child(super::discord_profiles_ui::render_profiles_card(
                view, &theme, cx,
            ))
            .child(render_behavior_card(form, &theme, cx))
            .child(render_content_card(view, form, &theme, cx))
            .child(render_artwork_card(view, form, &theme, cx))
            .child(super::discord_buttons::render_buttons_card(
                view, form, &theme, cx,
            ))
            .child(super::discord_art_ui::render_art_card(
                view, form, &theme, cx,
            ))
            .child(super::discord_rules::render_rules_card(
                view, form, &theme, cx,
            ))
            .child(super::discord_diag_ui::render_diagnostics_card(
                view, &theme, cx,
            ))
            .child(super::discord_activity_ui::render_activity_card(
                view, &theme, cx,
            )),
        None => page.child(
            settings_card(&theme)
                .child(card_title(
                    "Presence Settings",
                    Some("The lapis-discord configuration is not loaded yet."),
                    &theme,
                ))
                .child(
                    Button::new("discord-reload-config")
                        .secondary()
                        .with_size(Size::Small)
                        .icon(Icon::new(IconName::RefreshCw))
                        .label("Reload configuration")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.reload_all(cx);
                            cx.notify();
                        })),
                ),
        ),
    }
}

fn render_app_id_card(view: &SettingsView, theme: &Theme, cx: &mut Context<SettingsView>) -> Div {
    let busy = view.busy_discord;
    settings_card(theme)
        .child(card_title(
            "Custom Discord Application ID",
            Some(
                "17–20 digit ID from the Discord Developer Portal. The application must have the \
                 Discord Social SDK enabled (Discord Social SDK → Getting Started → Submit) for \
                 Discord to answer the local RPC handshake.",
            ),
            theme,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(280.0))
                        .flex_shrink_0()
                        .child(Input::new(&view.discord_app_id_input).cleanable(false)),
                )
                .child(
                    Button::new("discord-app-id-save")
                        .primary()
                        .with_size(Size::Small)
                        .loading(busy)
                        .icon(Icon::new(IconName::Check))
                        .label("Save App ID")
                        .on_click(cx.listener(|this, _, _, cx| this.save_discord_app_id(cx))),
                )
                .child(
                    Button::new("discord-app-id-clear")
                        .outline()
                        .with_size(Size::Small)
                        .disabled(busy)
                        .label("Clear")
                        .on_click(
                            cx.listener(|this, _, _, cx| this.apply_discord_app_id(None, cx)),
                        ),
                ),
        )
}

fn render_behavior_card(form: &DiscordForm, theme: &Theme, cx: &mut Context<SettingsView>) -> Div {
    settings_card(theme)
        .child(card_title(
            "Presence Behavior",
            Some("Control when Discord shows your activity and how private it is."),
            theme,
        ))
        .child(bool_row(
            theme,
            "discord-cfg-enabled",
            "Show presence",
            "Master switch: keep the lapis-discord connection active while a game runs or you browse.",
            form.enabled,
            |f, v| f.enabled = v,
            cx,
        ))
        .child(divided_row(theme, bool_row(
            theme,
            "discord-cfg-browsing",
            "Show presence while browsing",
            "Show “Browsing library” while the launcher window is visible and no game is running.",
            form.browsing,
            |f, v| f.browsing = v,
            cx,
        )))
        .child(divided_row(theme, setting_block(
            "Privacy level",
            Some("Full shows game details; Game only hides secondary lines; Generic shows a plain “Playing a game”; Off hides everything. Rules below can make individual tags/collections stricter."),
            chip_group(
                theme,
                "discord-privacy",
                &[
                    ("Full", "full"),
                    ("Game only", "gameOnly"),
                    ("Generic", "generic"),
                    ("Off", "off"),
                ],
                form.privacy.as_str(),
                |f, v| f.privacy = v.to_owned(),
                cx,
            ),
            theme,
        )))
        .child(divided_row(theme, bool_row(
            theme,
            "discord-cfg-hide-adult",
            "Hide adult games",
            "Show nothing for games tagged NSFW or adult.",
            form.hide_adult,
            |f, v| f.hide_adult = v,
            cx,
        )))
        .child(divided_row(theme, bool_row(
            theme,
            "discord-cfg-hide-unfocused",
            "Hide when unfocused",
            "Hide the card while the game window is not in front (when Lapis can read the foreground process). Use “Pretend unfocused” in the preview to test.",
            form.hide_unfocused,
            |f, v| f.hide_unfocused = v,
            cx,
        )))
        .child(divided_row(theme, setting_block(
            "Hide when idle",
            Some("Hide the presence after this much keyboard/mouse inactivity (also applies while browsing). Use “Pretend idle” in the preview to test."),
            chip_group_count(
                theme,
                "discord-idle",
                IDLE_OPTIONS,
                form.idle_hide_minutes,
                |f, v| f.idle_hide_minutes = v,
                cx,
            ),
            theme,
        )))
}

fn render_content_card(
    view: &SettingsView,
    form: &DiscordForm,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut card = settings_card(theme)
        .child(card_title(
            "What Discord Shows",
            Some("Text, timer, and line layout for the Rich Presence card."),
            theme,
        ))
        .child(setting_block(
            "Member list text",
            Some("The line next to your name in server member lists."),
            chip_group(
                theme,
                "discord-member-list",
                &[
                    ("Game title", "name"),
                    ("Line 1", "line1"),
                    ("Line 2", "line2"),
                    ("App name", "appName"),
                ],
                form.member_list.as_str(),
                |f, v| f.member_list = v.to_owned(),
                cx,
            ),
            theme,
        ))
        .child(divided_row(theme, setting_block(
            "Shown name",
            Some("Use the game title when Discord allows it, or always show “Lapis”."),
            chip_group(
                theme,
                "discord-name",
                &[("Game title", "game"), ("Lapis", "lapis")],
                form.name.as_str(),
                |f, v| f.name = v.to_owned(),
                cx,
            ),
            theme,
        )))
        .child(divided_row(theme, setting_block(
            "Line 1",
            Some("First line under the game name. Custom templates support {title}, {status}, {achievements}, {playtime}, {session}, {platform}, {device}, and {field:key} tokens."),
            chip_group(
                theme,
                "discord-line1",
                LINE_PRESETS,
                form.line1_preset.as_str(),
                |f, v| f.line1_preset = v.to_owned(),
                cx,
            ),
            theme,
        )));
    if form.line1_preset == "custom" {
        card = card.child(text_block(
            theme,
            "Line 1 custom template",
            "For example: {title} — {status}",
            &view.discord_line1_template_input,
        ));
    }
    card = card.child(divided_row(
        theme,
        setting_block(
            "Line 2",
            Some("Second line under the game name. Leave on None for a compact card."),
            chip_group(
                theme,
                "discord-line2",
                LINE_PRESETS,
                form.line2_preset.as_str(),
                |f, v| f.line2_preset = v.to_owned(),
                cx,
            ),
            theme,
        ),
    ));
    if form.line2_preset == "custom" {
        card = card.child(text_block(
            theme,
            "Line 2 custom template",
            "For example: {playtime} played",
            &view.discord_line2_template_input,
        ));
    }
    card.child(divided_row(theme, setting_block(
        "Timer",
        Some("Session shows elapsed time; None hides it; Total playtime adds the total as text to line 2."),
        chip_group(
            theme,
            "discord-timer",
            &[("Session", "session"), ("None", "none"), ("Total playtime", "total")],
            form.timer.as_str(),
            |f, v| f.timer = v.to_owned(),
            cx,
        ),
        theme,
    )))
}

fn render_artwork_card(
    view: &SettingsView,
    form: &DiscordForm,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    settings_card(theme)
        .child(card_title(
            "Artwork, Links & Extras",
            Some("The large cover image, corner badge, click-through, achievement flash, and party size. Buttons and asset keys have their own cards below."),
            theme,
        ))
        .child(setting_block(
            "Large image",
            Some("Artwork shown as the main card image; games without a remote https image fall back to the Lapis logo asset key."),
            chip_group(
                theme,
                "discord-large-image",
                &[("Cover", "cover"), ("Hero", "hero"), ("Icon", "icon"), ("Logo", "logo")],
                form.large_image.as_str(),
                |f, v| f.large_image = v.to_owned(),
                cx,
            ),
            theme,
        ))
        .child(text_block(
            theme,
            "Large image hover text",
            "Tokens work here, e.g. {title}",
            &view.discord_large_text_input,
        ))
        .child(divided_row(theme, setting_block(
            "Small image badge",
            Some("Corner badge on top of the large image. Uses uploaded asset keys (lapis, device, platform-<platform>)."),
            chip_group(
                theme,
                "discord-small-image",
                &[("Lapis logo", "lapis"), ("Platform", "platform"), ("Device", "device"), ("None", "none")],
                form.small_image.as_str(),
                |f, v| f.small_image = v.to_owned(),
                cx,
            ),
            theme,
        )))
        .child(text_block(
            theme,
            "Small image hover text",
            "Shown when hovering the badge, e.g. Lapis",
            &view.discord_small_text_input,
        ))
        .child(divided_row(theme, setting_block(
            "Clickable area",
            Some("Which part of the card links to the game's store page."),
            chip_group(
                theme,
                "discord-clickable",
                &[("Off", "off"), ("Title", "title"), ("Line 2", "line2"), ("Artwork", "art")],
                form.clickable.as_str(),
                |f, v| f.clickable = v.to_owned(),
                cx,
            ),
            theme,
        )))
        .child(divided_row(theme, setting_block(
            "Achievement flash",
            Some("Temporarily show a newly unlocked achievement before returning to the normal text."),
            chip_group_count(
                theme,
                "discord-flash",
                FLASH_OPTIONS,
                form.achievement_flash_seconds,
                |f, v| f.achievement_flash_seconds = v,
                cx,
            ),
            theme,
        )))
        .child(divided_row(theme, bool_row(
            theme,
            "discord-cfg-party",
            "Party size",
            "Show the party size when the game reports one.",
            form.party,
            |f, v| f.party = v,
            cx,
        )))
}

impl SettingsView {
    pub(super) fn queue_discord_save(&mut self, cx: &mut Context<Self>) {
        if self.busy_discord {
            self.discord_save_queued = true;
            return;
        }
        self.save_discord_config(cx);
    }

    fn reset_discord_form(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        self.apply_discord_form(DiscordForm::default(), window, cx);
        self.state.update(cx, |s, cx| {
            s.push_toast("Discord settings reset to defaults", ToastTone::Info, cx);
        });
    }

    pub(super) fn test_discord_presence(&mut self, cx: &mut Context<SettingsView>) {
        if let Some(form) = self.discord_form.as_mut() {
            form.enabled = true;
            form.browsing = true;
            form.privacy = if form.privacy == "off" {
                "full".to_owned()
            } else {
                form.privacy.clone()
            };
        }
        // Also make sure the launcher visibility host param is fresh.
        self.state.update(cx, |s, cx| {
            s.set_launcher_visible(true, cx);
            s.set_discord_browse_rpc(true, cx);
        });
        self.queue_discord_save(cx);
        self.state.update(cx, |s, cx| {
            s.push_toast(
                "Testing Discord presence — switch to Discord to see Browsing library.",
                ToastTone::Info,
                cx,
            );
            s.refresh_profile_after(std::time::Duration::from_secs(2), cx);
        });
        cx.notify();
    }

    fn save_discord_config(&mut self, cx: &mut Context<Self>) {
        let Some(mut form) = self.discord_form.clone() else {
            return;
        };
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
        let next = discord_config::apply(&form, &self.discord_original);
        let browsing = form.browsing;
        self.discord_form = Some(form);
        self.busy_discord = true;
        self.discord_save_queued = false;
        cx.notify();

        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                let saved = backend
                    .set_extension_config("lapis-discord".to_owned(), Value::Object(next))
                    .await?;
                // The engine restarts the service extension after a config change; give it a
                // moment to initialize before reading its new status.
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                let status = backend.discord_status().await.ok();
                Ok::<_, EngineError>((saved, status))
            },
            move |res, cx| {
                match res {
                    Ok((saved, status)) => {
                        let LoadedDiscordConfig { original, .. } =
                            discord_config::load(&saved.value);
                        let queued = weak
                            .update(cx, |this, cx| {
                                this.busy_discord = false;
                                this.discord_original = original;
                                let queued = this.discord_save_queued;
                                this.discord_save_queued = false;
                                if queued {
                                    // Save the newest form state after the in-flight save.
                                    this.save_discord_config(cx);
                                }
                                cx.notify();
                                queued
                            })
                            .unwrap_or(false);
                        state.update(cx, |s, cx| {
                            if let Some(st) = status {
                                s.apply_discord_status(st);
                            }
                            s.set_discord_browse_rpc(browsing, cx);
                            s.refresh_extensions(cx);
                            s.refresh_profile_after(std::time::Duration::from_millis(1600), cx);
                            s.refresh_profile_after(std::time::Duration::from_secs(11), cx);
                            if !queued {
                                s.push_toast(
                                    "Discord presence settings applied",
                                    ToastTone::Success,
                                    cx,
                                );
                            }
                        });
                    }
                    Err(err) => {
                        let _ = weak.update(cx, |this, cx| {
                            this.busy_discord = false;
                            this.discord_save_queued = false;
                            cx.notify();
                        });
                        state.update(cx, |s, cx| {
                            s.push_toast(
                                format!("Discord settings failed: {}", err.message),
                                ToastTone::Error,
                                cx,
                            )
                        });
                    }
                }
            },
        );
    }
}
