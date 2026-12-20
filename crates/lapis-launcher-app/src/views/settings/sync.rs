//! Server & Cloud Sync settings: device status, conflict resolution, remotes, and devices.

use chrono::{DateTime, Utc};
use gpui::{Context, Div, ParentElement, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};
use lapis_domain::{RemoteEncryption, RemoteState};
use lapis_engine::{ConflictChoice, ConflictSideKind, RemoteDto, SyncConflictDto, SyncStatusState};
use serde_json::{Value, json};

use super::{SettingsView, card_title, section_header, settings_card};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{
    LapisIcon, SyncBadgeTone, format_bytes, format_playtime, format_relative, status_pill,
    sync_indicator,
};

/// Renders the Server & Cloud Sync settings page (cloud/server remotes only).
pub(super) fn render_sync(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let st = view.state.read(cx);
    let _tick = st.clock_tick;
    let now = Utc::now();
    let (is_syncing, sync_status, conflicts, remotes, tone) = (
        st.is_syncing,
        st.sync_status.clone(),
        st.conflicts.clone(),
        st.remotes.clone(),
        st.sync_tone(),
    );

    let (status_icon, status_label, badge_label) = match tone {
        SyncBadgeTone::Syncing => (LapisIcon::CloudSync, "Syncing now…".to_string(), "Syncing"),
        SyncBadgeTone::Warning => (
            LapisIcon::CloudAlert,
            format!("{} open conflict(s)", conflicts.len()),
            "Conflicts",
        ),
        SyncBadgeTone::Danger => (
            LapisIcon::CloudAlert,
            "Last sync reported an error".into(),
            "Error",
        ),
        SyncBadgeTone::Ok => (
            LapisIcon::CloudSave,
            "Cloud & server sync ready".into(),
            "Synced",
        ),
        SyncBadgeTone::Offline => match sync_status.as_ref().map(|s| s.state) {
            Some(SyncStatusState::Offline) => (
                LapisIcon::CloudAlert,
                "Remote unreachable".into(),
                "Offline",
            ),
            _ => (
                LapisIcon::ServerNode,
                "No sync remote configured".into(),
                "Offline",
            ),
        },
    };
    let last_sync = sync_status
        .as_ref()
        .and_then(|s| s.last_sync_at)
        .map(|ts| format!("Last sync {}", format_relative(ts, now)))
        .unwrap_or_else(|| "Never synced yet".into());
    let pending = sync_status
        .as_ref()
        .map(|s| {
            format!(
                "{} pending ops · {} missing blobs",
                s.pending_ops, s.missing_blobs
            )
        })
        .unwrap_or_else(|| "Waiting for engine sync status".into());

    let sync_now_state = view.state.clone();
    let overview_card = settings_card(&theme)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .w(px(38.0))
                                .h(px(38.0))
                                .rounded(px(10.0))
                                .bg(tone.color(&theme).opacity(0.14))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(status_icon)
                                        .with_size(px(20.0))
                                        .text_color(tone.color(&theme)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(theme.colors.foreground)
                                        .child(status_label),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.colors.muted_foreground)
                                        .child(format!("{last_sync} · {pending}")),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(sync_indicator(tone, badge_label, &theme))
                        .child(
                            Button::new("settings-sync-now")
                                .primary()
                                .with_size(Size::Small)
                                .loading(is_syncing)
                                .icon(Icon::new(LapisIcon::CloudSync))
                                .label("Sync now")
                                .on_click(move |_, _, cx| {
                                    sync_now_state.update(cx, |s, cx| s.trigger_sync_now(cx))
                                }),
                        ),
                ),
        )
        .child(
            div()
                .pt(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.6))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.muted_foreground)
                        .child("This device:"),
                )
                .child(
                    div()
                        .w(px(220.0))
                        .child(Input::new(&view.device_name_input).cleanable(false)),
                )
                .child(
                    Button::new("settings-rename-device")
                        .secondary()
                        .with_size(Size::Small)
                        .label("Rename")
                        .on_click(cx.listener(|this, _, _, cx| this.save_device_name(cx))),
                )
                .when_some(
                    sync_status.as_ref().map(|s| s.device_id.clone()),
                    |row, id| {
                        row.child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!("ID: {id}")),
                        )
                    },
                ),
        );

    let mut page = div().flex().flex_col().gap(px(18.0))
        .child(section_header("Server & Cloud Sync", "Sync saves, playtime, and configuration across devices via Lapis Server and Cloud remotes.", &theme))
        .child(overview_card);
    if !conflicts.is_empty() {
        page = page.child(render_conflicts_card(view, &conflicts, now, &theme, cx));
    }
    page.child(render_remotes_card(view, &remotes, now, &theme, cx))
        .child(render_devices_card(view, now, &theme, cx))
}

fn render_conflicts_card(
    view: &SettingsView,
    conflicts: &[SyncConflictDto],
    now: DateTime<Utc>,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let games = &view.state.read(cx).games;
    let mut card = settings_card(theme).child(card_title(
        "Open Save Conflicts",
        Some(
            "Two devices saved divergent progress. Choose which snapshot becomes the active head.",
        ),
        theme,
    ));
    for (idx, conflict) in conflicts.iter().enumerate() {
        let game_title = games
            .iter()
            .find(|g| g.id == conflict.game_id)
            .map(|g| g.title.clone())
            .unwrap_or_else(|| format!("Game {}", conflict.game_id));
        let busy = view.busy_conflict.as_deref() == Some(conflict.id.as_str());
        let (cid_l, cid_r, cid_b) = (
            conflict.id.clone(),
            conflict.id.clone(),
            conflict.id.clone(),
        );

        let mut sides_row = div().flex().flex_wrap().gap(px(10.0));
        for side in &conflict.sides {
            let is_local = side.side == ConflictSideKind::Local;
            let dev_name = side
                .device_name
                .clone()
                .unwrap_or_else(|| side.device_id.clone());
            let pt = side
                .playtime_seconds
                .map(format_playtime)
                .unwrap_or_else(|| "—".into());
            sides_row = sides_row.child(
                div()
                    .flex_1()
                    .min_w(px(210.0))
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(if is_local {
                        theme.colors.primary.opacity(0.45)
                    } else {
                        theme.colors.border
                    })
                    .bg(theme.colors.muted)
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(theme.colors.foreground)
                            .child(format!(
                                "{} · {dev_name}",
                                if is_local {
                                    "This device"
                                } else {
                                    "Remote device"
                                }
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!(
                                "{} · {} · {pt}",
                                format_relative(side.saved_at, now),
                                format_bytes(side.size_bytes)
                            )),
                    ),
            );
        }

        card = card.child(
            div()
                .p(px(12.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.warning.opacity(0.45))
                .bg(theme.colors.warning.opacity(0.06))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .child(game_title),
                        )
                        .child(status_pill(
                            format!("Detected {}", format_relative(conflict.detected_at, now)),
                            theme.colors.warning,
                        )),
                )
                .child(sides_row)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            Button::new(("conflict-local", idx))
                                .primary()
                                .with_size(Size::Small)
                                .disabled(busy)
                                .label("Keep this device")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.resolve_conflict(
                                        cid_l.clone(),
                                        ConflictChoice::KeepLocal,
                                        cx,
                                    )
                                })),
                        )
                        .child(
                            Button::new(("conflict-remote", idx))
                                .secondary()
                                .with_size(Size::Small)
                                .disabled(busy)
                                .label("Keep remote")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.resolve_conflict(
                                        cid_r.clone(),
                                        ConflictChoice::KeepRemote,
                                        cx,
                                    )
                                })),
                        )
                        .child(
                            Button::new(("conflict-both", idx))
                                .outline()
                                .with_size(Size::Small)
                                .disabled(busy)
                                .label("Keep both")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.resolve_conflict(
                                        cid_b.clone(),
                                        ConflictChoice::KeepBoth,
                                        cx,
                                    )
                                })),
                        ),
                ),
        );
    }
    card
}

fn render_remotes_card(
    view: &SettingsView,
    remotes: &[RemoteDto],
    now: DateTime<Utc>,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut card = settings_card(theme).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(card_title(
                "Server & Cloud Remotes",
                Some("Configured Lapis Server and Cloud Storage endpoints."),
                theme,
            ))
            .child(
                Button::new("settings-add-remote")
                    .primary()
                    .with_size(Size::Small)
                    .icon(Icon::new(IconName::Plus))
                    .label("Add Remote")
                    .on_click(cx.listener(|this, _, window, cx| this.open_add_remote(window, cx))),
            ),
    );
    if remotes.is_empty() {
        return card.child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child(
                    "No remotes configured yet. Install or enable a remote extension to add one.",
                ),
        );
    }
    for (idx, remote) in remotes.iter().enumerate() {
        let (state_label, state_color) = match remote.status.state {
            RemoteState::Ok => ("Connected", theme.colors.success),
            RemoteState::Degraded => ("Degraded", theme.colors.warning),
            RemoteState::Offline => ("Offline", theme.colors.muted_foreground),
            RemoteState::AuthRequired => ("Auth required", theme.colors.warning),
            RemoteState::Locked => ("Locked", theme.colors.warning),
            RemoteState::Error => ("Error", theme.colors.danger),
        };
        let enc_label = match remote.encryption {
            RemoteEncryption::EndToEnd => "E2E Encrypted",
            RemoteEncryption::PerInstance => "Per-instance",
            RemoteEncryption::None => "Standard",
        };
        let sync_time = remote
            .last_sync_at
            .map(|ts| format!("Synced {}", format_relative(ts, now)))
            .unwrap_or_else(|| "Not synced yet".into());
        let quota = match (remote.status.used_bytes, remote.status.quota_bytes) {
            (Some(u), Some(q)) => format!(" · {} / {}", format_bytes(u), format_bytes(q)),
            (Some(u), None) => format!(" · {} used", format_bytes(u)),
            _ => String::new(),
        };
        let busy = view.busy_remote.as_deref() == Some(remote.remote_id.as_str());
        let feedback = view.remote_feedback.get(&remote.remote_id).cloned();
        let (ext_t, rid_t) = (remote.extension_id.clone(), remote.remote_id.clone());
        let (ext_a, rid_a) = (remote.extension_id.clone(), remote.remote_id.clone());
        let (ext_u, rid_u) = (remote.extension_id.clone(), remote.remote_id.clone());
        let is_locked = remote.status.state == RemoteState::Locked;
        let is_uninit = remote
            .status
            .message
            .as_deref()
            .is_some_and(|m| m.to_ascii_lowercase().contains("nothing is set up"));
        let unlock_open = view
            .unlock_remote
            .as_ref()
            .is_some_and(|(id, _, _)| id == &remote.remote_id);
        let rid_rm = remote.remote_id.clone();

        card = card.child(
            div()
                .p(px(12.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .flex()
                .flex_col()
                .gap(px(8.0))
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
                                .gap(px(10.0))
                                .child({
                                    let backend_kind = remote
                                        .config
                                        .get("backend")
                                        .and_then(|v| v.as_str())
                                        .or_else(|| {
                                            remote.config.get("kind").and_then(|v| v.as_str())
                                        })
                                        .unwrap_or("")
                                        .to_ascii_lowercase();
                                    let name_lower = remote.name.to_ascii_lowercase();
                                    let icon = if backend_kind.contains("gdrive")
                                        || backend_kind.contains("google")
                                        || name_lower.contains("google")
                                    {
                                        Icon::default().path("icons/brand-google.svg")
                                    } else if backend_kind.contains("s3")
                                        || name_lower.contains("s3")
                                    {
                                        Icon::default().path("icons/brand-s3.svg")
                                    } else if backend_kind.contains("webdav")
                                        || name_lower.contains("webdav")
                                    {
                                        Icon::new(IconName::Globe)
                                    } else if backend_kind == "fs"
                                        || backend_kind.contains("local")
                                        || name_lower.contains("local")
                                    {
                                        Icon::new(IconName::Folder)
                                    } else {
                                        Icon::new(LapisIcon::ServerNode)
                                    };
                                    icon.with_size(px(18.0)).text_color(theme.colors.primary)
                                })
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_semibold()
                                                        .text_color(theme.colors.foreground)
                                                        .child(remote.name.clone()),
                                                )
                                                .child(status_pill(state_label, state_color)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.colors.muted_foreground)
                                                .child(format!(
                                                    "{} · {enc_label} · {sync_time}{quota}",
                                                    remote.extension_id
                                                )),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .when(is_locked, |row| {
                                    row.child(
                                        Button::new(("rem-unlock", idx))
                                            .primary()
                                            .with_size(Size::XSmall)
                                            .disabled(busy)
                                            .icon(Icon::new(IconName::Check))
                                            .label(if is_uninit {
                                                "Set up Encryption"
                                            } else {
                                                "Unlock"
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.unlock_remote = Some((
                                                    rid_u.clone(),
                                                    ext_u.clone(),
                                                    is_uninit,
                                                ));
                                                cx.notify();
                                            })),
                                    )
                                })
                                .child(
                                    Button::new(("rem-test", idx))
                                        .secondary()
                                        .with_size(Size::XSmall)
                                        .disabled(busy)
                                        .icon(Icon::new(IconName::RefreshCw))
                                        .label("Test")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.call_remote(
                                                ext_t.clone(),
                                                rid_t.clone(),
                                                "test",
                                                cx,
                                            )
                                        })),
                                )
                                .child(
                                    Button::new(("rem-auth", idx))
                                        .outline()
                                        .with_size(Size::XSmall)
                                        .disabled(busy)
                                        .icon(Icon::new(IconName::ExternalLink))
                                        .label("Authorize")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.call_remote(
                                                ext_a.clone(),
                                                rid_a.clone(),
                                                "authorize",
                                                cx,
                                            )
                                        })),
                                )
                                .child(
                                    Button::new(("rem-rm", idx))
                                        .ghost()
                                        .with_size(Size::XSmall)
                                        .disabled(busy)
                                        .icon(Icon::new(IconName::Delete))
                                        .label("Remove")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.remove_remote(rid_rm.clone(), cx)
                                        })),
                                ),
                        ),
                )
                .when(unlock_open, |d| {
                    let create_new = view
                        .unlock_remote
                        .as_ref()
                        .map(|(_, _, c)| *c)
                        .unwrap_or(is_uninit);
                    let (ext_sub, rid_sub) =
                        (remote.extension_id.clone(), remote.remote_id.clone());
                    let hint = if create_new {
                        "Pick a passphrase for end-to-end encryption (Argon2id + XChaCha20-Poly1305). You'll enter it once on each device you connect."
                    } else {
                        "Existing encrypted backup detected. Enter its passphrase to continue syncing, or add a separate remote if another person shares this account."
                    };
                    d.child(
                        div()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(theme.colors.background)
                            .border_1()
                            .border_color(theme.colors.primary.opacity(0.4))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(hint),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(220.0))
                                            .child(Input::new(&view.remote_passphrase_input)),
                                    )
                                    .child(
                                        Button::new(("rem-unlock-go", idx))
                                            .primary()
                                            .with_size(Size::Small)
                                            .disabled(busy)
                                            .label(if create_new {
                                                "Create Encrypted Sync"
                                            } else {
                                                "Unlock & Sync"
                                            })
                                            .on_click(cx.listener(move |this, _, w, cx| {
                                                this.submit_unlock(
                                                    ext_sub.clone(),
                                                    rid_sub.clone(),
                                                    create_new,
                                                    w,
                                                    cx,
                                                )
                                            })),
                                    )
                                    .child(
                                        Button::new(("rem-unlock-cancel", idx))
                                            .ghost()
                                            .with_size(Size::Small)
                                            .label("Cancel")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.unlock_remote = None;
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                })
                .when_some(remote.status.message.clone(), |d, msg| {
                    d.child(div().text_xs().text_color(theme.colors.warning).child(msg))
                })
                .when_some(feedback, |d, (ok, msg)| {
                    d.child(
                        div()
                            .text_xs()
                            .text_color(if ok {
                                theme.colors.success
                            } else {
                                theme.colors.danger
                            })
                            .child(msg),
                    )
                }),
        );
    }
    card
}

fn render_devices_card(
    view: &SettingsView,
    now: DateTime<Utc>,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let mut card = settings_card(theme).child(card_title(
        "Synced Devices",
        Some("Devices sharing save histories across your remotes."),
        theme,
    ));
    if view.devices.is_empty() {
        return card.child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child("No devices recorded yet."),
        );
    }
    for (idx, dev) in view.devices.iter().enumerate() {
        let seen = dev
            .last_sync_at
            .or(dev.last_seen_at)
            .map(|ts| format_relative(ts, now))
            .unwrap_or_else(|| "never".into());
        let dev_id = dev.device_id.clone();
        card = card.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .py(px(8.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.5))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .text_color(theme.colors.foreground)
                                        .child(dev.name.clone()),
                                )
                                .when(dev.is_this_device, |d| {
                                    d.child(status_pill("This device", theme.colors.primary))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!("{} · last seen {seen}", dev.os)),
                        ),
                )
                .when(!dev.is_this_device, |row| {
                    row.child(
                        Button::new(("dev-forget", idx))
                            .ghost()
                            .with_size(Size::XSmall)
                            .label("Forget")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.forget_device(dev_id.clone(), cx)
                            })),
                    )
                }),
        );
    }
    card
}

impl SettingsView {
    fn save_device_name(&mut self, cx: &mut Context<Self>) {
        let name = self.device_name_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast("Device name cannot be empty", ToastTone::Warning, cx)
            });
            return;
        }
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                backend.set_device_name(name).await?;
                backend.devices().await
            },
            move |res, cx| match res {
                Ok(devs) => {
                    state.update(cx, |s, cx| {
                        s.push_toast("Device name updated", ToastTone::Success, cx);
                        s.refresh_sync(cx);
                    });
                    let _ = weak.update(cx, |this, cx| {
                        this.devices = devs;
                        cx.notify();
                    });
                }
                Err(err) => {
                    state.update(cx, |s, cx| s.push_toast(err.message, ToastTone::Error, cx))
                }
            },
        );
    }

    fn resolve_conflict(
        &mut self,
        conflict_id: String,
        choice: ConflictChoice,
        cx: &mut Context<Self>,
    ) {
        self.busy_conflict = Some(conflict_id.clone());
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move { backend.resolve_conflict(conflict_id, choice).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_conflict = None;
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("Save conflict resolved", ToastTone::Success, cx);
                        s.refresh_sync(cx);
                        s.refresh_saves(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Resolve failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    fn submit_unlock(
        &mut self,
        extension_id: String,
        remote_id: String,
        create_new: bool,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let passphrase = self.remote_passphrase_input.read(cx).value().to_string();
        if passphrase.is_empty() {
            self.remote_feedback.insert(
                remote_id,
                (false, "Please enter a passphrase first.".into()),
            );
            cx.notify();
            return;
        }
        self.remote_passphrase_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.busy_remote = Some(remote_id.clone());
        cx.notify();
        let (backend, state, weak, rid) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
            remote_id.clone(),
        );
        spawn_with_result(
            cx,
            async move {
                backend
                    .remote_call(
                        extension_id,
                        remote_id,
                        "unlock".to_string(),
                        json!({ "create": create_new, "passphrase": passphrase }),
                    )
                    .await
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_remote = None;
                    match &res {
                        Ok(_) => {
                            this.unlock_remote = None;
                            this.remote_feedback
                                .insert(rid, (true, "Encrypted remote unlocked and ready.".into()));
                        }
                        Err(err) => {
                            this.remote_feedback
                                .insert(rid, (false, err.message.clone()));
                        }
                    }
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast(
                            if create_new {
                                "Encrypted sync initialized"
                            } else {
                                "Encrypted remote unlocked"
                            },
                            ToastTone::Success,
                            cx,
                        );
                        s.refresh_sync(cx);
                        s.trigger_sync_now(cx);
                    }
                    Err(err) => {
                        s.push_toast(err.message, ToastTone::Error, cx);
                    }
                });
            },
        );
    }

    fn call_remote(
        &mut self,
        extension_id: String,
        remote_id: String,
        method: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.busy_remote = Some(remote_id.clone());
        cx.notify();
        let (backend, state, weak, rid) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
            remote_id.clone(),
        );
        spawn_with_result(
            cx,
            async move {
                let params = if method == "unlock" {
                    json!({ "create": true })
                } else {
                    json!({})
                };
                let val = backend
                    .remote_call(extension_id, remote_id, method.to_string(), params)
                    .await?;
                let opened = if method == "authorize" {
                    if let Some(url) = extract_auth_url(&val) {
                        backend.open_external_url(url.to_string()).await?;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                Ok::<bool, lapis_engine::EngineError>(opened)
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_remote = None;
                    let entry = match &res {
                        Ok(true) => (true, "Opened authorization URL in your browser.".into()),
                        Ok(false) if method == "authorize" => {
                            (true, "Authorization check completed.".into())
                        }
                        Ok(false) if method == "unlock" => {
                            (true, "Remote initialized and unlocked.".into())
                        }
                        Ok(false) => (true, "Remote connection test passed.".into()),
                        Err(err) => (false, err.message.clone()),
                    };
                    this.remote_feedback.insert(rid, entry);
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast(
                            if method == "authorize" {
                                "Authorization triggered"
                            } else if method == "unlock" {
                                "Remote initialized & unlocked"
                            } else {
                                "Remote test succeeded"
                            },
                            ToastTone::Success,
                            cx,
                        );
                        s.refresh_sync(cx);
                        if method == "unlock" {
                            s.trigger_sync_now(cx);
                        }
                    }
                    Err(err) => s.push_toast(err.message, ToastTone::Error, cx),
                });
            },
        );
    }

    fn remove_remote(&mut self, remote_id: String, cx: &mut Context<Self>) {
        self.busy_remote = Some(remote_id.clone());
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move { backend.remove_remote(remote_id).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_remote = None;
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(()) => {
                        s.push_toast("Remote removed", ToastTone::Info, cx);
                        s.refresh_sync(cx);
                    }
                    Err(err) => s.push_toast(err.message, ToastTone::Error, cx),
                });
            },
        );
    }

    fn forget_device(&mut self, device_id: String, cx: &mut Context<Self>) {
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                backend.forget_device(device_id).await?;
                backend.devices().await
            },
            move |res, cx| match res {
                Ok(devs) => {
                    let _ = weak.update(cx, |this, cx| {
                        this.devices = devs;
                        cx.notify();
                    });
                    state.update(cx, |s, cx| {
                        s.push_toast("Device forgotten", ToastTone::Info, cx)
                    });
                }
                Err(err) => {
                    state.update(cx, |s, cx| s.push_toast(err.message, ToastTone::Error, cx))
                }
            },
        );
    }
}

fn extract_auth_url(value: &Value) -> Option<&str> {
    value
        .get("url")
        .or_else(|| value.get("authUrl"))
        .or_else(|| value.get("authorizationUrl"))
        .and_then(Value::as_str)
        .filter(|s| s.starts_with("https://"))
}
