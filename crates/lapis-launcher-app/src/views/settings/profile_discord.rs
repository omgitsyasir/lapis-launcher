//! Steam & Profile identity editor and Discord Rich Presence diagnostics & configuration.

use gpui::{Context, Div, ParentElement, SharedString, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    select::{Select, SelectItem},
    theme::Theme,
};
use lapis_launcher_core::{DiscordStatus, Identity, steam_language::to_bcp47};

use super::{SettingsView, card_title, section_header, settings_card};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{LapisIcon, status_pill};

/// Selectable Steam language item for the profile language dropdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SteamLanguageItem {
    pub value: String,
    pub label: SharedString,
}

impl SelectItem for SteamLanguageItem {
    type Value = String;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }
}

enum IdentityOp {
    Save(Identity),
    Regenerate,
}

/// Renders the Steam & Profile settings section.
pub(super) fn render_steam_profile(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let identity = view.state.read(cx).identity.clone();
    let selected_lang = view
        .lang_select
        .read(cx)
        .selected_value()
        .cloned()
        .or_else(|| identity.as_ref().map(|i| i.language.clone()))
        .unwrap_or_else(|| "english".to_string());
    let bcp47 = to_bcp47(&selected_lang).unwrap_or("en");
    let busy = view.busy_identity;

    let form_card = settings_card(&theme)
        .child(card_title(
            "Steam Emulator Identity",
            Some("Used by the built-in Steam emulator (configs.user.ini) and {StoreUserId} save path resolution."),
            &theme,
        ))
        .child(
            div().flex().flex_col().gap(px(12.0))
                .child(
                    div().flex().flex_col().gap(px(6.0))
                        .child(field_label("Account Name", &theme))
                        .child(div().max_w(px(360.0)).child(Input::new(&view.account_name_input).cleanable(false))),
                )
                .child(
                    div().flex().flex_col().gap(px(6.0))
                        .child(field_label("Steam64 ID", &theme))
                        .child(
                            div().flex().flex_wrap().items_center().gap(px(8.0))
                                .child(div().w(px(260.0)).child(Input::new(&view.steam_id_input).cleanable(false)))
                                .child(
                                    Button::new("steam-regen-id").secondary().with_size(Size::Small).disabled(busy)
                                        .icon(Icon::new(IconName::RefreshCw)).label("Regenerate ID")
                                        .on_click(cx.listener(|this, _, _, cx| this.run_identity_op(IdentityOp::Regenerate, cx))),
                                ),
                        ),
                )
                .child(
                    div().flex().flex_col().gap(px(6.0))
                        .child(field_label("Steam Language", &theme))
                        .child(
                            div().flex().flex_wrap().items_center().gap(px(10.0))
                                .child(div().w(px(240.0)).child(
                                    Select::new(&view.lang_select).with_size(Size::Small)
                                        .menu_width(px(240.0)).placeholder("Select language…"),
                                ))
                                .child(status_pill(format!("BCP 47: {bcp47}"), theme.colors.info)),
                        ),
                ),
        )
        .child(
            div().pt(px(8.0)).border_t_1().border_color(theme.colors.border.opacity(0.6))
                .flex().items_center().justify_between().gap(px(12.0))
                .child(div().text_xs().text_color(theme.colors.muted_foreground).child(
                    if identity.as_ref().is_some_and(|i| i.generated) {
                        "Using auto-generated default identity until you save custom details."
                    } else {
                        "Custom Steam profile active."
                    },
                ))
                .child(
                    Button::new("steam-save-identity").primary().with_size(Size::Small).loading(busy)
                        .icon(Icon::new(IconName::Check)).label("Save")
                        .on_click(cx.listener(|this, _, _, cx| this.save_identity(cx))),
                ),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(section_header(
            "Steam & Profile",
            "Configure your offline emulator persona, Steam64 ID, and in-game language.",
            &theme,
        ))
        .child(form_card)
}

/// Renders the Discord Rich Presence status and custom Application ID section.
pub(super) fn render_discord(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let status = view.state.read(cx).discord_status.clone();
    let busy = view.busy_discord;

    let (detected_label, detected_color) = match status.as_ref().map(|d| d.detected) {
        Some(true) => ("Discord detected", theme.colors.success),
        Some(false) => ("Not detected", theme.colors.warning),
        None => ("Checking…", theme.colors.muted_foreground),
    };
    let (ext_label, ext_color) = match status.as_ref().map(|d| d.extension.as_str()) {
        Some("running") => ("Extension: running", theme.colors.success),
        Some("notRunning") => ("Extension: notRunning", theme.colors.warning),
        Some("notInstalled") => ("Extension: notInstalled", theme.colors.danger),
        Some(_) => ("Extension: active", theme.colors.info),
        None => ("Extension: —", theme.colors.muted_foreground),
    };
    let (presence_label, presence_color) = match &status {
        Some(d) if d.showing => ("Presence showing", theme.colors.success),
        Some(d) if d.discord == "connected" => ("Connected (idle/hidden)", theme.colors.info),
        Some(_) => ("Presence disconnected", theme.colors.muted_foreground),
        None => ("Presence unknown", theme.colors.muted_foreground),
    };
    let app_id_ok = status.as_ref().is_some_and(|d| d.application_id_configured);
    let problem_msg = status
        .as_ref()
        .and_then(|d| d.problem.as_ref())
        .map(|p| format!("{}: {}", p.code, p.message));

    let status_card = settings_card(&theme)
        .child(
            div().flex().flex_wrap().items_center().justify_between().gap(px(10.0))
                .child(div().flex().items_center().gap(px(10.0))
                    .child(Icon::new(LapisIcon::Discord).with_size(px(20.0)).text_color(theme.colors.primary))
                    .child(card_title("Live Discord Detection", Some("Probes local Discord IPC pipes/sockets and the lapis-discord extension."), &theme)))
                .child(
                    Button::new("discord-refresh-btn").secondary().with_size(Size::Small)
                        .icon(Icon::new(IconName::RefreshCw)).label("Refresh status")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.update(cx, |s, cx| {
                                s.refresh_profile(cx);
                                s.push_toast("Refreshing Discord status…", ToastTone::Info, cx);
                            });
                        })),
                ),
        )
        .child(
            div().flex().flex_wrap().gap(px(8.0))
                .child(status_pill(detected_label, detected_color))
                .child(status_pill(ext_label, ext_color))
                .child(status_pill(presence_label, presence_color))
                .child(status_pill(
                    if app_id_ok { "App ID configured" } else { "No App ID set" },
                    if app_id_ok { theme.colors.success } else { theme.colors.warning },
                )),
        )
        .when_some(problem_msg, |card, msg| {
            card.child(div().p(px(10.0)).rounded(px(8.0)).border_1().border_color(theme.colors.warning.opacity(0.45))
                .bg(theme.colors.warning.opacity(0.10)).text_xs().text_color(theme.colors.warning).child(msg))
        });

    let browse_rpc = view.state.read(cx).discord_browse_rpc;
    let browse_card = settings_card(&theme).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(card_title(
                "Show Presence While Browsing Launcher",
                Some("Displays 'Browsing library' on Discord when no game is running (useful for testing RPC too)."),
                &theme,
            ))
            .child(
                gpui_kit::component::switch::Switch::new("discord-browse-rpc-switch")
                    .checked(browse_rpc)
                    .on_change(cx.listener(|this, &next, _, cx| {
                        this.state.update(cx, |s, cx| s.set_discord_browse_rpc(next, cx));
                    })),
            ),
    );

    let app_id_card = settings_card(&theme)
        .child(card_title("Custom Discord Application ID", Some("Optional 15–24 digit override stored in host settings and forwarded to lapis-discord."), &theme))
        .child(
            div().flex().flex_wrap().items_center().gap(px(8.0))
                .child(div().w(px(280.0)).child(Input::new(&view.discord_app_id_input).cleanable(false)))
                .child(Button::new("discord-app-id-save").primary().with_size(Size::Small).loading(busy)
                    .icon(Icon::new(IconName::Check)).label("Save")
                    .on_click(cx.listener(|this, _, _, cx| this.save_discord_app_id(cx))))
                .child(Button::new("discord-app-id-clear").outline().with_size(Size::Small).disabled(busy).label("Clear")
                    .on_click(cx.listener(|this, _, _, cx| this.apply_discord_app_id(None, cx)))),
        );

    div().flex().flex_col().gap(px(18.0))
        .child(section_header("Discord Rich Presence", "Inspect live Discord client detection and customize your Rich Presence Application ID.", &theme))
        .child(status_card)
        .child(browse_card)
        .child(app_id_card)
}

fn field_label(text: &str, theme: &Theme) -> Div {
    div()
        .text_xs()
        .font_medium()
        .text_color(theme.colors.muted_foreground)
        .child(text.to_string())
}

impl SettingsView {
    fn save_identity(&mut self, cx: &mut Context<Self>) {
        let account_name = self.account_name_input.read(cx).value().to_string();
        let steam_id64 = self.steam_id_input.read(cx).value().to_string();
        let language = self
            .lang_select
            .read(cx)
            .selected_value()
            .cloned()
            .or_else(|| {
                self.state
                    .read(cx)
                    .identity
                    .as_ref()
                    .map(|i| i.language.clone())
            })
            .unwrap_or_else(|| "english".to_string());
        self.run_identity_op(
            IdentityOp::Save(Identity {
                account_name,
                steam_id64,
                language,
                generated: false,
            }),
            cx,
        );
    }

    fn run_identity_op(&mut self, op: IdentityOp, cx: &mut Context<Self>) {
        let ok_msg = match &op {
            IdentityOp::Save(_) => "Steam identity saved",
            IdentityOp::Regenerate => "Generated new Steam64 ID",
        };
        self.busy_identity = true;
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                match op {
                    IdentityOp::Save(id) => backend.set_identity(id).await,
                    IdentityOp::Regenerate => backend.regenerate_steam_id().await,
                }
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_identity = false;
                    cx.notify();
                });
                match res {
                    Ok(saved) => {
                        state.update(cx, |s, cx| {
                            s.identity = Some(saved);
                            s.push_toast(ok_msg, ToastTone::Success, cx);
                            cx.notify();
                        });
                        let _ = weak.update(cx, |this, cx| {
                            this.pending_sync_identity = true;
                            cx.notify();
                        });
                    }
                    Err(err) => {
                        state.update(cx, |s, cx| s.push_toast(err.message, ToastTone::Error, cx))
                    }
                }
            },
        );
    }

    fn save_discord_app_id(&mut self, cx: &mut Context<Self>) {
        let raw = self
            .discord_app_id_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        self.apply_discord_app_id((!raw.is_empty()).then_some(raw), cx);
    }

    fn apply_discord_app_id(&mut self, val: Option<String>, cx: &mut Context<Self>) {
        self.busy_discord = true;
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                let saved = backend.set_discord_app_id(val).await?;
                let status = backend.discord_status().await.ok();
                Ok::<(Option<String>, Option<DiscordStatus>), lapis_engine::EngineError>((
                    saved, status,
                ))
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_discord = false;
                    cx.notify();
                });
                match res {
                    Ok((saved, status)) => {
                        let msg = if saved.is_some() {
                            "Discord Application ID saved"
                        } else {
                            "Discord Application ID cleared"
                        };
                        let _ = weak.update(cx, |this, cx| {
                            this.pending_sync_discord = Some(saved);
                            cx.notify();
                        });
                        state.update(cx, |s, cx| {
                            if let Some(st) = status {
                                s.discord_status = Some(st);
                            }
                            s.push_toast(msg, ToastTone::Success, cx);
                            cx.notify();
                        });
                    }
                    Err(err) => {
                        state.update(cx, |s, cx| s.push_toast(err.message, ToastTone::Error, cx))
                    }
                }
            },
        );
    }
}
