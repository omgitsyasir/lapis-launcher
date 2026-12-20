//! Per-game Scripts tab: pre-launch / post-launch / post-exit hooks with editor, clear,
//! test run (exit code, timeout, duration, stdout/stderr tails), and global enable toggle.

use std::rc::Rc;

use gpui::{
    AppContext, Context, Div, Hsla, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use lapis_domain::{GameEntity, GameScripts, ScriptHook, ScriptHookKind};

use super::{GameDetailView, detail_card, lucide_icon};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::views::scripts::{ScriptHookDialog, hook_kind_label, hook_of_kind, set_script_hook};
use crate::widgets::status_pill;

const HOOK_KINDS: [ScriptHookKind; 3] = [
    ScriptHookKind::PreLaunch,
    ScriptHookKind::PostLaunch,
    ScriptHookKind::PostExit,
];

fn kind_description(kind: ScriptHookKind) -> &'static str {
    match kind {
        ScriptHookKind::PreLaunch => "Runs before the game starts (after save snapshot checks).",
        ScriptHookKind::PostLaunch => "Runs right after the game process is launched.",
        ScriptHookKind::PostExit => "Runs after the game exits and saves are snapshotted.",
    }
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        format!("{}…", text.chars().take(max).collect::<String>())
    }
}

fn hook_summary(hook: &ScriptHook) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(script) = hook.script.as_deref().filter(|s| !s.trim().is_empty()) {
        parts.push(format!(
            "inline ({}): {}",
            hook.shell
                .map(|s| format!("{s:?}"))
                .unwrap_or_else(|| "default".into()),
            truncate(script.trim(), 90)
        ));
    } else {
        parts.push(format!("file: {}", hook.path));
    }
    if !hook.arguments.is_empty() {
        parts.push(format!("args: {}", hook.arguments.join(" ")));
    }
    parts.push(match hook.timeout_seconds {
        Some(secs) => format!("timeout {secs}s"),
        None => "default timeout".to_owned(),
    });
    if hook.continue_on_error {
        parts.push("continue on error".to_owned());
    }
    if hook.run_global {
        parts.push("runs global hook first".to_owned());
    }
    parts.join(" · ")
}

fn report_box(
    report: &Result<lapis_engine::ScriptReport, String>,
    theme: &gpui_kit::component::theme::Theme,
    fg: Hsla,
    muted: Hsla,
) -> Div {
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .p(px(10.0))
        .rounded(px(8.0));
    match report {
        Err(err) => col
            .border_1()
            .border_color(theme.colors.danger.opacity(0.45))
            .bg(theme.colors.danger.opacity(0.08))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.danger)
                    .child(format!("Test failed: {err}")),
            ),
        Ok(report) => {
            let ok = !report.timed_out && report.exit_code == Some(0);
            let color = if ok {
                theme.colors.success
            } else {
                theme.colors.warning
            };
            let exit = report
                .exit_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "none".to_owned());
            col = col
                .border_1()
                .border_color(color.opacity(0.45))
                .bg(color.opacity(0.08))
                .child(div().text_xs().text_color(color).child(format!(
                    "Exit {exit} · timed out: {} · {} ms",
                    if report.timed_out { "yes" } else { "no" },
                    report.duration_ms
                )));
            if !report.stdout_tail.trim().is_empty() {
                col = col.child(
                    div()
                        .text_xs()
                        .text_color(fg)
                        .child(format!("stdout: {}", report.stdout_tail.trim())),
                );
            }
            if !report.stderr_tail.trim().is_empty() {
                col = col.child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(format!("stderr: {}", report.stderr_tail.trim())),
                );
            }
            col
        }
    }
}

pub fn render_scripts_tab(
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
    let enabled = view.scripts_settings.as_ref().is_some_and(|s| s.enabled);
    let toggle_label = if enabled {
        "Disable all scripts"
    } else {
        "Enable scripts"
    };

    let header = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(lucide_icon("icons/terminal.svg", 15.0).text_color(accent))
                        .child(div().text_base().text_color(fg).child("Launch Scripts")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(status_pill(
                            if enabled {
                                "Global scripts enabled"
                            } else {
                                "Global scripts disabled"
                            },
                            if enabled {
                                theme.colors.success
                            } else {
                                theme.colors.warning
                            },
                        ))
                        .child(
                            Button::new("scripts-toggle-global")
                                .outline()
                                .small()
                                .label(toggle_label)
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_global_scripts(cx))),
                        ),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child("Hooks run only while global scripts are enabled (Settings → General → Launch Scripts). Test now always runs the hook in the game folder, even while disabled. Use a script file for multi-line scripts."),
        );

    let mut col = div().flex().flex_col().gap(px(16.0)).w_full().child(header);
    for kind in HOOK_KINDS {
        let hook = game.scripts.hook(kind);
        let mut card = detail_card(card_bg, border).child(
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
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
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
                                muted
                            },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(6.0))
                        .child(
                            Button::new(("script-edit", kind as usize))
                                .when(hook.is_none(), |b| b.primary())
                                .when(hook.is_some(), |b| b.outline())
                                .small()
                                .label(if hook.is_some() {
                                    "Edit hook"
                                } else {
                                    "Add hook"
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_script_dialog(kind, window, cx)
                                })),
                        )
                        .when(hook.is_some(), |row| {
                            row.child(
                                Button::new(("script-test", kind as usize))
                                    .outline()
                                    .small()
                                    .loading(view.script_testing == Some(kind))
                                    .disabled(view.script_testing.is_some())
                                    .label("Test now")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.test_script_hook(kind, cx)
                                    })),
                            )
                            .child(
                                Button::new(("script-clear", kind as usize))
                                    .danger()
                                    .outline()
                                    .small()
                                    .label("Clear")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.clear_script_hook(kind, cx)
                                    })),
                            )
                        }),
                ),
        );
        card = card.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(kind_description(kind)),
        );
        if let Some(hook) = hook {
            card = card.child(
                div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(theme.colors.background)
                    .border_1()
                    .border_color(border)
                    .text_xs()
                    .text_color(fg)
                    .child(hook_summary(hook)),
            );
        } else {
            card = card.child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child("No script hook configured for this phase."),
            );
        }
        if let Some(report) = view.script_reports.get(&kind) {
            card = card.child(report_box(report, &theme, fg, muted));
        }
        col = col.child(card);
    }
    col
}

impl GameDetailView {
    pub(super) fn open_script_dialog(
        &mut self,
        kind: ScriptHookKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let base_scripts: GameScripts = game.scripts.clone();
        let initial = game.scripts.hook(kind).cloned();
        let game_id = self.game_id;
        let weak = cx.entity().downgrade();
        let close_weak = cx.entity().downgrade();
        let save_state = self.state.clone();
        let dlg = cx.new(|cx| {
            ScriptHookDialog::new(
                Some(game_id),
                kind,
                initial,
                Rc::new(move |hook: Option<ScriptHook>, _window, cx| {
                    let Some(hook) = hook else {
                        return;
                    };
                    let mut next = base_scripts.clone();
                    set_script_hook(&mut next, kind, Some(hook));
                    let backend = save_state.read(cx).backend.clone();
                    let state_after = save_state.clone();
                    let weak_after = weak.clone();
                    spawn_with_result(
                        cx,
                        async move { backend.set_game_scripts(game_id, next).await },
                        move |res, cx| {
                            state_after.update(cx, |s, cx| match &res {
                                Ok(_) => {
                                    s.push_toast(
                                        format!("{} script hook saved", hook_kind_label(kind)),
                                        ToastTone::Success,
                                        cx,
                                    );
                                    s.refresh_games(cx);
                                }
                                Err(err) => s.push_toast(
                                    format!("Save script failed: {}", err.message),
                                    ToastTone::Error,
                                    cx,
                                ),
                            });
                            let _ = weak_after.update(cx, |this, cx| {
                                this.script_dialog = None;
                                if res.is_ok() {
                                    this.script_reports.remove(&kind);
                                    this.reload_all(cx);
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

    pub(super) fn clear_script_hook(&mut self, kind: ScriptHookKind, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let mut next = game.scripts.clone();
        set_script_hook(&mut next, kind, None);
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.set_game_scripts(game_id, next).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast(
                            format!("{} script hook cleared", hook_kind_label(kind)),
                            ToastTone::Info,
                            cx,
                        );
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Clear script failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| {
                    this.script_reports.remove(&kind);
                    this.reload_all(cx);
                });
            },
        );
    }

    pub(super) fn test_script_hook(&mut self, kind: ScriptHookKind, cx: &mut Context<Self>) {
        let Some(hook) = self.game(cx).and_then(|g| g.scripts.hook(kind).cloned()) else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    format!("No {} hook to test yet.", hook_kind_label(kind)),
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
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move {
                backend
                    .test_script(Some(game_id), hook_of_kind(kind), hook)
                    .await
            },
            move |res, cx| {
                let failed = res.is_err();
                let mapped = res.map_err(|e| e.message.clone());
                entity.update(cx, |this, cx| {
                    this.script_testing = None;
                    this.script_reports.insert(kind, mapped);
                    cx.notify();
                });
                state.update(cx, |s, cx| {
                    s.push_toast(
                        if failed {
                            format!("{} script test failed", hook_kind_label(kind))
                        } else {
                            format!("{} script test finished", hook_kind_label(kind))
                        },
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

    pub(super) fn toggle_global_scripts(&mut self, cx: &mut Context<Self>) {
        let mut next = self.scripts_settings.clone().unwrap_or_default();
        next.enabled = !next.enabled;
        self.scripts_settings = Some(next.clone());
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move { backend.set_scripts_settings(next).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(()) => s.push_toast("Global script setting updated", ToastTone::Success, cx),
                    Err(err) => s.push_toast(
                        format!("Script settings failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }
}
