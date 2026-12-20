//! Live Discord connection card and status diagnostics panel (history, report, refresh).

use gpui::{Context, Div, InteractiveElement, ParentElement, Styled, div, px};
use gpui_kit::component::{
    Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_launcher_core::DiscordStatus;

use super::{SettingsView, card_title, settings_card};
use crate::discord_diag::{DiagnosticReportInput, ExtensionSummary, format_report};
use crate::state::ToastTone;
use crate::widgets::{LapisIcon, status_pill};

/// Live Discord connection card with problem + handshake hint (existing behavior).
pub(super) fn render_status_card(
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

fn fact_row(label: &'static str, value: String, theme: &Theme) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(12.0))
        .w_full()
        .py(px(5.0))
        .border_b_1()
        .border_color(theme.colors.border.opacity(0.35))
        .child(
            div()
                .w(px(170.0))
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(theme.colors.foreground)
                .child(value),
        )
}

fn yes_no(value: Option<bool>) -> String {
    match value {
        Some(true) => "Yes".to_owned(),
        Some(false) => "No".to_owned(),
        None => "Unknown (not polled yet)".to_owned(),
    }
}

fn extension_state_label(extension: &str) -> &'static str {
    match extension {
        "running" => "running",
        "notRunning" => "stopped / unusable",
        "notInstalled" => "not installed",
        _ => "active",
    }
}

fn format_local(ts: chrono::DateTime<chrono::Utc>) -> String {
    ts.with_timezone(&chrono::Local)
        .format("%Y-%m-%d %H:%M:%S")
        .to_string()
}

/// Status diagnostics panel (#42): facts, history, refresh, copy report.
pub(super) fn render_diagnostics_card(
    view: &SettingsView,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let (status, history, checked_at, last_error, extension_info) = {
        let state = view.state.read(cx);
        let ext = state.extensions.as_ref().and_then(|overview| {
            overview
                .extensions
                .iter()
                .find(|ext| ext.id == "lapis-discord")
                .map(|ext| {
                    format!(
                        "installed v{} · {} · {}",
                        ext.version,
                        if ext.enabled { "enabled" } else { "disabled" },
                        ext.problem
                            .as_deref()
                            .map(|p| format!("problem: {p}"))
                            .unwrap_or_else(|| "no load problem".to_owned())
                    )
                })
        });
        (
            state.discord_status.clone(),
            state.discord_history.clone(),
            state.discord_checked_at,
            state.discord_status_error.clone(),
            ext,
        )
    };
    let extension = status
        .as_ref()
        .map(|d| extension_state_label(&d.extension).to_owned())
        .unwrap_or_else(|| "Unknown (not polled yet)".to_owned());
    let problem = status
        .as_ref()
        .and_then(|d| d.problem.as_ref())
        .map(|p| format!("{}: {}", p.code, p.message))
        .unwrap_or_else(|| "None".to_owned());
    let handshake = match status
        .as_ref()
        .and_then(|d| d.problem.as_ref())
        .map(|p| p.code.as_str())
    {
        Some("discord.handshake") => {
            "Handshake did not complete. Check that the Discord application has Discord Social SDK enabled (Developer Portal → your app → Discord Social SDK → Getting Started → Submit), then Refresh. launcher re-polls 2 s and 11 s after config/App ID changes."
        }
        Some("discord.closed") | Some("discord.io") => {
            "The Discord connection dropped. lapis-discord reconnects on its own; its retry counter/backoff is internal and not reported in status."
        }
        Some("discord.application-id-missing") | Some("discord.invalid-setting") => {
            "No valid Discord Application ID is configured. Set one above; launcher re-polls shortly after saving."
        }
        Some("discord.library-missing") => {
            "lapis-discord lacks the library permission (or the engine is older). Grant it in Extensions → lapis-discord."
        }
        _ => {
            "No connection problem reported. Reconnect/backoff is managed inside lapis-discord and is not exposed in status; a handshake problem appears here when reported."
        }
    };
    let checked = checked_at
        .map(format_local)
        .unwrap_or_else(|| "Never".to_owned());
    let ext_summary = view.app_info.as_ref().map(|info| {
        format!(
            "Lapis Launcher {} · {} extension(s) loaded",
            info.version,
            view.state
                .read(cx)
                .extensions
                .as_ref()
                .map(|o| o.extensions.len())
                .unwrap_or(0)
        )
    });

    let mut card = settings_card(theme)
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(card_title(
                            "Status Diagnostics",
                            Some("Connection state, detected/app/extension details, handshake/backoff notes, recent status transitions, and a copyable diagnostic report. Everything here is local."),
                            theme,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .flex_shrink_0()
                        .child(
                            Button::new("discord-diag-copy")
                                .outline()
                                .with_size(Size::XSmall)
                                .label("Copy report")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let report = this.discord_report(cx);
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(report));
                                    this.state.update(cx, |s, cx| {
                                        s.push_toast(
                                            "Discord diagnostic report copied to clipboard",
                                            ToastTone::Info,
                                            cx,
                                        );
                                    });
                                })),
                        )
                        .child(
                            Button::new("discord-diag-refresh")
                                .primary()
                                .with_size(Size::XSmall)
                                .label("Refresh")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.update(cx, |s, cx| {
                                        s.refresh_profile(cx);
                                        s.push_toast(
                                            "Refreshing Discord status…",
                                            ToastTone::Info,
                                            cx,
                                        );
                                    });
                                })),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(fact_row("Local Discord detected", yes_no(status.as_ref().map(|d| d.detected)), theme))
                .child(fact_row(
                    "Discord link",
                    status.as_ref().map(|d| d.discord.clone()).unwrap_or_else(|| "Unknown".to_owned()),
                    theme,
                ))
                .child(fact_row(
                    "Presence showing",
                    yes_no(status.as_ref().map(|d| d.showing)),
                    theme,
                ))
                .child(fact_row("Extension state", extension, theme))
                .child(fact_row(
                    "Installed extension",
                    extension_info.unwrap_or_else(|| "Not listed in the extensions overview".to_owned()),
                    theme,
                ))
                .child(fact_row(
                    "Application ID",
                    format!(
                        "{} (host param)",
                        yes_no(status.as_ref().map(|d| d.application_id_configured))
                    ),
                    theme,
                ))
                .child(fact_row("Last problem", problem, theme))
                .child(fact_row("Handshake / backoff", handshake.to_owned(), theme))
                .child(fact_row(
                    "Polling",
                    "On startup, manual Refresh, and 2 s + 11 s after applying Discord config or App ID. lapis-discord owns the reconnect loop/backoff and does not report its retry count.".to_owned(),
                    theme,
                ))
                .child(fact_row("Last checked", checked, theme))
                .child(fact_row(
                    "Last status error",
                    last_error.unwrap_or_else(|| "None".to_owned()),
                    theme,
                )),
        );

    if let Some(summary) = ext_summary {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(summary),
        );
    }

    let mut history_div = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .w_full()
        .pt(px(8.0))
        .border_t_1()
        .border_color(theme.colors.border.opacity(0.6))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(theme.colors.foreground)
                .child(format!(
                    "Recent status transitions ({} kept)",
                    history.len()
                )),
        );
    if history.is_empty() {
        history_div = history_div.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No status polled yet. Use Refresh or wait for the first poll."),
        );
    }
    for (idx, entry) in history.iter().rev().enumerate() {
        let color = if entry.showing {
            theme.colors.success
        } else if entry.discord == "connected" {
            theme.colors.info
        } else if entry.detected {
            theme.colors.warning
        } else {
            theme.colors.muted_foreground
        };
        let mut line = div()
            .id(("discord-diag-history", idx))
            .flex()
            .items_start()
            .gap(px(8.0))
            .w_full()
            .py(px(3.0))
            .child(
                div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .mt(px(3.0))
                    .rounded_full()
                    .bg(color)
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.foreground)
                            .child(format!("{} · {}", format_local(entry.at), entry.summary())),
                    ),
            );
        if let Some(problem) = entry.problem_text() {
            line = line.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.warning)
                    .child(problem),
            );
        }
        history_div = history_div.child(line);
    }
    card.child(history_div)
}

impl SettingsView {
    /// Builds the plain-text diagnostic report for the clipboard.
    fn discord_report(&self, cx: &mut Context<SettingsView>) -> String {
        let state = self.state.read(cx);
        let extension = state.extensions.as_ref().and_then(|overview| {
            overview
                .extensions
                .iter()
                .find(|ext| ext.id == "lapis-discord")
                .map(|ext| ExtensionSummary {
                    version: ext.version.as_str(),
                    enabled: ext.enabled,
                    problem: ext.problem.as_deref(),
                })
        });
        let settings_summary = self.discord_form.as_ref().map(|form| {
            format!(
                "enabled={} privacy={} browsing={} hideAdult={} hideUnfocused={} idleHideMinutes={:?} timer={} largeImage={} smallImage={} clickable={} rules={} buttons={} name={}",
                form.enabled,
                form.privacy,
                form.browsing,
                form.hide_adult,
                form.hide_unfocused,
                form.idle_hide_minutes,
                form.timer,
                form.large_image,
                form.small_image,
                form.clickable,
                form.rules.len(),
                form.buttons.len(),
                form.name
            )
        });
        let launcher_version = self.app_info.as_ref().map(|info| info.version.as_str());
        format_report(&DiagnosticReportInput {
            generated_at: chrono::Utc::now(),
            launcher_version,
            extension,
            app_id_configured: state
                .discord_status
                .as_ref()
                .is_some_and(|d| d.application_id_configured),
            status: state.discord_status.as_ref(),
            checked_at: state.discord_checked_at,
            last_error: state.discord_status_error.as_deref(),
            history: &state.discord_history,
            settings_summary: settings_summary.as_deref(),
        })
    }
}
