//! Discord Rich Presence settings: live status, App ID, and lapis-discord customization.

use gpui::{Context, Div, Entity, ParentElement, StatefulInteractiveElement, Styled, div, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    switch::Switch,
    theme::Theme,
};
use lapis_engine::EngineError;
use lapis_launcher_core::DiscordStatus;
use serde_json::Value;

use super::discord_config::{self, DiscordForm, LoadedDiscordConfig};
use super::{
    SettingsView, card_title, choice_chip, divided_row, section_header, setting_block, setting_row,
    settings_card,
};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{LapisIcon, status_pill};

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
                "Live diagnostics, your Discord App ID, and presence options for the lapis-discord extension.",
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
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.discord_form = Some(DiscordForm::default());
                            this.queue_discord_save(cx);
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
        .child(render_status_card(status.as_ref(), &theme, cx))
        .child(render_app_id_card(view, &theme, cx));

    match view.discord_form.as_ref() {
        Some(form) => page
            .child(render_behavior_card(form, &theme, cx))
            .child(render_content_card(view, form, &theme, cx))
            .child(render_artwork_card(view, form, &theme, cx)),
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

fn render_status_card(
    status: Option<&DiscordStatus>,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let (detected_label, detected_color) = match status.map(|d| d.detected) {
        Some(true) => ("Discord detected", theme.colors.success),
        Some(false) => ("Not detected", theme.colors.warning),
        None => ("Checking…", theme.colors.muted_foreground),
    };
    let (ext_label, ext_color) = match status.map(|d| d.extension.as_str()) {
        Some("running") => ("Extension: running", theme.colors.success),
        Some("notRunning") => ("Extension: stopped", theme.colors.warning),
        Some("notInstalled") => ("Extension: not installed", theme.colors.danger),
        Some(_) => ("Extension: active", theme.colors.info),
        None => ("Extension: —", theme.colors.muted_foreground),
    };
    let (presence_label, presence_color) = match status {
        Some(d) if d.showing => ("Presence showing", theme.colors.success),
        Some(d) if d.discord == "connected" => ("Connected (idle / hidden)", theme.colors.info),
        Some(_) => ("Presence not showing", theme.colors.muted_foreground),
        None => ("Presence unknown", theme.colors.muted_foreground),
    };
    let app_id_ok = status.is_some_and(|d| d.application_id_configured);
    let problem = status.and_then(|d| d.problem.as_ref());
    let problem_msg = problem.map(|p| format!("{}: {}", p.code, p.message));
    let hint = status.is_some_and(|d| {
        d.extension == "running"
            && d.detected
            && !d.showing
            && d.problem.as_ref().is_none_or(|p| {
                matches!(
                    p.code.as_str(),
                    "discord.handshake" | "discord.closed" | "discord.io"
                )
            })
    });

    let mut card = settings_card(theme)
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_start()
                        .gap(px(10.0))
                        .child(
                            Icon::new(LapisIcon::Discord)
                                .with_size(px(20.0))
                                .flex_shrink_0()
                                .text_color(theme.colors.primary),
                        )
                        .child(card_title(
                            "Live Discord Connection",
                            Some("Probes local Discord IPC pipes/sockets and the lapis-discord extension status."),
                            theme,
                        )),
                )
                .child(
                    Button::new("discord-refresh-btn")
                        .secondary()
                        .with_size(Size::Small)
                        .flex_shrink_0()
                        .icon(Icon::new(IconName::RefreshCw))
                        .label("Refresh")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.update(cx, |s, cx| {
                                s.refresh_profile(cx);
                                s.push_toast("Refreshing Discord status…", ToastTone::Info, cx);
                            });
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .child(status_pill(detected_label, detected_color))
                .child(status_pill(ext_label, ext_color))
                .child(status_pill(presence_label, presence_color))
                .child(status_pill(
                    if app_id_ok { "App ID configured" } else { "No App ID set" },
                    if app_id_ok { theme.colors.success } else { theme.colors.warning },
                )),
        );
    if let Some(msg) = problem_msg {
        card = card.child(
            div()
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.warning.opacity(0.45))
                .bg(theme.colors.warning.opacity(0.10))
                .text_xs()
                .text_color(theme.colors.warning)
                .child(msg),
        );
    }
    if hint {
        card = card.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.info.opacity(0.4))
                .bg(theme.colors.info.opacity(0.08))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(
                    div()
                        .font_semibold()
                        .text_color(theme.colors.info)
                        .child("RPC handshake did not complete"),
                )
                .child(
                    "If this Discord application was created recently, enable Discord Social SDK for it: \
                     Discord Developer Portal → your app → Discord Social SDK → Getting Started → Submit. \
                     Discord accepts the App ID but silently ignores the RPC handshake until the Social SDK is enabled. \
                     Invalid IDs are closed immediately with “Invalid Client ID”.",
                ),
        );
    }
    card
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
        .child(divided_row(
            theme,
            bool_row(
                theme,
                "discord-cfg-browsing",
                "Show presence while browsing",
                "Show “Browsing library” while the launcher window is visible and no game is running.",
                form.browsing,
                |f, v| f.browsing = v,
                cx,
            ),
        ))
        .child(divided_row(
            theme,
            setting_block(
                "Privacy level",
                Some("Full shows game details; Game only hides secondary lines; Generic shows a plain “Playing a game”; Off hides everything."),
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
            ),
        ))
        .child(divided_row(
            theme,
            bool_row(
                theme,
                "discord-cfg-hide-adult",
                "Hide adult games",
                "Show nothing for games tagged NSFW or adult.",
                form.hide_adult,
                |f, v| f.hide_adult = v,
                cx,
            ),
        ))
        .child(divided_row(
            theme,
            bool_row(
                theme,
                "discord-cfg-hide-unfocused",
                "Hide when unfocused",
                "Hide the card while the game window is not in front (when Lapis can read the foreground process).",
                form.hide_unfocused,
                |f, v| f.hide_unfocused = v,
                cx,
            ),
        ))
        .child(divided_row(
            theme,
            setting_block(
                "Hide when idle",
                Some("Hide the presence after this much keyboard/mouse inactivity (also applies while browsing)."),
                chip_group_count(
                    theme,
                    "discord-idle",
                    IDLE_OPTIONS,
                    form.idle_hide_minutes,
                    |f, v| f.idle_hide_minutes = v,
                    cx,
                ),
                theme,
            ),
        ))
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
        .child(divided_row(
            theme,
            setting_block(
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
            ),
        ))
        .child(divided_row(
            theme,
            setting_block(
                "Line 1",
                Some("First line under the game name. Custom templates support {title}, {status}, {achievements}, {playtime}, and {field:key} tokens."),
                chip_group(
                    theme,
                    "discord-line1",
                    LINE_PRESETS,
                    form.line1_preset.as_str(),
                    |f, v| f.line1_preset = v.to_owned(),
                    cx,
                ),
                theme,
            ),
        ));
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
    card.child(divided_row(
        theme,
        setting_block(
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
        ),
    ))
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
            Some("The large cover image, corner badge, click-through, party size, and buttons."),
            theme,
        ))
        .child(divided_row(
            theme,
            setting_block(
                "Large image",
                Some("Artwork shown as the main card image; games without it show the Lapis logo."),
                chip_group(
                    theme,
                    "discord-large-image",
                    &[("Cover", "cover"), ("Hero", "hero"), ("Icon", "icon"), ("Lapis logo", "logo")],
                    form.large_image.as_str(),
                    |f, v| f.large_image = v.to_owned(),
                    cx,
                ),
                theme,
            ),
        ))
        .child(text_block(
            theme,
            "Large image hover text",
            "Tokens work here, e.g. {title}",
            &view.discord_large_text_input,
        ))
        .child(divided_row(
            theme,
            setting_block(
                "Small image badge",
                Some("Corner badge on top of the large image."),
                chip_group(
                    theme,
                    "discord-small-image",
                    &[("Lapis logo", "lapis"), ("Platform", "platform"), ("Device", "device"), ("None", "none")],
                    form.small_image.as_str(),
                    |f, v| f.small_image = v.to_owned(),
                    cx,
                ),
                theme,
            ),
        ))
        .child(text_block(
            theme,
            "Small image hover text",
            "Shown when hovering the badge, e.g. Lapis",
            &view.discord_small_text_input,
        ))
        .child(divided_row(
            theme,
            setting_block(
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
            ),
        ))
        .child(divided_row(
            theme,
            setting_block(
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
            ),
        ))
        .child(divided_row(
            theme,
            bool_row(
                theme,
                "discord-cfg-party",
                "Party size",
                "Show the party size when the game reports one.",
                form.party,
                |f, v| f.party = v,
                cx,
            ),
        ))
        .child(divided_row(
            theme,
            bool_row(
                theme,
                "discord-cfg-store-button",
                "Steam store page button",
                "Adds a link button under the card (only other users see buttons).",
                form.show_store_button,
                |f, v| f.show_store_button = v,
                cx,
            ),
        ))
        .child(divided_row(
            theme,
            bool_row(
                theme,
                "discord-cfg-wiki-button",
                "PCGamingWiki button",
                "Adds a PCGamingWiki link button when the game has a Steam App ID.",
                form.show_pcgamingwiki_button,
                |f, v| f.show_pcgamingwiki_button = v,
                cx,
            ),
        ))
        .child(
            div()
                .pt(px(4.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(
                    "Advanced options (privacy rules by tag/collection, Steam rich-presence fields, custom buttons, \
                     and per-game overrides) stay in the extension config and each game's settings; saving here \
                     preserves them.",
                ),
        )
}

fn text_block(theme: &Theme, title: &str, desc: &str, input: &Entity<InputState>) -> Div {
    setting_block(
        title,
        Some(desc),
        div()
            .w_full()
            .max_w(px(460.0))
            .child(Input::new(input).cleanable(false)),
        theme,
    )
}

#[allow(clippy::too_many_arguments)]
fn bool_row(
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

fn chip_group(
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

fn chip_group_count(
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

impl SettingsView {
    fn queue_discord_save(&mut self, cx: &mut Context<Self>) {
        if self.busy_discord {
            self.discord_save_queued = true;
            return;
        }
        self.save_discord_config(cx);
    }

    fn test_discord_presence(&mut self, cx: &mut Context<SettingsView>) {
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
                                s.discord_status = Some(st);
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
