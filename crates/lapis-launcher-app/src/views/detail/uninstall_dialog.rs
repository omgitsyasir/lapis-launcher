//! Enhanced uninstall dialog: component choices with keep-saves presets, live dry-run plan
//! with itemized files, kept reasons, and reclaimed disk-space preview.

use gpui::{
    Context, Div, Entity, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size,
    alert::Alert,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_domain::{KeptItem, KeptReason, UninstallCategory, UninstallItem};
use lapis_engine::UninstallPlan;
use lapis_launcher_core::uninstall_options::UninstallChoice;
use uuid::Uuid;

use super::dialogs::{ModalCtx, modal_footer};
use crate::runtime::spawn_with_result;
use crate::state::LauncherState;
use crate::widgets::{format_bytes, status_pill};

type ToggleItem = (
    &'static str,
    &'static str,
    &'static str,
    fn(&UninstallChoice) -> bool,
    fn(&mut UninstallChoice, bool),
);

const UNINSTALL_TOGGLES: &[ToggleItem] = &[
    (
        "uninst-files",
        "Game files (install folder)",
        "Deletes the install directory; config profiles stored inside it go with it.",
        |c| c.files,
        |c, v| c.files = v,
    ),
    (
        "uninst-saves",
        "Local save files",
        "Removes saves outside shared folders; the save history is recorded first as a safety snapshot.",
        |c| c.saves,
        |c, v| c.saves = v,
    ),
    (
        "uninst-snaps",
        "Stored save snapshots",
        "Removes this game's recorded save history.",
        |c| c.snapshots,
        |c, v| c.snapshots = v,
    ),
    (
        "uninst-media",
        "Cached media & artwork",
        "Removes cached screenshots, trailers, and custom artwork copies.",
        |c| c.media,
        |c, v| c.media = v,
    ),
    (
        "uninst-record",
        "Library record",
        "Removes the game record from your library entirely.",
        |c| c.remove_record,
        |c, v| c.remove_record = v,
    ),
    (
        "uninst-adopted",
        "Allow deleting adopted folder",
        "Lets files be deleted in a folder you added by hand.",
        |c| c.allow_adopted,
        |c, v| c.allow_adopted = v,
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UninstallPreset {
    KeepSaves,
    FullRemoval,
    RecordOnly,
}

impl UninstallPreset {
    const ALL: [Self; 3] = [Self::KeepSaves, Self::FullRemoval, Self::RecordOnly];

    fn label(self) -> &'static str {
        match self {
            Self::KeepSaves => "Keep saves & config",
            Self::FullRemoval => "Remove everything",
            Self::RecordOnly => "Record only",
        }
    }

    fn choice(self) -> UninstallChoice {
        match self {
            Self::KeepSaves => UninstallChoice {
                files: true,
                allow_adopted: true,
                ..Default::default()
            },
            Self::FullRemoval => UninstallChoice {
                files: true,
                saves: true,
                snapshots: true,
                media: true,
                remove_record: true,
                allow_adopted: true,
            },
            Self::RecordOnly => UninstallChoice {
                remove_record: true,
                ..Default::default()
            },
        }
    }
}

fn category_label(category: UninstallCategory) -> &'static str {
    match category {
        UninstallCategory::Files => "Files",
        UninstallCategory::Saves => "Saves",
        UninstallCategory::ConfigProfiles => "Config",
        UninstallCategory::Caches => "Caches",
        UninstallCategory::Snapshots => "Snapshots",
        UninstallCategory::Media => "Media",
    }
}

fn kept_reason_label(reason: KeptReason) -> &'static str {
    match reason {
        KeptReason::SharedFolder => "in a shared folder",
        KeptReason::Link => "is a link",
        KeptReason::UnresolvedRule => "rule has no folder on this device",
        KeptReason::Missing => "already missing",
        KeptReason::Changed => "changed after planning",
    }
}

fn category_color(category: UninstallCategory, theme: &Theme) -> Hsla {
    match category {
        UninstallCategory::Files => theme.colors.primary,
        UninstallCategory::Saves | UninstallCategory::ConfigProfiles => theme.colors.success,
        UninstallCategory::Snapshots | UninstallCategory::Media => theme.colors.info,
        UninstallCategory::Caches => theme.colors.warning,
    }
}

/// Modal confirmation dialog showing a live dry-run uninstall plan, component presets, and
/// disk-space preview before anything is deleted.
pub struct UninstallDialog {
    ctx: ModalCtx,
    title: String,
    choice: UninstallChoice,
    plan: Option<UninstallPlan>,
    plan_loading: bool,
    plan_seq: u64,
}

impl UninstallDialog {
    pub fn new(
        state: Entity<LauncherState>,
        game_id: Uuid,
        title: String,
        on_close: impl Fn(&mut Window, &mut gpui::App) + 'static,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut dlg = Self {
            ctx: ModalCtx::new(state, game_id, on_close),
            title,
            choice: UninstallPreset::KeepSaves.choice(),
            plan: None,
            plan_loading: true,
            plan_seq: 0,
        };
        dlg.refresh_plan(cx);
        dlg
    }

    fn apply_preset(&mut self, preset: UninstallPreset, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        self.choice = preset.choice();
        self.refresh_plan(cx);
    }

    fn refresh_plan(&mut self, cx: &mut Context<Self>) {
        self.plan_seq = self.plan_seq.wrapping_add(1);
        let seq = self.plan_seq;
        self.plan_loading = true;
        cx.notify();
        let (backend, weak, game_id, choice) = (
            self.ctx.state.read(cx).backend.clone(),
            cx.entity().downgrade(),
            self.ctx.game_id,
            self.choice.clone(),
        );
        spawn_with_result(
            cx,
            async move { backend.uninstall_plan(game_id, choice).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    if this.plan_seq != seq {
                        return;
                    }
                    this.plan_loading = false;
                    match res {
                        Ok(p) => {
                            this.plan = Some(p);
                            this.ctx.error = None;
                        }
                        Err(e) => this.ctx.error = Some(e.message),
                    }
                    cx.notify();
                });
            },
        );
    }

    fn confirm_uninstall(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        let (backend, game_id, choice, title) = (
            self.ctx.state.read(cx).backend.clone(),
            self.ctx.game_id,
            self.choice.clone(),
            self.title.clone(),
        );
        self.ctx.run_op(
            window,
            cx,
            format!("Uninstalled {title}"),
            "Uninstall failed",
            true,
            |d| &mut d.ctx,
            async move { backend.uninstall_game(game_id, choice).await },
        );
    }

    fn render_plan(&self, theme: &Theme) -> Div {
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.secondary.opacity(0.5))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.colors.foreground)
                            .child("Dry-run plan"),
                    )
                    .child(status_pill(
                        if self.plan_loading {
                            "Calculating…"
                        } else {
                            "Preview only — nothing deleted yet"
                        },
                        if self.plan_loading {
                            theme.colors.info
                        } else {
                            theme.colors.muted_foreground
                        },
                    )),
            );
        let Some(plan) = &self.plan else {
            return col.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(if self.plan_loading {
                        "Calculating uninstall plan…"
                    } else {
                        "No uninstall plan loaded."
                    }),
            );
        };
        let total_bytes: u64 = plan.items.iter().map(|i| i.bytes).sum();
        let mut by_category: Vec<(UninstallCategory, u64, usize)> = Vec::new();
        for item in &plan.items {
            if let Some(entry) = by_category.iter_mut().find(|(c, _, _)| *c == item.category) {
                entry.1 = entry.1.saturating_add(item.bytes);
                entry.2 += 1;
            } else {
                by_category.push((item.category, item.bytes, 1));
            }
        }
        let summary = format!(
            "{} item(s) · {} reclaimed · {} kept{}",
            plan.items.len(),
            format_bytes(total_bytes),
            plan.kept.len(),
            if plan.safety_snapshot {
                " · safety save snapshot enabled"
            } else {
                ""
            }
        );
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.foreground)
                        .child(summary),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "State after uninstall: {}",
                            plan.state_after
                                .map(|s| format!("{s:?}"))
                                .unwrap_or_else(|| "record removed".to_owned())
                        )),
                ),
        );

        // Disk-space preview by category.
        if !by_category.is_empty() {
            let mut bars = div().flex().flex_col().gap(px(3.0));
            for (category, bytes, count) in &by_category {
                let color = category_color(*category, theme);
                let share = if total_bytes > 0 {
                    (*bytes as f32 / total_bytes as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                bars = bars.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .child(div().text_color(color).child(format!(
                                    "{} · {count} item(s)",
                                    category_label(*category)
                                )))
                                .child(
                                    div()
                                        .text_color(theme.colors.muted_foreground)
                                        .child(format_bytes(*bytes)),
                                ),
                        )
                        .child(
                            gpui_kit::component::progress::Progress::new((
                                "uninst-cat-prog",
                                *category as usize,
                            ))
                            .value(share * 100.0)
                            .with_size(Size::XSmall),
                        ),
                );
            }
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child("Space preview by component"),
                    )
                    .child(bars),
            );
        }

        // Itemized dry-run list.
        if !plan.items.is_empty() {
            let mut items = div().flex().flex_col().gap(px(3.0));
            for item in plan.items.iter().take(30) {
                items = items.child(render_item(item, theme));
            }
            if plan.items.len() > 30 {
                items = items.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("… and {} more item(s)", plan.items.len() - 30)),
                );
            }
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!("Planned deletions ({})", plan.items.len())),
                    )
                    .child(items),
            );
        } else if !self.plan_loading {
            col = col.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Nothing selected will be deleted from disk with this choice."),
            );
        }

        if !plan.kept.is_empty() {
            let mut kept = div().flex().flex_col().gap(px(2.0));
            for (idx, item) in plan.kept.iter().enumerate().take(15) {
                kept = kept.child(render_kept(idx, item, theme));
            }
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.warning)
                            .child(format!("Kept ({})", plan.kept.len())),
                    )
                    .child(kept),
            );
        }
        col
    }
}

fn render_item(item: &UninstallItem, theme: &Theme) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(6.0))
                .min_w_0()
                .flex_1()
                .child(status_pill(
                    category_label(item.category),
                    category_color(item.category, theme),
                ))
                .child(
                    div()
                        .min_w_0()
                        .text_xs()
                        .text_color(theme.colors.foreground)
                        .child(format!(
                            "{}{}",
                            item.path.to_string_lossy(),
                            if item.folder { "/ (folder)" } else { "" }
                        )),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(format_bytes(item.bytes)),
        )
}

fn render_kept(_idx: usize, item: &KeptItem, theme: &Theme) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(6.0))
        .child(status_pill(
            category_label(item.category),
            theme.colors.muted_foreground,
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(format!(
                    "{} — {}",
                    item.path,
                    kept_reason_label(item.reason)
                )),
        )
}

impl Render for UninstallDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let warn_text = if self.choice.remove_record {
            format!(
                "Permanent action: \"{}\" and selected data will be removed.",
                self.title
            )
        } else {
            format!(
                "Selected items for \"{}\" will be deleted from disk; saves and records are kept unless ticked.",
                self.title
            )
        };
        let warning = div()
            .p(px(10.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.colors.warning.opacity(0.45))
            .bg(theme.colors.warning.opacity(0.10))
            .text_xs()
            .text_color(theme.colors.warning)
            .child(warn_text);

        // Quick component presets.
        let mut presets = div().flex().items_center().flex_wrap().gap(px(6.0));
        for preset in UninstallPreset::ALL {
            let active = self.choice == preset.choice();
            presets = presets.child(
                Button::new(("uninst-preset", preset as usize))
                    .when(active, |b| b.primary())
                    .when(!active, |b| b.outline())
                    .with_size(Size::XSmall)
                    .disabled(self.ctx.busy)
                    .label(preset.label())
                    .on_click(cx.listener(move |this, _, _, cx| this.apply_preset(preset, cx))),
            );
        }

        let toggles = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(
                UNINSTALL_TOGGLES
                    .iter()
                    .map(|&(id, label, desc, get, set)| {
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                Checkbox::new(id)
                                    .checked(get(&self.choice))
                                    .disabled(self.ctx.busy)
                                    .label(label)
                                    .on_click(cx.listener(move |this, next: &bool, _, cx| {
                                        set(&mut this.choice, *next);
                                        this.refresh_plan(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .pl(px(22.0))
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(desc),
                            )
                    }),
            );

        let plan_box = self.render_plan(&theme);
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(warning)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child("Component choices"),
                    )
                    .child(presets),
            )
            .child(toggles)
            .child(plan_box);
        let footer = modal_footer(
            "uninst-cancel",
            "uninst-confirm",
            if self.ctx.busy {
                "Uninstalling…"
            } else {
                "Uninstall"
            },
            true,
            self.ctx.busy,
            self.ctx.busy || self.plan_loading,
            self.ctx.on_close.clone(),
            cx.listener(|this, _, w, cx| this.confirm_uninstall(w, cx)),
        );
        div()
            .id("uninstall-game")
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().max_h(px(440.0)).overflow_y_scrollbar().child(body))
            .when_some(self.ctx.error.as_deref(), |d, msg| {
                d.child(Alert::error("uninstall-error", msg.to_string()).with_size(Size::Small))
            })
            .child(footer)
    }
}
