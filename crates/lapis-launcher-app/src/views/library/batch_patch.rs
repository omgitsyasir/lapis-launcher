//! Batch/multi-game Steamless patch dialog: applies flags to selected games using per-game
//! processor configs (`set_game_processor`) and immediate runs (`rerun_processor`), reporting
//! per-game results.

use std::rc::Rc;

use gpui::{
    App, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::ProcessorStatus;

use crate::processor_presets::{
    FlagPresetResult, SteamlessFlag, SteamlessFlags, apply_flag_preset,
};
use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};
use crate::widgets::LapisIcon;

pub type BatchCloseCb = Rc<dyn Fn(&mut Window, &mut App)>;

struct BatchOutcome {
    tool_id: String,
    applied: usize,
    not_needed: usize,
    failed: Vec<String>,
    skipped: Vec<String>,
}

/// Modal that configures and runs Steamless across the current library selection.
pub struct BatchPatchDialog {
    state: Entity<LauncherState>,
    on_close: BatchCloseCb,
    flags: SteamlessFlags,
    busy: bool,
    results: Vec<String>,
    error: Option<String>,
}

impl BatchPatchDialog {
    pub fn new(state: Entity<LauncherState>, on_close: BatchCloseCb) -> Self {
        Self {
            state,
            on_close,
            flags: SteamlessFlags::default(),
            busy: false,
            results: Vec::new(),
            error: None,
        }
    }

    fn run(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let targets: Vec<lapis_domain::GameEntity> = {
            let st = self.state.read(cx);
            let selection = st.library_selection.clone();
            let mut games: Vec<lapis_domain::GameEntity> = st
                .games
                .iter()
                .filter(|g| selection.contains(&g.id))
                .cloned()
                .collect();
            games.sort_by_key(|game| game.title.to_lowercase());
            games
        };
        if targets.is_empty() {
            self.error = Some("Select one or more games in the Library first.".into());
            cx.notify();
            return;
        }
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let flags = self.flags;
        self.busy = true;
        self.error = None;
        self.results.clear();
        cx.notify();
        spawn_with_result(
            cx,
            async move {
                let mut settings = backend.processor_settings().await?;
                let tool_id = match apply_flag_preset(&mut settings, flags) {
                    FlagPresetResult::ToolId(id) => id,
                    FlagPresetResult::NoBaseTool => {
                        return Err(lapis_launcher_core::engine_error(
                            "processor.notConfigured",
                            "No Steamless tool is configured. Download Steamless CLI in Settings → Executable Processors first.",
                        ));
                    }
                    FlagPresetResult::Failed(err) => {
                        return Err(lapis_launcher_core::engine_error("processor.invalid", err));
                    }
                };
                if !flags.is_empty() {
                    backend.set_processor_settings(settings).await?;
                }
                let mut outcome = BatchOutcome {
                    tool_id,
                    applied: 0,
                    not_needed: 0,
                    failed: Vec::new(),
                    skipped: Vec::new(),
                };
                for game in targets {
                    if !game.state.has_files() {
                        outcome
                            .skipped
                            .push(format!("{} — not installed here", game.title));
                        continue;
                    }
                    let config = lapis_engine::GameProcessorConfig {
                        enabled: true,
                        tool_id: Some(outcome.tool_id.clone()),
                        exe: game.processor.exe.clone(),
                    };
                    if let Err(err) = backend.set_game_processor(game.id, config).await {
                        outcome
                            .failed
                            .push(format!("{} — {}", game.title, err.message));
                        continue;
                    }
                    match backend.rerun_processor(game.id).await {
                        Ok(record) => match record.status {
                            ProcessorStatus::Applied => outcome.applied += 1,
                            ProcessorStatus::NotNeeded => outcome.not_needed += 1,
                            ProcessorStatus::Failed => outcome.failed.push(format!(
                                "{} — {}",
                                game.title,
                                record
                                    .message
                                    .clone()
                                    .unwrap_or_else(|| "processor failed".to_owned())
                            )),
                            other => outcome
                                .skipped
                                .push(format!("{} — {:?}", game.title, other)),
                        },
                        Err(err) => outcome
                            .failed
                            .push(format!("{} — {}", game.title, err.message)),
                    }
                }
                Ok::<_, lapis_engine::EngineError>(outcome)
            },
            move |res, cx| {
                let mut toast: Option<(String, ToastTone)> = None;
                let _ = weak.update(cx, |this, cx| {
                    this.busy = false;
                    match &res {
                        Ok(outcome) => {
                            let mut lines = Vec::new();
                            lines.push(format!(
                                "Tool: {} · {} applied · {} no changes · {} failed · {} skipped",
                                outcome.tool_id,
                                outcome.applied,
                                outcome.not_needed,
                                outcome.failed.len(),
                                outcome.skipped.len()
                            ));
                            for fail in &outcome.failed {
                                lines.push(format!("Failed: {fail}"));
                            }
                            for skip in &outcome.skipped {
                                lines.push(format!("Skipped: {skip}"));
                            }
                            this.results = lines;
                            this.error = None;
                            toast = Some((
                                format!(
                                    "Steamless patch: {} applied, {} no changes, {} failed, {} skipped",
                                    outcome.applied,
                                    outcome.not_needed,
                                    outcome.failed.len(),
                                    outcome.skipped.len()
                                ),
                                if outcome.failed.is_empty() {
                                    ToastTone::Success
                                } else if outcome.applied + outcome.not_needed > 0 {
                                    ToastTone::Warning
                                } else {
                                    ToastTone::Error
                                },
                            ));
                        }
                        Err(err) => {
                            this.error = Some(err.message.clone());
                            toast = Some((
                                format!("Steamless patch failed: {}", err.message),
                                ToastTone::Error,
                            ));
                        }
                    }
                    cx.notify();
                });
                if let Some((msg, tone)) = toast {
                    state.update(cx, |s, cx| {
                        s.log_event(msg.clone());
                        s.push_toast(msg, tone, cx);
                        s.refresh_games(cx);
                    });
                }
            },
        );
    }
}

impl Render for BatchPatchDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let count = self.state.read(cx).library_selection.len();
        let busy = self.busy;
        let flag_button =
            |flag: SteamlessFlag, idx: usize, theme: &Theme, cx: &mut Context<Self>| {
                let active = flag.is_set(&self.flags);
                div()
                    .id(("batch-flag", idx))
                    .px(px(10.0))
                    .py(px(5.0))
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
                    .text_color(if active {
                        theme.colors.primary
                    } else {
                        theme.colors.muted_foreground
                    })
                    .cursor_pointer()
                    .child(format!("{} ({})", flag.label(), flag.cli()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.busy {
                            this.flags.toggle(flag);
                            cx.notify();
                        }
                    }))
            };
        let mut flags_row = div().flex().items_center().flex_wrap().gap(px(6.0));
        for (idx, flag) in SteamlessFlag::ALL.into_iter().enumerate() {
            flags_row = flags_row.child(flag_button(flag, idx, &theme, cx));
        }

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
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
                            .child("Batch Steamless Patch"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!("{count} selected game(s)")),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Uses the configured Steamless base tool; creates/updates the matching flagged preset tool in global processor settings, then enables that processor for each installed selected game and runs it now. The game executable itself is never modified — output is cached and mounted at launch."),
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
                            .child(format!("Flags ({})", self.flags.args())),
                    )
                    .child(flags_row),
            );
        if !self.results.is_empty() {
            let mut box_el = div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.background);
            for (idx, line) in self.results.iter().enumerate() {
                let color = if idx == 0 {
                    theme.colors.foreground
                } else if line.starts_with("Failed") {
                    theme.colors.danger
                } else {
                    theme.colors.warning
                };
                box_el = box_el.child(div().text_xs().text_color(color).child(line.clone()));
            }
            body = body.child(box_el);
        }

        let mut modal = div()
            .id("batch-patch-card")
            .w(px(560.0))
            .max_h(px(620.0))
            .flex()
            .flex_col()
            .rounded(px(14.0))
            .bg(theme.colors.popover)
            .border_1()
            .border_color(theme.colors.border)
            .shadow_lg()
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(div().p(px(20.0)).child(body));
        if let Some(err) = self.error.clone() {
            modal = modal.child(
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
            );
        }
        let close = self.on_close.clone();
        modal = modal.child(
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
                    Button::new("batch-patch-close")
                        .ghost()
                        .disabled(busy)
                        .label("Close")
                        .on_click(move |_, w, cx| (close)(w, cx)),
                )
                .child(
                    Button::new("batch-patch-run")
                        .primary()
                        .loading(busy)
                        .disabled(busy || count == 0)
                        .icon(Icon::new(LapisIcon::DownloadBolt).with_size(px(13.0)))
                        .label(if busy {
                            "Patching…"
                        } else {
                            "Patch & run selected"
                        })
                        .on_click(cx.listener(|this, _, _, cx| this.run(cx))),
                ),
        );
        let close = self.on_close.clone();
        div()
            .id("batch-patch-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.colors.overlay.opacity(0.72))
            .on_click(move |_, w, cx| {
                if !busy {
                    (close)(w, cx);
                }
            })
            .child(modal)
            .into_any_element()
    }
}
