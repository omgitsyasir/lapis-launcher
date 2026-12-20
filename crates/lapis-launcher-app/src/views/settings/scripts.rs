//! Global launch script hooks manager in Settings → General (edit, test, clear).

use std::rc::Rc;

use gpui::{
    AppContext, Context, Div, ParentElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{ScriptHook, ScriptHookKind, ScriptsSettings};

use super::{SettingsView, card_title, settings_card};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::views::scripts::{ScriptHookDialog, hook_kind_label, hook_of_kind, set_script_hook};
use crate::widgets::status_pill;

const HOOK_KINDS: [ScriptHookKind; 3] = [
    ScriptHookKind::PreLaunch,
    ScriptHookKind::PostLaunch,
    ScriptHookKind::PostExit,
];

fn hook_summary(hook: &ScriptHook) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(script) = hook.script.as_deref().filter(|s| !s.trim().is_empty()) {
        let preview: String = if script.chars().count() > 80 {
            format!("{}…", script.chars().take(80).collect::<String>())
        } else {
            script.trim().to_owned()
        };
        parts.push(format!("inline: {preview}"));
    } else {
        parts.push(format!("file: {}", hook.path));
    }
    if !hook.arguments.is_empty() {
        parts.push(format!("args: {}", hook.arguments.join(" ")));
    }
    match hook.timeout_seconds {
        Some(secs) => parts.push(format!("timeout {secs}s")),
        None => parts.push("default timeout".to_owned()),
    }
    if hook.continue_on_error {
        parts.push("continue on error".to_owned());
    }
    parts.join(" · ")
}

fn global_report_box(report: &Result<lapis_engine::ScriptReport, String>, theme: &Theme) -> Div {
    match report {
        Err(err) => div()
            .p(px(8.0))
            .rounded(px(7.0))
            .border_1()
            .border_color(theme.colors.danger.opacity(0.45))
            .bg(theme.colors.danger.opacity(0.08))
            .text_xs()
            .text_color(theme.colors.danger)
            .child(format!("Test failed: {err}")),
        Ok(report) => {
            let ok = !report.timed_out && report.exit_code == Some(0);
            let color = if ok {
                theme.colors.success
            } else {
                theme.colors.warning
            };
            let mut col = div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .p(px(8.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(color.opacity(0.45))
                .bg(color.opacity(0.08))
                .child(div().text_xs().text_color(color).child(format!(
                            "Exit {} · timed out: {} · {} ms",
                            report
                                .exit_code
                                .map(|c| c.to_string())
                                .unwrap_or_else(|| "none".into()),
                            if report.timed_out { "yes" } else { "no" },
                            report.duration_ms
                        )));
            if !report.stdout_tail.trim().is_empty() {
                col = col.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.foreground)
                        .child(format!("stdout: {}", report.stdout_tail.trim())),
                );
            }
            if !report.stderr_tail.trim().is_empty() {
                col = col.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("stderr: {}", report.stderr_tail.trim())),
                );
            }
            col
        }
    }
}

/// Global script hooks card rendered under General & Play.
pub(super) fn render_global_scripts(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let settings = view.scripts_settings.clone().unwrap_or_default();
    let enabled = settings.enabled;
    let mut card = settings_card(&theme)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(card_title(
                    "Global Launch Script Hooks",
                    Some("Pre-launch, post-launch, and post-exit scripts applied before or after a game's own hooks (when the game hook allows runGlobal). Global hooks run only while scripts are enabled above. Test now runs without enabling."),
                    &theme,
                ))
                .child(status_pill(
                    if enabled { "Enabled" } else { "Disabled" },
                    if enabled {
                        theme.colors.success
                    } else {
                        theme.colors.warning
                    },
                )),
        );
    for kind in HOOK_KINDS {
        let hook = settings.global.hook(kind);
        let mut row = div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .p(px(10.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.muted)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.colors.foreground)
                                    .child(hook_kind_label(kind)),
                            )
                            .child(status_pill(
                                if hook.is_some() {
                                    "Configured"
                                } else {
                                    "Not set"
                                },
                                if hook.is_some() {
                                    theme.colors.success
                                } else {
                                    theme.colors.muted_foreground
                                },
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(4.0))
                            .child(
                                Button::new(("global-script-edit", kind as usize))
                                    .when(hook.is_none(), |b| b.primary())
                                    .when(hook.is_some(), |b| b.outline())
                                    .with_size(gpui_kit::component::Size::XSmall)
                                    .label(if hook.is_some() { "Edit" } else { "Add hook" })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_global_script_dialog(kind, window, cx)
                                    })),
                            )
                            .when(hook.is_some(), |r| {
                                r.child(
                                    Button::new(("global-script-test", kind as usize))
                                        .outline()
                                        .with_size(gpui_kit::component::Size::XSmall)
                                        .loading(view.script_testing == Some(kind))
                                        .disabled(view.script_testing.is_some())
                                        .label("Test now")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.test_global_hook(kind, cx)
                                        })),
                                )
                                .child(
                                    Button::new(("global-script-clear", kind as usize))
                                        .danger()
                                        .outline()
                                        .with_size(gpui_kit::component::Size::XSmall)
                                        .label("Clear")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.clear_global_hook(kind, cx)
                                        })),
                                )
                            }),
                    ),
            );
        if let Some(hook) = hook {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(hook_summary(hook)),
            );
        }
        if let Some(report) = view.script_reports.get(&kind) {
            row = row.child(global_report_box(report, &theme));
        }
        card = card.child(row);
    }
    card
}

impl SettingsView {
    pub(super) fn open_global_script_dialog(
        &mut self,
        kind: ScriptHookKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let base = self.scripts_settings.clone().unwrap_or_default();
        let initial = base.global.hook(kind).cloned();
        let weak = cx.entity().downgrade();
        let close_weak = cx.entity().downgrade();
        let save_state = self.state.clone();
        let base_for_save = base.clone();
        let dlg = cx.new(|cx| {
            ScriptHookDialog::new(
                None,
                kind,
                initial,
                Rc::new(move |hook: Option<ScriptHook>, _window, cx| {
                    let Some(hook) = hook else {
                        return;
                    };
                    let mut next: ScriptsSettings = base_for_save.clone();
                    set_script_hook(&mut next.global, kind, Some(hook.clone()));
                    let backend = save_state.read(cx).backend.clone();
                    let state_after = save_state.clone();
                    let weak_after = weak.clone();
                    spawn_with_result(
                        cx,
                        async move { backend.set_scripts_settings(next).await },
                        move |res, cx| {
                            state_after.update(cx, |s, cx| match &res {
                                Ok(()) => s.push_toast(
                                    format!("Global {} script hook saved", hook_kind_label(kind)),
                                    ToastTone::Success,
                                    cx,
                                ),
                                Err(err) => s.push_toast(
                                    format!("Save global script failed: {}", err.message),
                                    ToastTone::Error,
                                    cx,
                                ),
                            });
                            let _ = weak_after.update(cx, |this, cx| {
                                this.script_dialog = None;
                                if res.is_ok() {
                                    let mut settings =
                                        this.scripts_settings.clone().unwrap_or_default();
                                    set_script_hook(&mut settings.global, kind, Some(hook.clone()));
                                    this.scripts_settings = Some(settings);
                                    this.script_reports.remove(&kind);
                                }
                                cx.notify();
                            });
                        },
                    );
                }),
                Rc::new(move |_, cx| {
                    let _ = close_weak.update(cx, |this, cx| {
                        this.script_dialog = None;
                        cx.notify();
                    });
                }),
                window,
                cx,
            )
        });
        self.script_dialog = Some((kind, dlg));
        cx.notify();
    }

    pub(super) fn clear_global_hook(&mut self, kind: ScriptHookKind, cx: &mut Context<Self>) {
        let mut next = self.scripts_settings.clone().unwrap_or_default();
        set_script_hook(&mut next.global, kind, None);
        self.scripts_settings = Some(next.clone());
        self.script_reports.remove(&kind);
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.set_scripts_settings(next).await },
            move |res, cx| {
                match &res {
                    Ok(()) => state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Global {} script hook cleared", hook_kind_label(kind)),
                            ToastTone::Info,
                            cx,
                        )
                    }),
                    Err(err) => state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Clear global script failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        )
                    }),
                }
                let _ = weak.update(cx, |this, cx| {
                    if res.is_err() {
                        this.scripts_settings = None;
                    }
                    cx.notify();
                });
            },
        );
    }

    pub(super) fn test_global_hook(&mut self, kind: ScriptHookKind, cx: &mut Context<Self>) {
        let hook = self
            .scripts_settings
            .as_ref()
            .and_then(|s| s.global.hook(kind).cloned());
        let Some(hook) = hook else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    format!("No global {} hook to test yet.", hook_kind_label(kind)),
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        };
        if self.script_testing.is_some() {
            return;
        }
        self.script_testing = Some(kind);
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let weak = cx.entity().downgrade();
        let state = self.state.clone();
        spawn_with_result(
            cx,
            async move { backend.test_script(None, hook_of_kind(kind), hook).await },
            move |res, cx| {
                let failed = res.is_err();
                let mapped = res.map_err(|e| e.message.clone());
                let _ = weak.update(cx, |this, cx| {
                    this.script_testing = None;
                    this.script_reports.insert(kind, mapped);
                    cx.notify();
                });
                state.update(cx, |s, cx| {
                    s.push_toast(
                        format!(
                            "Global {} script test {}",
                            hook_kind_label(kind),
                            if failed { "failed" } else { "finished" }
                        ),
                        if failed {
                            ToastTone::Error
                        } else {
                            ToastTone::Info
                        },
                        cx,
                    );
                });
            },
        );
    }
}
