//! Dismissible first-run onboarding wizard overlay.

use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
};

use crate::i18n;
use crate::state::{LauncherState, Route, SettingsSection};
use crate::views::shell::ShellView;
use crate::widgets::LapisIcon;

/// Number of onboarding steps (Data, Steam, Discord, Processors).
pub const STEP_COUNT: usize = 4;

fn step_meta(step: usize) -> (&'static str, &'static str, &'static str) {
    match step {
        0 => (
            "onboarding.data_title",
            "onboarding.data_desc",
            "Onboarding",
        ),
        1 => ("onboarding.steam_title", "onboarding.steam_desc", "Steam"),
        2 => (
            "onboarding.discord_title",
            "onboarding.discord_desc",
            "Discord",
        ),
        _ => (
            "onboarding.tools_title",
            "onboarding.tools_desc",
            "Steamless",
        ),
    }
}

fn info_pill(label: String, theme: &gpui_kit::component::theme::Theme) -> Div {
    div()
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .text_xs()
        .text_color(theme.colors.foreground)
        .child(label)
}

/// Renders the onboarding overlay when active or not yet completed.
pub fn render_onboarding(
    state_entity: &Entity<LauncherState>,
    cx: &mut Context<ShellView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let step = state_entity.read(cx).onboarding_step.min(STEP_COUNT - 1);
    let (title_key, desc_key, tag) = step_meta(step);

    let state_read = state_entity.read(cx);
    let data_dir_text = state_read
        .backend
        .data_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Managed by Lapis Launcher (app data folder)".to_owned());
    let identity_text = state_read
        .identity
        .as_ref()
        .map(|id| format!("{} · {}", id.account_name, id.steam_id64))
        .unwrap_or_else(|| {
            "No identity loaded yet — open Steam & Profile to configure.".to_owned()
        });
    let discord_text = state_read
        .discord_status
        .as_ref()
        .map(|d| {
            if d.detected {
                format!(
                    "lapis-discord detected · custom app ID configured: {}",
                    if d.application_id_configured {
                        "yes"
                    } else {
                        "no"
                    }
                )
            } else {
                "lapis-discord not detected yet · you can set a Discord Application ID later."
                    .to_owned()
            }
        })
        .unwrap_or_else(|| {
            "Discord status will appear after the extension connects. App ID is optional."
                .to_owned()
        });
    let mock = state_read.backend.is_mock();
    let engine_note = state_read
        .engine_status
        .as_ref()
        .map(|s| {
            if s.connected {
                "Engine: connected".to_owned()
            } else {
                "Engine: offline".to_owned()
            }
        })
        .unwrap_or_default();

    let body: Div = match step {
        0 => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(info_pill(format!("Data folder: {data_dir_text}"), &theme))
            .when(mock, |d| d.child(info_pill("Mock mode (in-memory fixtures, nothing written)".to_owned(), &theme)))
            .when(!engine_note.is_empty(), |d| d.child(info_pill(engine_note.clone(), &theme)))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Portable mode (--portable) keeps prefs, tools, and caches in a lapis-data folder beside the executable."),
            ),
        1 => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(info_pill(format!("Current identity: {identity_text}"), &theme))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Generated Steam profiles use this account name and Steam ID. Change them or add identity profiles in Settings → Steam & Profile."),
            ),
        2 => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(info_pill(discord_text, &theme))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Set a custom 17–20 digit Discord Application ID in Settings → Discord for your own Rich Presence art and name."),
            ),
        _ => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(info_pill(
                "Executable processors (Steamless CLI) unpack protected executables per game.".to_owned(),
                &theme,
            ))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Install or manage tools in Settings → Executable Processors. Per-game processor cards appear on each game's Overview."),
            ),
    };

    let deep_link = match step {
        1 => Some((SettingsSection::SteamProfile, "Open Steam & Profile")),
        2 => Some((SettingsSection::Discord, "Open Discord settings")),
        3 => Some((SettingsSection::Processors, "Open Processors")),
        _ => None,
    };

    let skip_e = state_entity.clone();
    let skip_bottom_e = state_entity.clone();
    let back_e = state_entity.clone();
    let next_e = state_entity.clone();
    let finish_e = state_entity.clone();

    let mut dots = div().flex().items_center().gap(px(6.0));
    for idx in 0..STEP_COUNT {
        dots = dots.child(
            div()
                .w(px(if idx == step { 18.0 } else { 7.0 }))
                .h(px(7.0))
                .rounded_full()
                .bg(if idx == step {
                    theme.colors.primary
                } else {
                    theme.colors.border
                }),
        );
    }

    let mut card = div()
        .id("onboarding-card")
        .relative()
        .w(px(600.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .p(px(24.0))
        .rounded(px(14.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.popover)
        .shadow_lg()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            Icon::new(LapisIcon::LapisMono)
                                .with_size(px(22.0))
                                .text_color(theme.colors.primary),
                        )
                        .child(
                            div()
                                .text_lg()
                                .font_bold()
                                .text_color(theme.colors.foreground)
                                .child(i18n::tr(title_key)),
                        ),
                )
                .child(
                    Button::new("onboarding-close")
                        .ghost()
                        .with_size(Size::XSmall)
                        .icon(IconName::Close)
                        .tooltip(i18n::tr("common.skip"))
                        .on_click(move |_, _, cx| {
                            skip_e.update(cx, |s, cx| s.complete_onboarding(cx));
                        }),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.primary)
                .child(format!(
                    "STEP {} OF {} · {}",
                    step + 1,
                    STEP_COUNT,
                    tag.to_uppercase()
                )),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child(i18n::tr(desc_key)),
        )
        .child(body);

    if let Some((section, label)) = deep_link {
        let deep_e = state_entity.clone();
        card = card.child(
            Button::new("onboarding-deep-link")
                .outline()
                .with_size(Size::Small)
                .label(label)
                .on_click(move |_, _, cx| {
                    deep_e.update(cx, |s, cx| {
                        s.complete_onboarding(cx);
                        s.navigate(Route::Settings(section), cx);
                    });
                }),
        );
    }

    card = card.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .pt(px(6.0))
            .child(dots)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .when(step > 0, |row| {
                        row.child(
                            Button::new("onboarding-back")
                                .ghost()
                                .with_size(Size::Small)
                                .label(i18n::tr("common.back"))
                                .on_click(move |_, _, cx| {
                                    back_e.update(cx, |s, cx| {
                                        s.set_onboarding_step(step.saturating_sub(1), cx);
                                    });
                                }),
                        )
                    })
                    .when(step + 1 < STEP_COUNT, |row| {
                        row.child(
                            Button::new("onboarding-next")
                                .primary()
                                .with_size(Size::Small)
                                .label(i18n::tr("common.next"))
                                .on_click(move |_, _, cx| {
                                    next_e.update(cx, |s, cx| {
                                        s.set_onboarding_step(step + 1, cx);
                                    });
                                }),
                        )
                    })
                    .when(step + 1 >= STEP_COUNT, |row| {
                        row.child(
                            Button::new("onboarding-finish")
                                .primary()
                                .with_size(Size::Small)
                                .label(i18n::tr("common.finish"))
                                .on_click(move |_, _, cx| {
                                    finish_e.update(cx, |s, cx| s.complete_onboarding(cx));
                                }),
                        )
                    })
                    .child(
                        Button::new("onboarding-skip")
                            .ghost()
                            .with_size(Size::Small)
                            .label(i18n::tr("common.skip"))
                            .on_click(move |_, _, cx| {
                                skip_bottom_e.update(cx, |s, cx| s.complete_onboarding(cx));
                            }),
                    ),
            ),
    );

    div()
        .id("onboarding-backdrop")
        .occlude()
        .absolute()
        .inset(px(0.0))
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .bg(theme.colors.overlay.opacity(0.72))
        .child(card)
}
