//! Downloads/Transfers drawer tab: queue controls, scheduler presets, expandable details,
//! and completed/failed history. Preserves the existing Pause/Resume/Cancel/Discard/Clear UI.

pub mod details;
pub mod queue;

use std::collections::{BTreeMap, HashSet};

use chrono::Utc;
use gpui::{
    AnyElement, Context, Entity, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder,
    px,
};
use gpui_kit::component::{
    Disableable, Sizable, Size,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{TransferJob, TransferState};
use uuid::Uuid;

use crate::state::LauncherState;
use crate::views::shell::ShellView;
use crate::widgets::{format_bytes, format_relative, format_speed, status_pill};
use queue::{
    SPEED_LIMIT_PRESETS_KBPS, effective_limit_kbps, has_pausable, has_resumable, speed_limit_label,
};

/// Snapshot of the transfer-related fields the drawer renders, taken before mutating state.
#[derive(Clone, Default)]
pub struct TransferViewData {
    pub transfers: Vec<TransferJob>,
    pub expanded: HashSet<Uuid>,
    pub speed_limits: BTreeMap<String, u32>,
    pub global_limit: u32,
    pub priority: Vec<String>,
}

impl TransferViewData {
    pub fn from_state(state: &LauncherState) -> Self {
        Self {
            transfers: state.transfers.clone(),
            expanded: state.transfer_expanded.clone(),
            speed_limits: state.transfer_speed_limits.clone(),
            global_limit: state.transfer_global_speed_limit_kbps,
            priority: state.transfer_priority.clone(),
        }
    }
}

#[derive(Clone, Copy)]
enum TransferOp {
    Pause,
    Resume,
    Cancel,
    Discard,
}

fn state_pill(job: &TransferJob, theme: &Theme) -> impl IntoElement {
    let (label, color) = match job.state {
        TransferState::Running => ("Running", theme.colors.primary),
        TransferState::Queued => ("Queued", theme.colors.info),
        TransferState::Paused => ("Paused", theme.colors.warning),
        TransferState::Completed => ("Done", theme.colors.success),
        TransferState::Failed => ("Failed", theme.colors.danger),
        TransferState::Cancelled => ("Cancelled", theme.colors.muted_foreground),
        TransferState::Interrupted => ("Interrupted", theme.colors.warning),
    };
    status_pill(label, color)
}

fn action_button(
    label: &'static str,
    key: u64,
    state_entity: &Entity<LauncherState>,
    op: TransferOp,
    job_id: uuid::Uuid,
    theme: &Theme,
) -> Button {
    let entity = state_entity.clone();
    let primary = matches!(op, TransferOp::Resume);
    let danger = matches!(op, TransferOp::Cancel | TransferOp::Discard);
    Button::new((label, key))
        .when(primary, |b| b.primary())
        .when(!primary, |b| b.ghost())
        .when(danger && primary, |b| b.danger())
        .with_size(Size::XSmall)
        .label(label)
        .text_color(theme.colors.foreground)
        .on_click(move |_, _, cx| {
            entity.update(cx, |s, cx| match op {
                TransferOp::Pause => s.pause_transfer(job_id, cx),
                TransferOp::Resume => s.resume_transfer(job_id, cx),
                TransferOp::Cancel => s.cancel_transfer(job_id, cx),
                TransferOp::Discard => s.discard_transfer(job_id, cx),
            });
        })
}

#[allow(clippy::too_many_arguments)]
fn render_transfer_card(
    job: &TransferJob,
    is_history: bool,
    first_active: bool,
    last_active: bool,
    data: &TransferViewData,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
    cx: &mut Context<ShellView>,
) -> AnyElement {
    let pair = job.id.as_u64_pair();
    let key = pair.0 ^ pair.1.rotate_left(17);
    let expanded = data.expanded.contains(&job.id);
    let pct = job
        .bytes_total
        .filter(|t| *t > 0)
        .map(|total| ((job.bytes_done as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32)
        .unwrap_or(if job.state == TransferState::Completed {
            100.0
        } else {
            0.0
        });
    let progress_meta = match job.bytes_total {
        Some(total) => format!("{} / {}", format_bytes(job.bytes_done), format_bytes(total)),
        None => format_bytes(job.bytes_done),
    };
    let speed = job
        .bytes_per_second
        .filter(|_| job.state == TransferState::Running)
        .map(format_speed)
        .unwrap_or_default();
    let eta = queue::job_eta(job);
    let limit = effective_limit_kbps(&job.id.to_string(), &data.speed_limits, data.global_limit);
    let mut card = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(if job.state == TransferState::Failed {
            theme.colors.danger.opacity(0.5)
        } else if expanded {
            theme.colors.primary.opacity(0.45)
        } else {
            theme.colors.border
        })
        .bg(theme.colors.muted)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .min_w_0()
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme.colors.foreground)
                        .child(job.title.clone()),
                )
                .child(state_pill(job, theme)),
        )
        .child(crate::widgets::progress::progress_with_shimmer(
            gpui::ElementId::from(("transfer-prog", key)),
            pct,
            job.state == TransferState::Running,
            None,
            theme,
        ))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(progress_meta)
                .child(if eta != "—" {
                    format!("{speed} · {eta}")
                } else if is_history && job.ended_at.is_some() {
                    format_relative(job.ended_at.unwrap_or(job.updated_at), Utc::now())
                } else {
                    speed
                }),
        );
    if limit > 0 {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.info)
                .child(format!("Speed limit saved: {}", speed_limit_label(limit))),
        );
    }
    if let Some(err) = &job.error {
        card = card.child(div().text_xs().text_color(theme.colors.danger).child(
            if err.action.is_some() {
                format!(
                    "{}: {} — {}",
                    err.code,
                    err.message,
                    err.action.as_deref().unwrap_or("")
                )
            } else {
                format!("{}: {}", err.code, err.message)
            },
        ));
    }
    if !expanded && let Some(line) = job.log_tail.last().filter(|l| !l.trim().is_empty()) {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .truncate()
                .child(line.clone()),
        );
    }

    let mut actions = div().flex().items_center().flex_wrap().gap(px(4.0));
    if !is_history {
        actions = actions
            .child(
                Button::new(("transfer-priority-up", key))
                    .ghost()
                    .with_size(Size::XSmall)
                    .disabled(first_active)
                    .label("↑ Priority")
                    .on_click({
                        let entity = state_entity.clone();
                        let id = job.id;
                        move |_, _, cx| {
                            entity.update(cx, |s, cx| s.move_transfer_priority(id, -1, cx));
                        }
                    }),
            )
            .child(
                Button::new(("transfer-priority-down", key))
                    .ghost()
                    .with_size(Size::XSmall)
                    .disabled(last_active)
                    .label("↓")
                    .on_click({
                        let entity = state_entity.clone();
                        let id = job.id;
                        move |_, _, cx| {
                            entity.update(cx, |s, cx| s.move_transfer_priority(id, 1, cx));
                        }
                    }),
            );
    }
    match job.state {
        TransferState::Running | TransferState::Queued => {
            actions = actions
                .child(action_button(
                    "Pause",
                    key ^ 1,
                    state_entity,
                    TransferOp::Pause,
                    job.id,
                    theme,
                ))
                .child(action_button(
                    "Cancel",
                    key ^ 2,
                    state_entity,
                    TransferOp::Cancel,
                    job.id,
                    theme,
                ));
        }
        TransferState::Paused => {
            actions = actions
                .child(action_button(
                    "Resume",
                    key ^ 3,
                    state_entity,
                    TransferOp::Resume,
                    job.id,
                    theme,
                ))
                .child(action_button(
                    "Cancel",
                    key ^ 2,
                    state_entity,
                    TransferOp::Cancel,
                    job.id,
                    theme,
                ))
                .child(action_button(
                    "Discard",
                    key ^ 4,
                    state_entity,
                    TransferOp::Discard,
                    job.id,
                    theme,
                ));
        }
        TransferState::Interrupted | TransferState::Failed => {
            let retry_entity = state_entity.clone();
            let retry_id = job.id;
            actions = actions
                .child(
                    Button::new(("transfer-retry", key ^ 5))
                        .primary()
                        .with_size(Size::XSmall)
                        .disabled(
                            !job.can_resume()
                                && job.state == TransferState::Failed
                                && job.error.as_ref().is_some_and(|e| !e.retryable),
                        )
                        .label("Retry")
                        .on_click(move |_, _, cx| {
                            retry_entity.update(cx, |s, cx| s.retry_transfer(retry_id, cx));
                        }),
                )
                .child(action_button(
                    "Discard",
                    key ^ 4,
                    state_entity,
                    TransferOp::Discard,
                    job.id,
                    theme,
                ));
        }
        TransferState::Completed | TransferState::Cancelled => {
            actions = actions.child(action_button(
                "Discard",
                key ^ 4,
                state_entity,
                TransferOp::Discard,
                job.id,
                theme,
            ));
        }
    }
    actions = actions.child(
        Button::new(("transfer-details", key ^ 6))
            .ghost()
            .with_size(Size::XSmall)
            .label(if expanded { "Hide details" } else { "Details" })
            .on_click({
                let entity = state_entity.clone();
                let id = job.id;
                move |_, _, cx| {
                    entity.update(cx, |s, cx| s.toggle_transfer_expanded(id, cx));
                }
            }),
    );
    card = card.child(actions);
    if expanded {
        card = card.child(details::render_transfer_details(
            job,
            data,
            state_entity,
            theme,
            cx,
        ));
    }
    gpui::IntoElement::into_any_element(card)
}

pub fn render_transfers_tab(
    data: TransferViewData,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
    cx: &mut Context<ShellView>,
) -> AnyElement {
    if data.transfers.is_empty() {
        return empty_note("No active or recent transfers.", theme);
    }
    let active = queue::active_jobs(&data.transfers, &data.priority);
    let history = queue::history_jobs(&data.transfers);
    let active_count = active.len();
    let mut col = div().flex().flex_col().gap(px(8.0));

    // Scheduler controls.
    let pausable = has_pausable(&data.transfers);
    let resumable = has_resumable(&data.transfers);
    let limit_label = speed_limit_label(data.global_limit);
    let remaining = queue::remaining_bytes(&data.transfers);
    let mut controls = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .p(px(8.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.background)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "{active_count} active · {} waiting · {} history",
                            format_bytes(remaining),
                            history.len()
                        )),
                )
                .child(
                    Button::new("drawer-limit-cycle")
                        .outline()
                        .with_size(Size::XSmall)
                        .label(format!("Limit: {limit_label}"))
                        .on_click({
                            let entity = state_entity.clone();
                            move |_, _, cx| {
                                entity.update(cx, |s, cx| s.cycle_global_speed_limit(cx));
                            }
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(6.0))
                .child(
                    Button::new("drawer-pause-all")
                        .outline()
                        .with_size(Size::XSmall)
                        .disabled(!pausable)
                        .label("Pause all")
                        .on_click({
                            let entity = state_entity.clone();
                            move |_, _, cx| {
                                entity.update(cx, |s, cx| s.pause_all_transfers(cx));
                            }
                        }),
                )
                .child(
                    Button::new("drawer-resume-all")
                        .outline()
                        .with_size(Size::XSmall)
                        .disabled(!resumable)
                        .label("Resume all")
                        .on_click({
                            let entity = state_entity.clone();
                            move |_, _, cx| {
                                entity.update(cx, |s, cx| s.resume_all_transfers(cx));
                            }
                        }),
                )
                .when(history.iter().any(|j| matches!(j.state, TransferState::Completed | TransferState::Failed | TransferState::Cancelled)), |row| {
                    row.child(
                        Button::new("drawer-clear-finished")
                            .ghost()
                            .with_size(Size::XSmall)
                            .label("Clear finished")
                            .on_click({
                                let entity = state_entity.clone();
                                move |_, _, cx| {
                                    entity.update(cx, |s, cx| s.clear_finished_transfers(cx));
                                }
                            }),
                    )
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Speed limit presets and ↑/↓ queue priority are saved in preferences; the engine currently schedules its own queue without throttle/reorder fields."),
        );
    controls = controls.child(
        div()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(format!(
                "Presets: {}",
                SPEED_LIMIT_PRESETS_KBPS
                    .iter()
                    .map(|kbps| speed_limit_label(*kbps))
                    .collect::<Vec<_>>()
                    .join(" · ")
            )),
    );
    col = col.child(controls);

    if active.is_empty() {
        col = col.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No active downloads."),
        );
    } else {
        for (idx, job) in active.iter().enumerate() {
            col = col.child(render_transfer_card(
                job,
                false,
                idx == 0,
                idx + 1 == active.len(),
                &data,
                state_entity,
                theme,
                cx,
            ));
        }
    }

    if !history.is_empty() {
        col = col.child(
            div()
                .pt(px(4.0))
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.colors.muted_foreground)
                .child(format!("History ({})", history.len())),
        );
        for job in history {
            col = col.child(render_transfer_card(
                job,
                true,
                true,
                true,
                &data,
                state_entity,
                theme,
                cx,
            ));
        }
    }
    gpui::IntoElement::into_any_element(col)
}

fn empty_note(text: &'static str, theme: &Theme) -> AnyElement {
    gpui::IntoElement::into_any_element(
        div()
            .py(px(24.0))
            .flex()
            .justify_center()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(text),
    )
}
