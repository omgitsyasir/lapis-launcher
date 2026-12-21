//! Update changelog modal: scrollable release notes, checksum status, staged installer actions.

use gpui::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    collapsible::Collapsible,
    scroll::ScrollableElement,
};

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};
use crate::views::shell::ShellView;
use crate::widgets::{format_bytes, lucide};

fn clean_notes(notes: &str) -> String {
    notes
        .replace("**", "")
        .replace("__", "")
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("### ") {
                rest.to_string()
            } else if let Some(rest) = trimmed.strip_prefix("## ") {
                rest.to_string()
            } else if let Some(rest) = trimmed.strip_prefix("# ") {
                rest.to_string()
            } else if let Some(rest) = trimmed.strip_prefix("- ") {
                format!("• {rest}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn short_hash(raw: &str) -> String {
    if raw.len() > 16 {
        format!("{}…{}", &raw[..8], &raw[raw.len() - 8..])
    } else {
        raw.to_owned()
    }
}

/// Renders the changelog/update modal overlay when `update_modal_open` is set.
pub fn render_update_modal(
    state_entity: &Entity<LauncherState>,
    cx: &mut Context<ShellView>,
) -> AnyElement {
    let theme = cx.theme().clone();
    let st = state_entity.read(cx);
    let Some(info) = st.available_update.clone() else {
        return div().into_any_element();
    };
    let installing = st.installing_update;
    let error = st.update_install_error.clone();
    let staged = st.staged_update.clone();
    let record = st.last_update_record.clone();
    let has_rollback = st.has_rollback_installer();
    let snoozed = st.snoozed_update_version.as_deref() == Some(info.version.as_str());
    let channel = st.update_channel;
    let advanced = st.update_advanced_open;

    let close_e = state_entity.clone();
    let backdrop_e = state_entity.clone();
    let later_e = state_entity.clone();
    let stage_e = state_entity.clone();
    let stage_info = info.clone();
    let install_e = state_entity.clone();
    let discard_e = state_entity.clone();
    let rollback_e = state_entity.clone();
    let github_e = state_entity.clone();
    let html_url = info.html_url.clone();

    let mut panel = div()
        .id("update-modal-panel")
        .w(px(640.0))
        .max_w(px(720.0))
        .max_h(px(640.0))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(14.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.popover)
        .shadow_lg()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .px(px(18.0))
                .py(px(14.0))
                .border_b_1()
                .border_color(theme.colors.border)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_base()
                                .font_bold()
                                .text_color(theme.colors.foreground)
                                .child(format!("Update available · v{}", info.version)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!(
                                    "Installed v{} · {} channel · {}",
                                    info.current_version,
                                    channel.as_str(),
                                    match &info.date {
                                        Some(d) => d.clone(),
                                        None => "release date unknown".to_owned(),
                                    }
                                )),
                        ),
                )
                .child(
                    Button::new("update-modal-close")
                        .ghost()
                        .with_size(Size::XSmall)
                        .label("Close")
                        .on_click(move |_, _, cx| {
                            close_e.update(cx, |s, cx| s.close_update_modal(cx));
                        }),
                ),
        );

    // Release notes (scrollable).
    let notes_text = info
        .notes
        .clone()
        .filter(|n| !n.trim().is_empty())
        .map(|n| clean_notes(&n))
        .unwrap_or_else(|| "No release notes were published for this version.".to_owned());
    panel = panel.child(
        div()
            .id("update-modal-notes")
            .flex_1()
            .min_h(px(120.0))
            .max_h(px(320.0))
            .overflow_y_scrollbar()
            .px(px(18.0))
            .py(px(14.0))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.foreground)
                    .whitespace_normal()
                    .child(notes_text),
            ),
    );

    // Verification status.
    let verify_color = if info.checksum.is_some() {
        theme.colors.success
    } else {
        theme.colors.warning
    };
    let verify_text = match (&info.checksum, &info.checksum_source) {
        (Some(hash), source) => format!(
            "SHA-256 {}{}",
            short_hash(hash),
            source
                .as_ref()
                .map(|s| format!(" · source: {s}"))
                .unwrap_or_default()
        ),
        (None, _) => "No published checksum for this installer — automatic staged install is disabled (fail-safe). Open the release page to download manually."
            .to_owned(),
    };
    panel = panel.child(
        div()
            .mx(px(18.0))
            .mb(px(10.0))
            .p(px(10.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(verify_color.opacity(0.45))
            .bg(verify_color.opacity(0.10))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(verify_color)
                    .child(if info.checksum.is_some() {
                        "Checksum verification available"
                    } else {
                        "Verification unavailable"
                    }),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .whitespace_normal()
                    .child(verify_text),
            ),
    );

    if let Some(staged) = staged.clone() {
        let staged_matches = staged.version == info.version;
        panel = panel.child(
            div()
                .mx(px(18.0))
                .mb(px(10.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.primary.opacity(0.45))
                .bg(theme.colors.primary.opacity(0.08))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.colors.primary)
                        .child(format!(
                            "Verified installer staged: v{} · {} · SHA-256 {}",
                            staged.version,
                            format_bytes(staged.size_bytes),
                            short_hash(&staged.sha256)
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "{}{}",
                            staged.path.display(),
                            if staged_matches {
                                ""
                            } else {
                                " (different version than the offered update)"
                            }
                        )),
                ),
        );
    }
    if let Some(rec) = record.as_ref()
        && rec.previous_path.is_some()
    {
        panel = panel.child(
            div()
                .px(px(18.0))
                .pb(px(8.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(
                    "A previous installer copy is retained under updates/previous for rollback.",
                ),
        );
    }
    if let Some(err) = error {
        panel = panel.child(
            div()
                .px(px(18.0))
                .pb(px(8.0))
                .text_xs()
                .text_color(theme.colors.danger)
                .whitespace_normal()
                .child(err),
        );
    }
    if snoozed {
        panel = panel.child(
            div()
                .px(px(18.0))
                .pb(px(8.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Snoozed for this version — periodic checks will not reopen this modal until the next release."),
        );
    }

    let can_stage = info.installer_url.is_some() && info.checksum.is_some();
    let staged_matches = staged
        .as_ref()
        .is_some_and(|s| s.version == info.version && s.path.is_file());
    let stage_label = if staged.is_some() {
        "Re-download & verify"
    } else {
        "Download & verify"
    };
    let primary_label = if installing {
        "Updating…"
    } else if staged_matches {
        "Install update"
    } else {
        "Update now"
    };
    let now_info = info.clone();
    let start_e = state_entity.clone();
    let advanced_e = state_entity.clone();
    panel = panel.child(
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .px(px(18.0))
            .py(px(14.0))
            .border_t_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("update-modal-update-now")
                            .primary()
                            .with_size(Size::Small)
                            .loading(installing)
                            .disabled(installing || !can_stage)
                            .label(primary_label)
                            .on_click(move |_, _, cx| {
                                let info = now_info.clone();
                                start_e.update(cx, |s, cx| s.update_now(info, cx));
                            }),
                    )
                    .child(
                        Button::new("update-modal-later")
                            .ghost()
                            .with_size(Size::Small)
                            .disabled(installing)
                            .label("Remind me later")
                            .on_click(move |_, _, cx| {
                                later_e.update(cx, |s, cx| s.remind_update_later(cx));
                            }),
                    )
                    .child(
                        Button::new("update-modal-advanced-toggle")
                            .ghost()
                            .with_size(Size::XSmall)
                            .icon(
                                lucide(if advanced {
                                    "icons/chevron-up.svg"
                                } else {
                                    "icons/chevron-down.svg"
                                })
                                .with_size(px(12.0)),
                            )
                            .label(if advanced {
                                "Hide advanced options"
                            } else {
                                "Advanced options"
                            })
                            .on_click(move |_, _, cx| {
                                advanced_e.update(cx, |s, cx| s.toggle_update_advanced(cx));
                            }),
                    ),
            )
            .child(
                Collapsible::new()
                    .open(advanced)
                    .motion_id("update-modal-advanced")
                    .content(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                Button::new("update-modal-stage")
                                    .outline()
                                    .with_size(Size::XSmall)
                                    .disabled(installing || !can_stage)
                                    .label(stage_label)
                                    .on_click(move |_, _, cx| {
                                        let info = stage_info.clone();
                                        stage_e.update(cx, |s, cx| s.stage_update(info, cx));
                                    }),
                            )
                            .when(staged.is_some(), |row| {
                                row.child(
                                    Button::new("update-modal-install")
                                        .outline()
                                        .with_size(Size::XSmall)
                                        .disabled(installing)
                                        .label("Install verified installer")
                                        .on_click(move |_, _, cx| {
                                            install_e
                                                .update(cx, |s, cx| s.install_staged_update(cx));
                                        }),
                                )
                                .child(
                                    Button::new("update-modal-discard")
                                        .ghost()
                                        .with_size(Size::XSmall)
                                        .disabled(installing)
                                        .label("Discard staged")
                                        .on_click(move |_, _, cx| {
                                            discard_e
                                                .update(cx, |s, cx| s.discard_staged_update(cx));
                                        }),
                                )
                            })
                            .when(has_rollback, |row| {
                                row.child(
                                    Button::new("update-modal-rollback")
                                        .outline()
                                        .with_size(Size::XSmall)
                                        .disabled(installing)
                                        .label("Rollback previous installer")
                                        .on_click(move |_, _, cx| {
                                            rollback_e.update(cx, |s, cx| s.rollback_update(cx));
                                        }),
                                )
                            })
                            .child(
                                Button::new("update-modal-release")
                                    .outline()
                                    .with_size(Size::XSmall)
                                    .label("Open release page")
                                    .on_click(move |_, _, cx| {
                                        let state = github_e.clone();
                                        let url = html_url.clone();
                                        let backend = state.read(cx).backend.clone();
                                        spawn_with_result(
                                            cx,
                                            async move { backend.open_external_url(url).await },
                                            move |res, cx| {
                                                if let Err(err) = res {
                                                    state.update(cx, |s, cx| {
                                                        s.push_toast(
                                                            err.message,
                                                            ToastTone::Error,
                                                            cx,
                                                        )
                                                    });
                                                }
                                            },
                                        );
                                    }),
                            ),
                    ),
            ),
    );

    div()
        .id("update-modal-backdrop")
        .absolute()
        .inset(px(0.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(theme.colors.background.opacity(0.72))
        .on_click(move |_, _, cx| {
            backdrop_e.update(cx, |s, cx| s.close_update_modal(cx));
        })
        .child(panel)
        .into_any_element()
}
