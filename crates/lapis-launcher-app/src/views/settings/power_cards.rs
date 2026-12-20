//! Settings cards for Phase 11: backup/profile transfer, local API, diagnostics, app storage.

use std::path::PathBuf;

use chrono::Utc;
use gpui::{Context, Div, ParentElement, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    switch::Switch,
};

use super::{SettingsView, card_title, divided_row, setting_row, settings_card};
use crate::maintenance::{AppStorageStats, app_storage_stats, logs_dir};
use crate::profile_transfer::{
    default_profile_file_name, export_profile_json, read_profile_file, write_profile_file,
};
use crate::state::{LauncherState, ToastTone};
use crate::widgets::format_bytes;

/// Backup & restore launcher config / import-export profile card.
pub(super) fn render_backup_card(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let include_identity = view.power.include_identity;
    let feedback = view.power.profile_feedback.clone();
    let state = view.state.read(cx);
    let data_dir = crate::prefs::portable_dir()
        .map(std::path::Path::to_path_buf)
        .or_else(|| state.backend.data_dir());
    let data_dir_text = data_dir
        .as_ref()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_else(|| "unavailable".to_owned());
    let portable = crate::prefs::is_portable();
    let kiosk = state.kiosk_mode;

    let mut card = settings_card(&theme)
        .child(card_title(
            "Backup & Restore Launcher Config",
            Some("Export or import a full launcher profile JSON (preferences, sidebar, themes, profiles, saved filters). API tokens and secrets are always excluded."),
            &theme,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(theme.colors.foreground)
                                .child("Data folder"),
                        )
                        .when(portable, |row| {
                            row.child(crate::widgets::status_pill("Portable mode", theme.colors.success))
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .whitespace_normal()
                        .child(format!(
                            "{data_dir_text}{}",
                            if portable {
                                " (--portable: data lives beside the executable in lapis-data/)"
                            } else {
                                ""
                            }
                        )),
                )
                .when(kiosk, |col| {
                    col.child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.primary)
                            .child("Kiosk mode is active (--kiosk or General → Kiosk)."),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child("Export backup / profile"),
                )
                .child(Input::new(&view.power.backup_path_input).cleanable(true))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            Button::new("profile-export-btn")
                                .primary()
                                .with_size(Size::Small)
                                .label("Export profile JSON")
                                .on_click(cx.listener(|this, _, _, cx| this.export_profile(cx))),
                        )
                        .child(
                            Switch::new("profile-include-identity")
                                .checked(include_identity)
                                .on_change(cx.listener(|this, &next, _, cx| {
                                    this.power.include_identity = next;
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Include Steam identity (optional)"),
                        ),
                ),
        )
        .child(divided_row(
            &theme,
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child("Import backup / profile"),
                )
                .child(Input::new(&view.power.import_path_input).cleanable(true))
                .child(
                    Button::new("profile-import-btn")
                        .outline()
                        .with_size(Size::Small)
                        .label("Import and apply")
                        .on_click(cx.listener(|this, _, _, cx| this.import_profile(cx))),
                ),
        ));
    if let Some((ok, msg)) = feedback {
        card = card.child(
            div()
                .text_xs()
                .text_color(if ok {
                    theme.colors.success
                } else {
                    theme.colors.danger
                })
                .whitespace_normal()
                .child(msg),
        );
    }
    card
}

/// Opt-in localhost HTTP API card (bearer token, port, endpoints).
pub(super) fn render_api_card(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let st = view.state.read(cx);
    let enabled = st.api_enabled;
    let port = st.api_port;
    let token = st.api_token.clone();
    let listening = st.api_server.as_ref().map(|host| host.base_url());
    let is_mock = st.backend.is_mock();

    let token_text = match token.as_deref() {
        Some(t) if t.len() >= 16 => t.to_owned(),
        _ => "No token yet — enable the API to generate one.".to_owned(),
    };
    let copy_token = token.clone();
    let mut card = settings_card(&theme)
        .child(setting_row(
            "Local HTTP API",
            Some("Disabled by default. Binds 127.0.0.1 only and requires `Authorization: Bearer <token>` on every request. No secrets or tokens are exposed by the endpoints."),
            Switch::new("api-enabled-switch")
                .checked(enabled)
                .on_change(cx.listener(|this, &next, _, cx| {
                    this.state.update(cx, |s, cx| s.set_api_enabled(next, cx));
                })),
            &theme,
        ))
        .child(divided_row(
            &theme,
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!("Current port: {port}")),
                        )
                        .child(Input::new(&view.power.api_port_input).cleanable(false))
                        .child(
                            Button::new("api-apply-port")
                                .outline()
                                .with_size(Size::Small)
                                .label("Apply port")
                                .on_click(cx.listener(|this, _, _, cx| this.apply_api_port(cx))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Bearer token"),
                        )
                        .child(
                            Button::new("api-copy-token")
                                .outline()
                                .with_size(Size::XSmall)
                                .disabled(token.is_none())
                                .label("Copy token")
                                .on_click(move |_, _, cx| {
                                    if let Some(t) = copy_token.clone() {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(t));
                                    }
                                }),
                        )
                        .child(
                            Button::new("api-regen-token")
                                .outline()
                                .with_size(Size::XSmall)
                                .label("Regenerate token")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.update(cx, |s, cx| s.regenerate_api_token(cx));
                                })),
                        ),
                )
                .child(
                    div()
                        .p(px(8.0))
                        .rounded(px(6.0))
                        .bg(theme.colors.muted)
                        .border_1()
                        .border_color(theme.colors.border)
                        .text_xs()
                        .text_color(theme.colors.foreground)
                        .child(token_text),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(match listening {
                            Some(_) => theme.colors.success,
                            None if enabled => theme.colors.warning,
                            None => theme.colors.muted_foreground,
                        })
                        .child(match listening {
                            Some(url) => format!(
                                "Listening on {url} · endpoints: GET /status, GET /games, POST /refresh, POST /launch?id=…, POST /install?id=…"
                            ),
                            None if enabled && is_mock => "Starting on mock backend…".to_owned(),
                            None if enabled => "Not listening (see Activity log for the bind error).".to_owned(),
                            None => "Stopped. Enable the switch to start the localhost-only server.".to_owned(),
                        }),
                ),
        ));
    card = card.child(
        div()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .whitespace_normal()
            .child(
                "Example: curl -H \"Authorization: Bearer <token>\" http://127.0.0.1:<port>/status",
            ),
    );
    card
}

/// Redacted diagnostics bundle export + crash report location card.
pub(super) fn render_diagnostics_card(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let state = view.state.clone();
    let data_dir = view.state.read(cx).backend.data_dir();
    let logs_text = data_dir
        .as_ref()
        .map(|d| logs_dir(d).to_string_lossy().into_owned())
        .unwrap_or_else(|| "logs folder unavailable".to_owned());
    let logs_btn = logs_text.clone();
    settings_card(&theme)
        .child(card_title(
            "Crash Reports & Diagnostics Export",
            Some("Panics are captured to logs/crash-*.log. Export a redacted zip with recent logs, status, sanitized prefs and crash reports — tokens, secrets and long absolute paths are removed."),
            &theme,
        ))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .whitespace_normal()
                .child(format!("Crash log folder: {logs_text}")),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("diag-export-zip")
                        .primary()
                        .with_size(Size::Small)
                        .label("Export diagnostics zip")
                        .on_click(move |_, _, cx| {
                            state.update(cx, |s, cx| s.export_diagnostics(cx));
                        }),
                )
                .child(
                    Button::new("diag-open-logs")
                        .outline()
                        .with_size(Size::Small)
                        .label("Open crash log folder")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let dir = logs_btn.clone();
                            this.open_path_dir(dir, cx);
                        })),
                ),
        )
}

/// App-managed storage growth stats, image cache cap/clear, and log retention pruning.
pub(super) fn render_app_storage_card(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let st = view.state.read(cx);
    let cap_mb = st.image_cache_cap_mb;
    let retention = st.log_retention_days;
    let busy = view.power.busy_maintenance;
    let stats = view.power.app_storage.unwrap_or_default();
    let rows: [(&str, u64, usize, gpui::Hsla); 5] = [
        (
            "Database files",
            stats.db.bytes,
            stats.db.files,
            theme.colors.primary,
        ),
        (
            "Logs",
            stats.logs.bytes,
            stats.logs.files,
            theme.colors.warning,
        ),
        (
            "Image cache",
            stats.images.bytes,
            stats.images.files,
            theme.colors.info,
        ),
        (
            "Update staging",
            stats.updates.bytes,
            stats.updates.files,
            theme.colors.success,
        ),
        (
            "Other app files",
            stats.other.bytes,
            stats.other.files,
            theme.colors.muted_foreground,
        ),
    ];
    let mut breakdown = div().flex().flex_col().gap(px(6.0));
    for (name, bytes, files, color) in rows {
        breakdown = breakdown.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().w(px(8.0)).h(px(8.0)).rounded(px(2.0)).bg(color))
                        .child(
                            div()
                                .font_medium()
                                .text_color(theme.colors.foreground)
                                .child(name),
                        )
                        .child(
                            div()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!("({files} files)")),
                        ),
                )
                .child(
                    div()
                        .font_semibold()
                        .text_color(theme.colors.foreground)
                        .child(format_bytes(bytes)),
                ),
        );
    }
    let cap_label = if cap_mb == 0 {
        "Unlimited".to_owned()
    } else {
        format!("{cap_mb} MiB")
    };
    settings_card(&theme)
        .child(card_title(
            "App Storage Growth & Retention",
            Some(&format!(
                "App-managed folders only (database, logs, cache/images, updates staging). Total {} · image cache cap {cap_label} · log retention {retention} days.",
                format_bytes(stats.total.bytes)
            )),
            &theme,
        ))
        .child(breakdown)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    Button::new("app-storage-rescan")
                        .secondary()
                        .with_size(Size::Small)
                        .loading(busy)
                        .label("Rescan app storage")
                        .on_click(cx.listener(|this, _, _, cx| this.rescan_app_storage(cx))),
                )
        )
        .child(divided_row(
            &theme,
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child("Image cache cap (LRU eviction on overflow)"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Button::new("img-cap-enforce")
                                .outline()
                                .with_size(Size::XSmall)
                                .label("Enforce cap now")
                                .on_click(cx.listener(move |this, _, _, cx| this.apply_image_cap(cap_mb, true, cx))),
                        )
                        .children([64u64, 128, 256, 512].into_iter().map(|mb| {
                            let active = cap_mb == mb;
                            Button::new(("img-cap", mb as usize))
                                .with_size(Size::XSmall)
                                .when(active, |b| b.primary())
                                .when(!active, |b| b.outline())
                                .label(format!("{mb} MiB"))
                                .on_click(cx.listener(move |this, _, _, cx| this.apply_image_cap(mb, false, cx)))
                        }))
                        .child(
                            Button::new("img-cap-unlimited")
                                .with_size(Size::XSmall)
                                .when(cap_mb == 0, |b| b.primary())
                                .when(cap_mb != 0, |b| b.outline())
                                .label("Unlimited")
                                .on_click(cx.listener(|this, _, _, cx| this.apply_image_cap(0, false, cx))),
                        )
                        .child(
                            Button::new("img-clear-app-cache")
                                .outline()
                                .with_size(Size::XSmall)
                                .label("Clear image cache")
                                .on_click(cx.listener(|this, _, _, cx| this.clear_app_cache(cx))),
                        ),
                ),
        ))
        .child(divided_row(
            &theme,
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child("Safe log retention"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Button::new("log-ret-minus")
                                .outline()
                                .with_size(Size::XSmall)
                                .label("-1 day")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let next = retention.saturating_sub(1).max(1);
                                    this.state.update(cx, |s, cx| s.set_log_retention_days(next, cx));
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.foreground)
                                .child(format!("{retention} days")),
                        )
                        .child(
                            Button::new("log-ret-plus")
                                .outline()
                                .with_size(Size::XSmall)
                                .label("+1 day")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let next = (retention + 1).min(365);
                                    this.state.update(cx, |s, cx| s.set_log_retention_days(next, cx));
                                })),
                        )
                        .child(
                            Button::new("log-ret-prune")
                                .outline()
                                .with_size(Size::XSmall)
                                .label(format!("Prune logs older than {retention} days"))
                                .on_click(cx.listener(move |this, _, _, cx| this.prune_logs_now(cx))),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .whitespace_normal()
                        .child("Engine database VACUUM is not exposed by the engine API; use Prune snapshots / Clear media cache above for engine-side storage. Log pruning and image cache eviction report freed bytes in toasts and the activity log."),
                ),
        ))
}

impl SettingsView {
    pub(super) fn rescan_app_storage(&mut self, cx: &mut Context<SettingsView>) {
        self.power.busy_maintenance = true;
        cx.notify();
        let data_dir = self.state.read(cx).backend.data_dir();
        self.power.app_storage = data_dir.map(|dir| app_storage_stats(&dir));
        self.power.busy_maintenance = false;
        cx.notify();
    }

    pub(super) fn export_profile(&mut self, cx: &mut Context<SettingsView>) {
        let raw = self
            .power
            .backup_path_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        if raw.is_empty() {
            self.power.profile_feedback =
                Some((false, "Enter a backup file path first.".to_owned()));
            cx.notify();
            return;
        }
        let path = PathBuf::from(raw);
        let include = self.power.include_identity;
        let (prefs, identity) = {
            let st = self.state.read(cx);
            (st.current_prefs(), st.identity.clone())
        };
        let json = export_profile_json(&prefs, identity.as_ref(), include, Utc::now());
        match write_profile_file(&path, &json) {
            Ok(()) => {
                self.power.profile_feedback = Some((
                    true,
                    format!(
                        "Exported profile backup to {} (secrets excluded).",
                        path.display()
                    ),
                ));
                self.state.update(cx, |s, cx| {
                    s.log_event(format!("Exported profile backup to {}", path.display()));
                    s.push_toast("Profile backup exported", ToastTone::Success, cx);
                });
            }
            Err(err) => {
                self.power.profile_feedback = Some((false, format!("Export failed: {err}")));
            }
        }
        cx.notify();
    }

    pub(super) fn import_profile(&mut self, cx: &mut Context<SettingsView>) {
        let raw = self
            .power
            .import_path_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        if raw.is_empty() {
            self.power.profile_feedback =
                Some((false, "Enter a profile/backup file path first.".to_owned()));
            cx.notify();
            return;
        }
        let path = PathBuf::from(raw);
        match read_profile_file(&path) {
            Ok((prefs, identity)) => {
                self.state
                    .update(cx, |s, cx| s.apply_imported_profile(&prefs, identity, cx));
                self.power.profile_feedback = Some((
                    true,
                    format!(
                        "Imported profile from {}. API token/secrets were not imported.",
                        path.display()
                    ),
                ));
                self.rescan_app_storage(cx);
            }
            Err(err) => {
                self.power.profile_feedback = Some((false, err));
            }
        }
        cx.notify();
    }

    pub(super) fn apply_api_port(&mut self, cx: &mut Context<SettingsView>) {
        let raw = self.power.api_port_input.read(cx).value().trim().to_owned();
        match raw.parse::<u16>() {
            Ok(port) if port >= 1024 => {
                self.state.update(cx, |s, cx| s.set_api_port(port, cx));
            }
            _ => {
                self.state.update(cx, |s, cx| {
                    s.push_toast(
                        "Enter a port number between 1024 and 65535.",
                        ToastTone::Warning,
                        cx,
                    );
                });
            }
        }
    }

    pub(super) fn apply_image_cap(
        &mut self,
        cap_mb: u64,
        enforce_only: bool,
        cx: &mut Context<SettingsView>,
    ) {
        if enforce_only {
            let data_dir = self.state.read(cx).backend.data_dir();
            let freed = crate::image_cache::enforce_image_cache_cap(
                data_dir.as_deref(),
                cap_mb.saturating_mul(1024 * 1024),
            );
            self.state.update(cx, |s, cx| {
                s.log_event(format!("Image cache cap enforced · freed {freed} bytes"));
                s.push_toast(
                    format!("Image cache cap enforced · freed {freed} bytes"),
                    ToastTone::Info,
                    cx,
                );
            });
        } else {
            self.state
                .update(cx, |s, cx| s.set_image_cache_cap_mb(cap_mb, cx));
        }
        self.rescan_app_storage(cx);
    }

    pub(super) fn clear_app_cache(&mut self, cx: &mut Context<SettingsView>) {
        self.state.update(cx, |s, cx| s.clear_app_image_cache(cx));
        self.rescan_app_storage(cx);
    }

    pub(super) fn prune_logs_now(&mut self, cx: &mut Context<SettingsView>) {
        self.state.update(cx, |s, cx| s.prune_app_logs(cx));
        self.rescan_app_storage(cx);
    }

    pub(super) fn open_path_dir(&mut self, dir: String, cx: &mut Context<SettingsView>) {
        let (backend, state) = (self.state.read(cx).backend.clone(), self.state.clone());
        crate::runtime::spawn_with_result(
            cx,
            async move { backend.open_dir(PathBuf::from(dir)).await },
            move |res, cx| {
                if let Err(err) = res {
                    state.update(cx, |s, cx| s.push_toast(err.message, ToastTone::Error, cx));
                }
            },
        );
    }
}

/// Shared helper for placeholder stats when data folder is unavailable.
#[allow(dead_code)]
pub(super) fn empty_app_stats() -> AppStorageStats {
    AppStorageStats::default()
}

/// Default backup path for a fresh export (used by tests / future reset actions).
#[allow(dead_code)]
pub(super) fn suggested_backup_path(data_dir: &std::path::Path) -> PathBuf {
    data_dir.join(default_profile_file_name(Utc::now()))
}

#[allow(dead_code)]
fn _keep_setting_imports(_: &LauncherState) {}
