//! Steam & Profile identity editor and Discord Rich Presence diagnostics & configuration.

use gpui::{
    Context, Div, ParentElement, SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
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

    let profiles = view.state.read(cx).identity_profiles.clone();
    let active_name = view.state.read(cx).active_identity_profile.clone();
    let mut profile_list = div().flex().flex_col().gap(px(6.0));
    if profiles.is_empty() {
        profile_list = profile_list.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No named profiles yet. Set Account Name / Steam64 ID / language above (or edit the saved values), then save them as a profile to quick-switch later."),
        );
    }
    for (idx, profile) in profiles.iter().enumerate() {
        let name = profile.name.clone();
        let apply_name = profile.name.clone();
        let delete_name = profile.name.clone();
        let is_active = active_name
            .as_deref()
            .is_some_and(|active| active.eq_ignore_ascii_case(&profile.name))
            || identity
                .as_ref()
                .is_some_and(|id| profile.matches_identity(id));
        profile_list = profile_list.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(if is_active {
                    theme.colors.success.opacity(0.5)
                } else {
                    theme.colors.border
                })
                .bg(theme.colors.muted)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(theme.colors.foreground)
                                        .child(name.clone()),
                                )
                                .when(is_active, |row| {
                                    row.child(status_pill("Active", theme.colors.success))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!(
                                    "{} · {} · {}",
                                    profile.account_name,
                                    profile.short_steam_id(),
                                    profile.language
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Button::new(("identity-profile-apply", idx))
                                .when(!is_active, |b| b.primary())
                                .when(is_active, |b| b.outline())
                                .with_size(Size::XSmall)
                                .disabled(busy)
                                .label("Quick switch")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.apply_identity_profile(apply_name.clone(), cx)
                                })),
                        )
                        .child(
                            Button::new(("identity-profile-delete", idx))
                                .danger()
                                .outline()
                                .with_size(Size::XSmall)
                                .disabled(busy)
                                .label("Delete")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_identity_profile(delete_name.clone(), cx)
                                })),
                        ),
                ),
        );
    }
    let profiles_card = settings_card(&theme)
        .child(card_title(
            "Emulator Identity Profiles",
            Some("Named account/Steam64/language profiles stored in preferences. Quick switch applies the profile to the backend Steam identity used by configs.user.ini and {StoreUserId} save paths; the emulator tab also exposes the same quick switch. Invalid IDs are refused by the backend."),
            &theme,
        ))
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(240.0))
                        .child(Input::new(&view.profile_name_input).cleanable(false)),
                )
                .child(
                    Button::new("identity-profile-save")
                        .outline()
                        .with_size(Size::XSmall)
                        .disabled(busy)
                        .label("Save current form as profile")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.save_profile_from_form(window, cx)
                        })),
                ),
        )
        .child(profile_list);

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
        .child(profiles_card)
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

    fn save_profile_from_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.profile_name_input.read(cx).value().trim().to_owned();
        let account_name = self.account_name_input.read(cx).value().trim().to_owned();
        let steam_id64 = self.steam_id_input.read(cx).value().trim().to_owned();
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
        let draft = Identity {
            account_name,
            steam_id64,
            language,
            generated: false,
        };
        let profile = crate::identity_profiles::IdentityProfile::from_identity(name, &draft);
        self.state
            .update(cx, |s, cx| s.save_identity_profile(profile, cx));
        self.profile_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    fn apply_identity_profile(&mut self, name: String, cx: &mut Context<Self>) {
        if self.busy_identity {
            return;
        }
        let profile = {
            let st = self.state.read(cx);
            crate::identity_profiles::find_profile(&st.identity_profiles, &name).cloned()
        };
        let Some(profile) = profile else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    format!("Identity profile not found: {name}"),
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        };
        self.busy_identity = true;
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        let applied_name = profile.name.clone();
        spawn_with_result(
            cx,
            async move { backend.set_identity(profile.to_identity()).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_identity = false;
                    cx.notify();
                });
                match res {
                    Ok(saved) => {
                        state.update(cx, |s, cx| {
                            s.identity = Some(saved);
                            s.active_identity_profile = Some(applied_name.clone());
                            s.persist_prefs();
                            s.log_event(format!("Identity profile applied: {applied_name}"));
                            s.push_toast(
                                format!("Switched identity profile: {applied_name}"),
                                ToastTone::Success,
                                cx,
                            );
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

    fn delete_identity_profile(&mut self, name: String, cx: &mut Context<Self>) {
        self.state
            .update(cx, |s, cx| s.delete_identity_profile(&name, cx));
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
