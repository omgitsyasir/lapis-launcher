//! Per-game launch actions editor: add, edit, reorder, remove and pick the primary action.

use std::collections::BTreeMap;

use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size, WindowExt,
    alert::Alert,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
};
use lapis_domain::{
    ActionKind, Arch, CanonicalId, GameEntity, LaunchAction, Os, Runtime, assign_action_ids,
    split_args,
};

use super::dialogs::{ModalCtx, make_input, modal_footer};
use crate::state::LauncherState;

const RUNTIMES: [(Runtime, &str); 3] = [
    (Runtime::Native, "Native"),
    (Runtime::Wine, "Wine"),
    (Runtime::Proton, "Proton"),
];
const KINDS: [(ActionKind, &str); 6] = [
    (ActionKind::Game, "Game"),
    (ActionKind::Tool, "Tool"),
    (ActionKind::Config, "Config"),
    (ActionKind::Server, "Server"),
    (ActionKind::Editor, "Editor"),
    (ActionKind::Other, "Other"),
];

struct ActionDraft {
    id: String,
    name: Entity<InputState>,
    exe: Entity<InputState>,
    args: Entity<InputState>,
    cwd: Entity<InputState>,
    env: Entity<InputState>,
    runtime: Runtime,
    kind: ActionKind,
    is_primary: bool,
    os: Vec<Os>,
    requires_dlc: Option<CanonicalId>,
    branch: Option<String>,
    arch: Option<Arch>,
    pending: bool,
}

impl ActionDraft {
    fn from_action(
        action: &LaunchAction,
        window: &mut Window,
        cx: &mut Context<ActionDialog>,
    ) -> Self {
        let env_text = action
            .env
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ");
        Self {
            id: action.id.clone(),
            name: make_input("Action name", &action.name, window, cx),
            exe: make_input(
                "Executable (relative to install dir or absolute)",
                &action.executable,
                window,
                cx,
            ),
            args: make_input(
                "Arguments (quoted values allowed)",
                &format_args(&action.arguments),
                window,
                cx,
            ),
            cwd: make_input(
                "Working directory (optional)",
                action.working_dir.as_deref().unwrap_or(""),
                window,
                cx,
            ),
            env: make_input("Environment: KEY=VALUE; KEY2=VALUE2", &env_text, window, cx),
            runtime: action.runtime,
            kind: action.kind,
            is_primary: action.is_primary,
            os: action.os.clone(),
            requires_dlc: action.requires_dlc.clone(),
            branch: action.branch.clone(),
            arch: action.arch,
            pending: action.pending,
        }
    }

    fn to_action(&self, cx: &mut Context<ActionDialog>) -> Result<LaunchAction, String> {
        let name = self.name.read(cx).value().trim().to_string();
        let exe = self.exe.read(cx).value().trim().to_string();
        if name.is_empty() {
            return Err("Every action needs a name.".into());
        }
        if exe.is_empty() {
            return Err(format!("Action \"{name}\" needs an executable."));
        }
        let args_raw = self.args.read(cx).value().trim().to_string();
        let arguments = if args_raw.is_empty() {
            Vec::new()
        } else {
            split_args(&args_raw).map_err(|e| format!("Arguments for \"{name}\": {e}"))?
        };
        let cwd = self.cwd.read(cx).value().trim().to_string();
        let mut env = BTreeMap::new();
        for pair in self.env.read(cx).value().split(';') {
            let pair = pair.trim();
            if pair.is_empty() {
                continue;
            }
            if let Some((k, v)) = pair.split_once('=') {
                let key = k.trim();
                if !key.is_empty() {
                    env.insert(key.to_owned(), v.trim().to_owned());
                }
            }
        }
        Ok(LaunchAction {
            id: self.id.clone(),
            name,
            executable: exe,
            arguments,
            working_dir: (!cwd.is_empty()).then_some(cwd),
            is_primary: self.is_primary,
            os: self.os.clone(),
            runtime: self.runtime,
            env,
            requires_dlc: self.requires_dlc.clone(),
            branch: self.branch.clone(),
            arch: self.arch,
            kind: self.kind,
            pending: self.pending,
        })
    }
}

fn format_args(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            let needs_quotes = arg.is_empty() || arg.chars().any(|c| c.is_whitespace() || c == '"');
            if needs_quotes {
                format!("\"{}\"", arg.replace('\\', "\\\\").replace('"', "\\\""))
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Modal dialog for editing a game's launch actions.
pub struct ActionDialog {
    ctx: ModalCtx,
    drafts: Vec<ActionDraft>,
}

impl ActionDialog {
    pub(super) fn new(
        state: Entity<LauncherState>,
        game: &GameEntity,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let drafts = game
            .actions
            .iter()
            .map(|action| ActionDraft::from_action(action, window, cx))
            .collect();
        Self {
            ctx: ModalCtx::new(state, game.id, on_close),
            drafts,
        }
    }

    fn add_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drafts.push(ActionDraft {
            id: String::new(),
            name: make_input("Action name", "", window, cx),
            exe: make_input(
                "Executable (relative to install dir or absolute)",
                "",
                window,
                cx,
            ),
            args: make_input("Arguments (quoted values allowed)", "", window, cx),
            cwd: make_input("Working directory (optional)", "", window, cx),
            env: make_input("Environment: KEY=VALUE; KEY2=VALUE2", "", window, cx),
            runtime: Runtime::Native,
            kind: ActionKind::Game,
            is_primary: self.drafts.is_empty(),
            os: Vec::new(),
            requires_dlc: None,
            branch: None,
            arch: None,
            pending: false,
        });
        cx.notify();
    }

    fn set_primary(&mut self, idx: usize, cx: &mut Context<Self>) {
        for (i, draft) in self.drafts.iter_mut().enumerate() {
            draft.is_primary = i == idx;
        }
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        if self.drafts.is_empty() {
            self.ctx.error = Some("Add at least one launch action.".into());
            cx.notify();
            return;
        }
        let mut actions = Vec::with_capacity(self.drafts.len());
        for draft in &self.drafts {
            match draft.to_action(cx) {
                Ok(action) => actions.push(action),
                Err(msg) => {
                    self.ctx.error = Some(msg);
                    cx.notify();
                    return;
                }
            }
        }
        if !actions.iter().any(|a| a.is_primary)
            && let Some(first) = actions.first_mut()
        {
            first.is_primary = true;
        }
        // Keep only the first primary so the engine always knows which action to run.
        let mut seen_primary = false;
        for action in &mut actions {
            if action.is_primary {
                if seen_primary {
                    action.is_primary = false;
                }
                seen_primary = true;
            }
        }
        assign_action_ids(&mut actions);
        let backend = self.ctx.state.read(cx).backend.clone();
        let game_id = self.ctx.game_id;
        self.ctx.run_op(
            window,
            cx,
            "Launch actions updated",
            "Launch action update failed",
            false,
            |d| &mut d.ctx,
            async move { backend.set_game_actions(game_id, actions).await },
        );
    }
}

fn field(
    label: &'static str,
    input: &Entity<InputState>,
    theme: &gpui_kit::component::theme::Theme,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(Input::new(input))
}

impl Render for ActionDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (fg, muted, border) = (
            theme.colors.foreground,
            theme.colors.muted_foreground,
            theme.colors.border,
        );
        let busy = self.ctx.busy;
        let accent = theme.colors.primary;
        let count = self.drafts.len();
        let mut body = div().flex().flex_col().gap(px(12.0));
        for (i, draft) in self.drafts.iter().enumerate() {
            let runtime = draft.runtime;
            let kind = draft.kind;
            let is_primary = draft.is_primary;
            let mut runtime_row = div().flex().items_center().flex_wrap().gap(px(4.0));
            for (idx, (value, label)) in RUNTIMES.into_iter().enumerate() {
                runtime_row = runtime_row.child(
                    Button::new(("action-runtime", i * 8 + idx))
                        .xsmall()
                        .when(runtime == value, |b| b.primary())
                        .when(runtime != value, |b| b.outline())
                        .disabled(busy)
                        .label(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(d) = this.drafts.get_mut(i) {
                                d.runtime = value;
                            }
                            cx.notify();
                        })),
                );
            }
            let mut kind_row = div().flex().items_center().flex_wrap().gap(px(4.0));
            for (idx, (value, label)) in KINDS.into_iter().enumerate() {
                kind_row = kind_row.child(
                    Button::new(("action-kind", i * 8 + idx))
                        .xsmall()
                        .when(kind == value, |b| b.primary())
                        .when(kind != value, |b| b.outline())
                        .disabled(busy)
                        .label(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(d) = this.drafts.get_mut(i) {
                                d.kind = value;
                            }
                            cx.notify();
                        })),
                );
            }
            let card = div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .p(px(12.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(if is_primary {
                    accent.opacity(0.55)
                } else {
                    border
                })
                .bg(theme.colors.secondary.opacity(0.45))
                .child(
                    div()
                        .flex()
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
                                        .text_color(fg)
                                        .child(format!("Action {}", i + 1)),
                                )
                                .when(is_primary, |r| {
                                    r.child(super::status_badge("Primary", accent, border))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    Button::new(("action-up", i))
                                        .ghost()
                                        .xsmall()
                                        .disabled(busy || i == 0)
                                        .label("↑")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if i > 0 {
                                                this.drafts.swap(i - 1, i);
                                                cx.notify();
                                            }
                                        })),
                                )
                                .child(
                                    Button::new(("action-down", i))
                                        .ghost()
                                        .xsmall()
                                        .disabled(busy || i + 1 >= count)
                                        .label("↓")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if i + 1 < this.drafts.len() {
                                                this.drafts.swap(i, i + 1);
                                                cx.notify();
                                            }
                                        })),
                                )
                                .when(!is_primary, |r| {
                                    r.child(
                                        Button::new(("action-primary", i))
                                            .outline()
                                            .xsmall()
                                            .disabled(busy)
                                            .label("Make primary")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.set_primary(i, cx)
                                            })),
                                    )
                                })
                                .child(
                                    Button::new(("action-remove", i))
                                        .ghost()
                                        .xsmall()
                                        .disabled(busy)
                                        .label("Remove")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if i < this.drafts.len() {
                                                let was_primary = this
                                                    .drafts
                                                    .get(i)
                                                    .is_some_and(|d| d.is_primary);
                                                this.drafts.remove(i);
                                                if was_primary
                                                    && let Some(first) = this.drafts.first_mut()
                                                {
                                                    first.is_primary = true;
                                                }
                                            }
                                            cx.notify();
                                        })),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().flex_1().child(field("Name", &draft.name, &theme)))
                        .child(
                            div()
                                .flex_1()
                                .child(field("Executable", &draft.exe, &theme)),
                        ),
                )
                .child(field("Arguments", &draft.args, &theme))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .child(field("Working directory", &draft.cwd, &theme)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .child(field("Environment", &draft.env, &theme)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(div().text_xs().text_color(muted).child("Compatibility"))
                                .child(runtime_row),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(div().text_xs().text_color(muted).child("Kind"))
                                .child(kind_row),
                        ),
                );
            body = body.child(card);
        }
        body = body.child(
            div().flex().justify_end().child(
                Button::new("action-add")
                    .outline()
                    .small()
                    .disabled(busy)
                    .label("Add action")
                    .on_click(cx.listener(|this, _, w, cx| this.add_action(w, cx))),
            ),
        );
        let footer = modal_footer(
            "action-cancel",
            "action-save",
            if busy { "Saving…" } else { "Save Actions" },
            false,
            busy,
            false,
            self.ctx.on_close.clone(),
            cx.listener(|this, _, w, cx| this.save(w, cx)),
        );
        div()
            .id("launch-actions")
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().max_h(px(480.0)).overflow_y_scrollbar().child(body))
            .when_some(self.ctx.error.as_deref(), |d, msg| {
                d.child(
                    Alert::error("launch-actions-error", msg.to_string()).with_size(Size::Small),
                )
            })
            .child(footer)
    }
}

impl super::GameDetailView {
    pub(super) fn open_actions_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            ActionDialog::new(
                state,
                &game,
                move |window, cx| {
                    window.close_dialog(cx);
                    let _ = weak.update(cx, |this, cx| {
                        this.reload_all(cx);
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Launch Actions")
                .w(px(760.0))
                .child(dlg.clone())
        });
    }
}
