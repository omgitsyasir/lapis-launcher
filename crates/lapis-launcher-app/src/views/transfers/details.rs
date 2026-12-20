//! Expanded download details for one transfer: steps, progress/ETA, timestamps, log tail,
//! per-transfer speed limit presets, and open-destination action.

use gpui::{
    AnyElement, Context, Div, Entity, ParentElement, Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    Sizable, Size,
    button::{Button, ButtonVariants},
    theme::Theme,
};
use lapis_domain::{TransferJob, TransferState};

use super::TransferViewData;
use super::queue::{SPEED_LIMIT_PRESETS_KBPS, effective_limit_kbps, format_eta, speed_limit_label};
use crate::state::LauncherState;
use crate::views::shell::ShellView;
use crate::widgets::format_bytes;

fn state_label(state: TransferState) -> &'static str {
    match state {
        TransferState::Running => "Running",
        TransferState::Queued => "Queued",
        TransferState::Paused => "Paused",
        TransferState::Completed => "Done",
        TransferState::Failed => "Failed",
        TransferState::Cancelled => "Cancelled",
        TransferState::Interrupted => "Interrupted",
    }
}

fn info_row(label: &'static str, value: String, theme: &Theme) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .flex_shrink_0()
                .w(px(84.0))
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

fn step_color(state: TransferState, theme: &Theme) -> gpui::Hsla {
    match state {
        TransferState::Completed => theme.colors.success,
        TransferState::Failed => theme.colors.danger,
        TransferState::Running => theme.colors.primary,
        TransferState::Paused | TransferState::Interrupted => theme.colors.warning,
        _ => theme.colors.muted_foreground,
    }
}

pub(super) fn render_transfer_details(
    job: &TransferJob,
    data: &TransferViewData,
    state_entity: &Entity<LauncherState>,
    theme: &Theme,
    _cx: &mut Context<ShellView>,
) -> AnyElement {
    let job_id = job.id;
    let job_key = job_id.as_u64_pair().0 ^ job_id.as_u64_pair().1.rotate_left(13);
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .pt(px(8.0))
        .mt(px(2.0))
        .border_t_1()
        .border_color(theme.colors.border.opacity(0.6))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.colors.foreground)
                .child("Steps"),
        );

    if job.steps.is_empty() {
        col = col.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No step breakdown reported by the engine yet."),
        );
    } else {
        for (idx, step) in job.steps.iter().enumerate() {
            let pct = step.progress.map(|p| (p * 100.0).clamp(0.0, 100.0) as f32);
            let mut row = div().flex().flex_col().gap(px(3.0)).child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.foreground)
                            .truncate()
                            .child(format!("{}. {}", idx + 1, step.name)),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(step_color(step.state, theme))
                            .child(state_label(step.state)),
                    ),
            );
            if let Some(pct) = pct {
                row = row.child(crate::widgets::progress::progress_with_shimmer(
                    gpui::ElementId::from((
                        "transfer-step-prog",
                        job_key ^ (idx as u64).wrapping_mul(31),
                    )),
                    pct,
                    job.state == TransferState::Running,
                    None,
                    theme,
                ));
            }
            col = col.child(row);
        }
    }

    let eta = format_eta(job.estimated_seconds_remaining());
    let attempt = format!("Attempt {}", job.attempt.max(1));
    let created = job.created_at.format("%Y-%m-%d %H:%M UTC").to_string();
    let started = job
        .started_at
        .map(|t| t.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|| "—".to_owned());
    let ended = job
        .ended_at
        .map(|t| t.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|| "—".to_owned());
    let total = job
        .bytes_total
        .map(format_bytes)
        .unwrap_or_else(|| "unknown".to_owned());
    let mut details = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .p(px(8.0))
        .rounded(px(6.0))
        .bg(theme.colors.background)
        .border_1()
        .border_color(theme.colors.border)
        .child(info_row(
            "Progress",
            format!(
                "{} / {total} · ETA {eta} · {attempt}",
                format_bytes(job.bytes_done)
            ),
            theme,
        ))
        .child(info_row(
            "Source",
            format!(
                "{:?} · {} · {}",
                job.kind,
                job.source_label
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| format!("{:?}", job.source_kind)),
                job.driver_key
            ),
            theme,
        ))
        .child(info_row(
            "Destination",
            job.destination
                .clone()
                .unwrap_or_else(|| "Driver chooses the destination".to_owned()),
            theme,
        ))
        .child(info_row(
            "Timestamps",
            format!("Created {created} · started {started} · ended {ended}"),
            theme,
        ));
    if let Some(hash) = job.expected_tree_hash.as_ref() {
        let text = format!("{hash}");
        details = details.child(info_row(
            "Tree hash",
            if text.len() > 24 {
                format!("{}…", &text[..24])
            } else {
                text
            },
            theme,
        ));
    }
    if let Some(driver_state) = job.driver_state.as_ref().filter(|s| !s.trim().is_empty()) {
        details = details.child(info_row("Driver state", driver_state.clone(), theme));
    }
    col = col.child(details);

    if let Some(err) = &job.error {
        col =
            col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .p(px(8.0))
                    .rounded(px(6.0))
                    .bg(theme.colors.danger.opacity(0.10))
                    .border_1()
                    .border_color(theme.colors.danger.opacity(0.35))
                    .text_xs()
                    .text_color(theme.colors.danger)
                    .child(format!("{}: {}", err.code, err.message))
                    .when_some(err.action.clone(), |d, action| {
                        d.child(
                            div()
                                .text_color(theme.colors.warning)
                                .child(format!("Fix: {action}")),
                        )
                    })
                    .child(div().text_color(theme.colors.muted_foreground).child(
                        if err.retryable {
                            "Retryable"
                        } else {
                            "Not retryable automatically"
                        },
                    )),
            );
    }

    // Per-transfer speed limit presets (UI state; engine has no throttle field).
    let current_limit =
        effective_limit_kbps(&job_id.to_string(), &data.speed_limits, data.global_limit);
    let per_job = data
        .speed_limits
        .get(&job_id.to_string())
        .copied()
        .unwrap_or(0);
    let mut limit_chips = div().flex().items_center().flex_wrap().gap(px(4.0));
    for preset in SPEED_LIMIT_PRESETS_KBPS {
        let preset = *preset;
        let selected = per_job == preset;
        limit_chips = limit_chips.child(
            Button::new(("transfer-limit", job_key ^ (preset as u64)))
                .when(selected, |b| b.primary())
                .when(!selected, |b| b.outline())
                .with_size(Size::XSmall)
                .label(if preset == 0 {
                    format!("Inherit ({})", speed_limit_label(current_limit))
                } else {
                    speed_limit_label(preset)
                })
                .on_click({
                    let entity = state_entity.clone();
                    move |_, _, cx| {
                        entity.update(cx, |s, cx| s.set_transfer_speed_limit(job_id, preset, cx));
                    }
                }),
        );
    }
    col = col
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("Speed limit (saved for this transfer): {}", speed_limit_label(current_limit))),
                )
                .child(limit_chips)
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("The current engine has no throttle field; limits are stored in preferences and shown as a queue decision."),
                ),
        );

    // Log tail.
    col = col.child(
        div()
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.colors.foreground)
            .child(format!("Log tail ({})", job.log_tail.len())),
    );
    if job.log_tail.is_empty() {
        col = col.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No log lines reported yet."),
        );
    } else {
        let mut log_box = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .p(px(8.0))
            .rounded(px(6.0))
            .bg(theme.colors.background)
            .border_1()
            .border_color(theme.colors.border);
        let start = job.log_tail.len().saturating_sub(14);
        for line in &job.log_tail[start..] {
            log_box = log_box.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(line.clone()),
            );
        }
        col = col.child(log_box);
    }

    if let Some(dest) = job.destination.clone().filter(|d| !d.trim().is_empty()) {
        let entity = state_entity.clone();
        col = col.child(
            div().flex().items_center().gap(px(6.0)).child(
                Button::new(("transfer-open-dest", job_key))
                    .outline()
                    .with_size(Size::XSmall)
                    .label("Open destination folder")
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |s, cx| {
                            s.open_transfer_destination(dest.clone(), cx);
                        });
                    }),
            ),
        );
    }
    gpui::IntoElement::into_any_element(col)
}
