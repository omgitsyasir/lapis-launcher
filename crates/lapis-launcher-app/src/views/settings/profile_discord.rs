//! Steam & Profile identity editor and Discord Rich Presence diagnostics & configuration.

use gpui::{Context, Div, ParentElement, SharedString, Styled, div, px};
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
use crate::widgets::status_pill;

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

    pub(super) fn save_discord_app_id(&mut self, cx: &mut Context<Self>) {
        let raw = self
            .discord_app_id_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        self.apply_discord_app_id((!raw.is_empty()).then_some(raw), cx);
    }

    pub(super) fn apply_discord_app_id(&mut self, val: Option<String>, cx: &mut Context<Self>) {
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
                            s.refresh_profile_after(std::time::Duration::from_millis(1600), cx);
                            s.refresh_profile_after(std::time::Duration::from_secs(11), cx);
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
