//! Per-game and global launch script hook editor dialog (inline text or script file).

use std::rc::Rc;

use gpui::{
    App, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Editor, EditorState, Input, InputState},
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_domain::{Os, ScriptHook, ScriptHookKind, ScriptShell};
use lapis_engine::Hook;
use uuid::Uuid;

use crate::widgets::LapisIcon;

pub type ScriptSaveCb = Rc<dyn Fn(Option<ScriptHook>, &mut Window, &mut App)>;
pub type ScriptCloseCb = Rc<dyn Fn(&mut Window, &mut App)>;

/// Replaces (or clears) one hook slot of `GameScripts`.
pub fn set_script_hook(
    scripts: &mut lapis_domain::GameScripts,
    kind: ScriptHookKind,
    hook: Option<ScriptHook>,
) {
    match kind {
        ScriptHookKind::PreLaunch => scripts.pre_launch = hook,
        ScriptHookKind::PostLaunch => scripts.post_launch = hook,
        ScriptHookKind::PostExit => scripts.post_exit = hook,
    }
}

/// Maps a domain hook kind to the engine `Hook` enum used by `test_script`.
pub fn hook_of_kind(kind: ScriptHookKind) -> Hook {
    match kind {
        ScriptHookKind::PreLaunch => Hook::PreLaunch,
        ScriptHookKind::PostLaunch => Hook::PostLaunch,
        ScriptHookKind::PostExit => Hook::PostExit,
    }
}

/// Display label for a hook kind.
pub fn hook_kind_label(kind: ScriptHookKind) -> &'static str {
    match kind {
        ScriptHookKind::PreLaunch => "Pre-launch",
        ScriptHookKind::PostLaunch => "Post-launch",
        ScriptHookKind::PostExit => "Post-exit",
    }
}

fn current_os() -> Os {
    if cfg!(target_os = "windows") {
        Os::Windows
    } else if cfg!(target_os = "macos") {
        Os::Macos
    } else {
        Os::Linux
    }
}

fn make_input(
    window: &mut Window,
    cx: &mut Context<ScriptHookDialog>,
    placeholder: &str,
    initial: &str,
) -> Entity<InputState> {
    let placeholder = placeholder.to_owned();
    let initial = initial.to_owned();
    cx.new(|cx| {
        let mut input = InputState::new(window, cx);
        input.set_placeholder(placeholder, window, cx);
        if !initial.is_empty() {
            input.set_value(initial, window, cx);
        }
        input
    })
}

/// Modal editor for one script hook (`preLaunch`, `postLaunch`, or `postExit`).
pub struct ScriptHookDialog {
    pub game_id: Option<Uuid>,
    kind: ScriptHookKind,
    on_save: ScriptSaveCb,
    on_close: ScriptCloseCb,
    inline_mode: bool,
    shell: ScriptShell,
    path_input: Entity<InputState>,
    args_input: Entity<InputState>,
    script_input: Entity<EditorState>,
    timeout_input: Entity<InputState>,
    continue_on_error: bool,
    run_global: bool,
    error: Option<String>,
}

impl ScriptHookDialog {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        game_id: Option<Uuid>,
        kind: ScriptHookKind,
        initial: Option<ScriptHook>,
        on_save: ScriptSaveCb,
        on_close: ScriptCloseCb,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hook = initial.clone().unwrap_or_default();
        let inline_mode = hook.is_inline();
        let shell = hook
            .shell
            .unwrap_or_else(|| ScriptShell::default_for(current_os()));
        let args = hook.arguments.join(" ");
        let timeout = hook
            .timeout_seconds
            .map(|t| t.to_string())
            .unwrap_or_default();
        Self {
            game_id,
            kind,
            on_save,
            on_close,
            inline_mode,
            shell,
            path_input: make_input(window, cx, "C:\\scripts\\hook.ps1", &hook.path),
            args_input: make_input(window, cx, "Arguments separated by spaces", &args),
            script_input: {
                let initial = hook.script.clone().unwrap_or_default();
                cx.new(|cx| EditorState::new(window, cx).default_value(initial))
            },
            timeout_input: make_input(window, cx, "Timeout seconds (1-600)", &timeout),
            continue_on_error: hook.continue_on_error,
            run_global: hook.run_global,
            error: None,
        }
    }

    fn build_hook(&self, cx: &App) -> Result<ScriptHook, String> {
        let path = self.path_input.read(cx).value().trim().to_owned();
        let args: Vec<String> = self
            .args_input
            .read(cx)
            .value()
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let timeout_raw = self.timeout_input.read(cx).value().trim().to_owned();
        let timeout_seconds = if timeout_raw.is_empty() {
            None
        } else {
            let value = timeout_raw
                .parse::<u32>()
                .map_err(|_| "Timeout must be a whole number of seconds.".to_owned())?;
            if !(1..=600).contains(&value) {
                return Err("Timeout must be between 1 and 600 seconds.".to_owned());
            }
            Some(value)
        };
        let script_text = self.script_input.read(cx).value().trim().to_owned();
        if self.inline_mode {
            if script_text.is_empty() {
                return Err("Enter inline script text or switch to file mode.".to_owned());
            }
            Ok(ScriptHook {
                path: String::new(),
                arguments: args,
                timeout_seconds,
                continue_on_error: self.continue_on_error,
                script: Some(script_text),
                shell: Some(self.shell),
                run_global: self.run_global,
            })
        } else {
            if path.is_empty() {
                return Err(
                    "Enter an absolute script file path or switch to inline mode.".to_owned(),
                );
            }
            Ok(ScriptHook {
                path,
                arguments: args,
                timeout_seconds,
                continue_on_error: self.continue_on_error,
                script: None,
                shell: None,
                run_global: self.run_global,
            })
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.build_hook(cx) {
            Ok(hook) => (self.on_save)(Some(hook), window, cx),
            Err(err) => {
                self.error = Some(err);
                cx.notify();
            }
        }
    }

    fn render_shell_chip(
        &self,
        shell: ScriptShell,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.shell == shell;
        let supported = shell.supported_on(current_os());
        let label = match shell {
            ScriptShell::Powershell => "PowerShell",
            ScriptShell::Cmd => "cmd (Windows)",
            ScriptShell::Sh => "sh (Linux/macOS)",
        };
        div()
            .id(("script-shell", shell as usize))
            .px(px(9.0))
            .py(px(4.0))
            .rounded(px(7.0))
            .border_1()
            .border_color(if active {
                theme.colors.primary.opacity(0.7)
            } else {
                theme.colors.border
            })
            .bg(if active {
                theme.colors.primary.opacity(0.16)
            } else {
                theme.colors.muted
            })
            .text_xs()
            .text_color(if !supported {
                theme.colors.muted_foreground.opacity(0.5)
            } else if active {
                theme.colors.primary
            } else {
                theme.colors.muted_foreground
            })
            .when(supported, |d| {
                d.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.shell = shell;
                        cx.notify();
                    }))
            })
            .child(label)
    }
}

impl Render for ScriptHookDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let kind = self.kind;
        let title = match &self.game_id {
            Some(_) => format!("{} Script Hook", hook_kind_label(kind)),
            None => format!("Global {} Script Hook", hook_kind_label(kind)),
        };
        let heading = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                Icon::new(LapisIcon::ModChip)
                    .with_size(px(17.0))
                    .text_color(theme.colors.primary),
            )
            .child(
                div()
                    .text_base()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.colors.foreground)
                    .child(title),
            );

        let mode_chips = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(
                Button::new("script-mode-inline")
                    .when(self.inline_mode, |b| b.primary())
                    .when(!self.inline_mode, |b| b.outline())
                    .small()
                    .label("Inline text")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.inline_mode = true;
                        this.error = None;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("script-mode-file")
                    .when(!self.inline_mode, |b| b.primary())
                    .when(self.inline_mode, |b| b.outline())
                    .small()
                    .label("Script file")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.inline_mode = false;
                        this.error = None;
                        cx.notify();
                    })),
            );

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(heading)
            .child(mode_chips);
        if self.inline_mode {
            body = body
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Inline script (multi-line supported; executed in order)"),
                        )
                        .child(
                            Editor::new(&self.script_input)
                                .h(px(140.0))
                                .aria_label("Inline script"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Interpreter"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(6.0))
                                .child(self.render_shell_chip(ScriptShell::Powershell, &theme, cx))
                                .child(self.render_shell_chip(ScriptShell::Cmd, &theme, cx))
                                .child(self.render_shell_chip(ScriptShell::Sh, &theme, cx)),
                        ),
                );
        } else {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child("Absolute path to an existing script file"),
                    )
                    .child(Input::new(&self.path_input).cleanable(false)),
            );
        }
        body = body
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child("Arguments (optional)"),
                    )
                    .child(Input::new(&self.args_input).cleanable(false)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .w(px(200.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child("Timeout seconds (1-600, optional)"),
                    )
                    .child(Input::new(&self.timeout_input).cleanable(false)),
            )
            .child(
                Checkbox::new("script-continue-on-error")
                    .checked(self.continue_on_error)
                    .label("Continue on error (log failure instead of stopping the launch)")
                    .on_click(cx.listener(|this, next: &bool, _, cx| {
                        this.continue_on_error = *next;
                        cx.notify();
                    })),
            );
        if self.game_id.is_some() {
            body = body.child(
                Checkbox::new("script-run-global")
                    .checked(self.run_global)
                    .label("Run the global hook of the same kind first")
                    .on_click(cx.listener(|this, next: &bool, _, cx| {
                        this.run_global = *next;
                        cx.notify();
                    })),
            );
        }
        body = body.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Hook environment: LAPIS_GAME_ID, LAPIS_HOOK, LAPIS_INSTALL_DIR (when installed), LAPIS_PHASE. Scripts run only when global scripts are enabled; Test now works while disabled."),
        );

        let modal = div()
            .id("script-hook-dialog")
            .w(px(580.0))
            .max_h(px(640.0))
            .flex()
            .flex_col()
            .rounded(px(14.0))
            .bg(theme.colors.popover)
            .border_1()
            .border_color(theme.colors.border)
            .shadow_lg()
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .p(px(20.0))
                    .child(body),
            )
            .when_some(self.error.clone(), |d, err| {
                d.child(
                    div()
                        .mx(px(20.0))
                        .mb(px(8.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .bg(theme.colors.danger.opacity(0.14))
                        .border_1()
                        .border_color(theme.colors.danger.opacity(0.4))
                        .text_xs()
                        .text_color(theme.colors.danger)
                        .child(err),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .px(px(20.0))
                    .py(px(14.0))
                    .border_t_1()
                    .border_color(theme.colors.border)
                    .child(
                        Button::new("script-dialog-cancel")
                            .ghost()
                            .label("Cancel")
                            .on_click({
                                let close = self.on_close.clone();
                                move |_, w, cx| (close)(w, cx)
                            }),
                    )
                    .child(
                        Button::new("script-dialog-save")
                            .primary()
                            .icon(Icon::new(LapisIcon::MemoryCard).with_size(px(13.0)))
                            .label("Save hook")
                            .on_click(cx.listener(|this, _, w, cx| this.save(w, cx))),
                    ),
            );
        let close = self.on_close.clone();
        div()
            .id("script-dialog-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.colors.overlay.opacity(0.72))
            .on_click(move |_, w, cx| (close)(w, cx))
            .child(modal)
            .into_any_element()
    }
}
