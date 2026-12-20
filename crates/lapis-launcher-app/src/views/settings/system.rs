//! General & Play, Library & Saves, Storage, and About settings sections.

use chrono::Utc;
use gpui::{Context, Div, Hsla, ParentElement, Styled, div, prelude::FluentBuilder, px, relative};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    switch::Switch,
};
use lapis_domain::EmulatorSaves;
use lapis_engine::{EngineError, StorageUsage};

use super::{SettingsView, card_title, section_header, settings_card};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{LapisIcon, brand_gem, format_bytes, format_relative, status_pill};

enum CleanupKind {
    Media,
    Snapshots,
}

/// Renders the General & Play settings section.
pub(super) fn render_general(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let st = view.state.read(cx);
    let (is_mock, data_dir) = (st.backend.is_mock(), st.backend.data_dir());
    let scripts_enabled = view.scripts_settings.as_ref().is_some_and(|s| s.enabled);
    let proc_count = view
        .processor_settings
        .as_ref()
        .map(|p| p.tools.len())
        .unwrap_or(0);
    let refresh_state = view.state.clone();
    let (conn_label, conn_color) = match &st.engine_status {
        Some(es) if es.connected && is_mock => ("Mock Engine Active", theme.colors.info),
        Some(es) if es.connected => ("Live Engine Connected", theme.colors.success),
        Some(_) => ("Engine Error", theme.colors.danger),
        None => ("Connecting…", theme.colors.muted_foreground),
    };

    let engine_card = settings_card(&theme)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(card_title(
                    "Engine & Data Workspace",
                    data_dir
                        .as_ref()
                        .map(|p| p.to_string_lossy().into_owned())
                        .as_deref(),
                    &theme,
                ))
                .child(status_pill(conn_label, conn_color)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .when_some(data_dir, |row, dir| {
                    row.child(
                        Button::new("gen-open-data-dir")
                            .secondary()
                            .with_size(Size::Small)
                            .icon(Icon::new(IconName::FolderOpen))
                            .label("Open Data Folder")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_data_dir(dir.clone(), cx)
                            })),
                    )
                })
                .child(
                    Button::new("gen-refresh-all")
                        .outline()
                        .with_size(Size::Small)
                        .icon(Icon::new(IconName::RefreshCw))
                        .label("Refresh All Data")
                        .on_click(move |_, _, cx| {
                            refresh_state.update(cx, |s, cx| {
                                s.refresh_all(cx);
                                s.push_toast(
                                    "Refreshing library, sync, and profile…",
                                    ToastTone::Info,
                                    cx,
                                );
                            })
                        }),
                ),
        );

    let close_to_tray = st.close_to_tray;
    let start_with_os = st.start_with_os;
    let verbose_logs = st.verbose_logs;
    let hooks_card = settings_card(&theme)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(card_title(
                    "Minimize to System Tray on Close",
                    Some("Preference for keeping Lapis Launcher running in the background when the window closes (tray host ships in the next update)."),
                    &theme,
                ))
                .child(
                    Switch::new("gen-tray-switch")
                        .checked(close_to_tray)
                        .on_change(cx.listener(|this, &next, _, cx| {
                            this.state.update(cx, |s, cx| s.set_close_to_tray(next, cx));
                        })),
                ),
        )
        .child(
            div()
                .pt(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.6))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(card_title(
                    "Start with Windows",
                    Some("Automatically start Lapis Launcher when you sign in to Windows."),
                    &theme,
                ))
                .child(
                    Switch::new("gen-startup-switch")
                        .checked(start_with_os)
                        .on_change(cx.listener(|this, &next, _, cx| {
                            this.state.update(cx, |s, cx| s.set_start_with_os(next, cx));
                        })),
                ),
        )
        .child(
            div()
                .pt(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.6))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(card_title(
                    "Verbose Debug Logs",
                    Some("Include remote IDs, datasets, game counts, and sync start events in the Activity Logs tab."),
                    &theme,
                ))
                .child(
                    Switch::new("gen-verbose-logs-switch")
                        .checked(verbose_logs)
                        .on_change(cx.listener(|this, &next, _, cx| {
                            this.state.update(cx, |s, cx| s.set_verbose_logs(next, cx));
                        })),
                ),
        )
        .child(
            div()
                .pt(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.6))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(card_title(
                    "Global Launch Scripts",
                    Some("Run configured pre-launch and post-exit hooks around game sessions."),
                    &theme,
                ))
                .child(
                    Switch::new("gen-scripts-switch")
                        .checked(scripts_enabled)
                        .on_change(cx.listener(|this, &next, _, cx| this.toggle_scripts(next, cx))),
                ),
        )
        .child(
            div()
                .pt(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.6))
                .flex()
                .items_center()
                .justify_between()
                .child(card_title(
                    "Executable Processors",
                    Some(
                        "Pre-launch binary patchers and wrapper tools registered with the engine.",
                    ),
                    &theme,
                ))
                .child(status_pill(
                    format!("{proc_count} tool(s)"),
                    theme.colors.muted_foreground,
                )),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(section_header(
            "General & Play",
            "Manage engine connectivity, data folders, and launch hooks.",
            &theme,
        ))
        .child(engine_card)
        .child(hooks_card)
}

/// Renders the Library & Saves settings section.
pub(super) fn render_library_saves(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let is_per_game = view.emulator_saves == EmulatorSaves::PerGame;
    let mode_card = settings_card(&theme)
        .child(div().flex().items_center().gap(px(10.0))
            .child(Icon::new(LapisIcon::EmulatorShield).with_size(px(18.0)).text_color(theme.colors.primary))
            .child(card_title("Steam Emulator Save Isolation", Some("Choose where Goldberg / GSE emulator saves are stored when launching games."), &theme)))
        .child(div().flex().flex_wrap().gap(px(10.0))
            .child(Button::new("emu-mode-per-game").with_size(Size::Small).when(is_per_game, |b| b.primary()).when(!is_per_game, |b| b.secondary())
                .label("Per-game isolated folder").on_click(cx.listener(|this, _, _, cx| this.set_emu_saves(EmulatorSaves::PerGame, cx))))
            .child(Button::new("emu-mode-shared").with_size(Size::Small).when(!is_per_game, |b| b.primary()).when(is_per_game, |b| b.secondary())
                .label("Shared emulator folder").on_click(cx.listener(|this, _, _, cx| this.set_emu_saves(EmulatorSaves::Shared, cx)))))
        .child(div().p(px(12.0)).rounded(px(8.0)).bg(theme.colors.muted).border_1().border_color(theme.colors.border)
            .text_xs().text_color(theme.colors.muted_foreground).child(if is_per_game {
                "Per-game mode stores each title's emulated Steam saves in its own folder under Lapis data, keeping snapshots cleanly separated per game."
            } else {
                "Shared mode writes saves to the emulator's standard shared GSE/Goldberg directory, matching standalone emulator installs."
            }));

    let info_card = settings_card(&theme)
        .child(div().flex().items_center().gap(px(10.0))
            .child(Icon::new(LapisIcon::MemoryCard).with_size(px(18.0)).text_color(theme.colors.info))
            .child(card_title("Save Snapshots & Path Rules", Some("Snapshots run automatically around play sessions and resolve {InstallDir} and {StoreUserId} tokens."), &theme)));

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(section_header(
            "Library & Saves",
            "Configure emulator save isolation and snapshot behavior.",
            &theme,
        ))
        .child(mode_card)
        .child(info_card)
}

/// Renders the Storage usage breakdown and cache cleanup section.
pub(super) fn render_storage(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let (now, busy) = (Utc::now(), view.busy_storage);
    let cats = view.storage.map(|s| s.categories).unwrap_or_default();
    let rows: [(&str, u64, u32, Hsla); 6] = [
        (
            "Games",
            cats.games.bytes,
            cats.games.items,
            theme.colors.primary,
        ),
        (
            "Save Snapshots",
            cats.snapshots.bytes,
            cats.snapshots.items,
            theme.colors.success,
        ),
        (
            "Transfers",
            cats.transfers.bytes,
            cats.transfers.items,
            theme.colors.info,
        ),
        (
            "Extensions",
            cats.extensions.bytes,
            cats.extensions.items,
            theme.colors.cyan,
        ),
        (
            "Media Cache",
            cats.media.bytes,
            cats.media.items,
            theme.colors.warning,
        ),
        (
            "Library Metadata",
            cats.library.bytes,
            cats.library.items,
            theme.colors.muted_foreground,
        ),
    ];
    let total_bytes: u64 = rows.iter().map(|r| r.1).sum();
    let measured = view
        .storage
        .map(|s| format!("Measured {}", format_relative(s.measured_at, now)))
        .unwrap_or_else(|| "Calculating…".into());

    let mut bar = div()
        .w_full()
        .h(px(10.0))
        .rounded_full()
        .overflow_hidden()
        .bg(theme.colors.muted)
        .flex()
        .gap(px(1.0));
    let mut breakdown = div().flex().flex_col().gap(px(8.0));
    for (name, bytes, items, color) in rows {
        if total_bytes > 0 && bytes > 0 {
            bar = bar.child(
                div()
                    .w(relative(
                        (bytes as f32 / total_bytes as f32).clamp(0.01, 1.0),
                    ))
                    .h_full()
                    .bg(color),
            );
        }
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
                        .child(div().w(px(10.0)).h(px(10.0)).rounded(px(3.0)).bg(color))
                        .child(
                            div()
                                .font_medium()
                                .text_color(theme.colors.foreground)
                                .child(name),
                        )
                        .child(
                            div()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!("({items} items)")),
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

    let usage_card = settings_card(&theme)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_lg()
                                .font_bold()
                                .text_color(theme.colors.foreground)
                                .child(format_bytes(total_bytes)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(measured),
                        ),
                )
                .child(
                    Button::new("storage-rescan")
                        .secondary()
                        .with_size(Size::Small)
                        .loading(busy)
                        .icon(Icon::new(IconName::RefreshCw))
                        .label("Rescan")
                        .on_click(cx.listener(|this, _, _, cx| this.rescan_storage(cx))),
                ),
        )
        .child(bar)
        .child(breakdown);

    let cleanup_card = settings_card(&theme)
        .child(card_title(
            "Storage Maintenance",
            Some("Free disk space without removing installed game files."),
            &theme,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    Button::new("st-clear-media")
                        .secondary()
                        .with_size(Size::Small)
                        .disabled(busy)
                        .label("Clear media cache")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.run_storage_cleanup(CleanupKind::Media, cx)
                        })),
                )
                .child(
                    Button::new("st-prune-snaps")
                        .secondary()
                        .with_size(Size::Small)
                        .disabled(busy)
                        .label("Prune snapshots")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.run_storage_cleanup(CleanupKind::Snapshots, cx)
                        })),
                )
                .child(
                    Button::new("st-rm-transfers")
                        .outline()
                        .with_size(Size::Small)
                        .disabled(busy)
                        .label("Remove finished transfers")
                        .on_click(cx.listener(|this, _, _, cx| this.run_remove_transfers(cx))),
                ),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(section_header(
            "Storage",
            "Inspect disk usage by category and reclaim cache or snapshot space.",
            &theme,
        ))
        .child(usage_card)
        .child(cleanup_card)
}

/// Renders the About section with backgroundless gem mark, version info, and beta-aware update check.
pub(super) fn render_about(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let version = view
        .app_info
        .as_ref()
        .map(|a| a.version.clone())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").into());
    let updater_note = view.app_info.as_ref().and_then(|a| a.updater_note.clone());
    let is_beta = version.contains('-');

    let brand_card = settings_card(&theme)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(14.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.0))
                        .child(brand_gem(px(40.0)).flex_shrink_0())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_lg()
                                                .font_bold()
                                                .text_color(theme.colors.foreground)
                                                .child("Lapis Launcher"),
                                        )
                                        .child(status_pill(
                                            format!("v{version}"),
                                            if is_beta {
                                                theme.colors.warning
                                            } else {
                                                theme.colors.primary
                                            },
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.colors.muted_foreground)
                                        .child(
                                            match view.state.read(cx).update_channel {
                                                lapis_launcher_core::updates::UpdateChannel::Beta => {
                                                    "Beta channel (tested full releases)"
                                                }
                                                lapis_launcher_core::updates::UpdateChannel::PreRelease => {
                                                    "Pre-release channel (cutting-edge builds)"
                                                }
                                            },
                                        ),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Button::new("about-check-updates")
                                .primary()
                                .with_size(Size::Small)
                                .loading(view.checking_update)
                                .icon(Icon::new(IconName::RefreshCw))
                                .label("Check for updates")
                                .on_click(cx.listener(|this, _, _, cx| this.check_updates(cx))),
                        )
                        .child(
                            Button::new("about-github")
                                .outline()
                                .with_size(Size::Small)
                                .icon(Icon::new(IconName::ExternalLink))
                                .label("GitHub")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_external(
                                        "https://github.com/omgitsyasir/lapis-launcher".into(),
                                        cx,
                                    )
                                })),
                        ),
                ),
        )
        .when_some(updater_note, |c, note| {
            c.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(note),
            )
        })
        .child({
            let channel = view.state.read(cx).update_channel;
            div()
                .pt(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border.opacity(0.6))
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(card_title(
                    "Update Channel",
                    Some(
                        "Beta receives tested full releases; Pre-release receives cutting-edge builds.",
                    ),
                    &theme,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Button::new("about-ch-beta")
                                .with_size(Size::XSmall)
                                .when(
                                    channel == lapis_launcher_core::updates::UpdateChannel::Beta,
                                    |b| b.primary(),
                                )
                                .when(
                                    channel != lapis_launcher_core::updates::UpdateChannel::Beta,
                                    |b| b.outline(),
                                )
                                .label("Beta")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.update_info = None;
                                    this.update_checked = false;
                                    this.update_error = None;
                                    this.state.update(cx, |s, cx| {
                                        s.set_update_channel(
                                            lapis_launcher_core::updates::UpdateChannel::Beta,
                                            cx,
                                        );
                                    });
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("about-ch-pre")
                                .with_size(Size::XSmall)
                                .when(
                                    channel
                                        == lapis_launcher_core::updates::UpdateChannel::PreRelease,
                                    |b| b.primary(),
                                )
                                .when(
                                    channel
                                        != lapis_launcher_core::updates::UpdateChannel::PreRelease,
                                    |b| b.outline(),
                                )
                                .label("Pre-release")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.update_info = None;
                                    this.update_checked = false;
                                    this.update_error = None;
                                    this.state.update(cx, |s, cx| {
                                        s.set_update_channel(
                                            lapis_launcher_core::updates::UpdateChannel::PreRelease,
                                            cx,
                                        );
                                    });
                                    cx.notify();
                                })),
                        ),
                )
        })
        .when_some(
            view.update_info
                .clone()
                .or_else(|| view.state.read(cx).available_update.clone()),
            |c, info| {
                let url = info.html_url.clone();
                let install_info = info.clone();
                let installing = view.state.read(cx).installing_update;
                let has_installer = info.installer_url.is_some();
                let notes = info.notes.clone();
                c.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(theme.colors.primary.opacity(0.45))
                        .bg(theme.colors.primary.opacity(0.10))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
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
                                        .child(format!("Update available: v{}", info.version)),
                                )
                                .when(info.prerelease, |d| {
                                    d.child(status_pill("Beta", theme.colors.warning))
                                }),
                        )
                        .when_some(notes, |d, notes| {
                            d.child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(notes),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .when(has_installer, |r| {
                                    r.child(
                                        Button::new("about-install-update")
                                            .primary()
                                            .with_size(Size::XSmall)
                                            .loading(installing)
                                            .disabled(installing)
                                            .icon(Icon::new(LapisIcon::DownloadBolt))
                                            .label(if installing {
                                                "Downloading…"
                                            } else {
                                                "Update now"
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let info = install_info.clone();
                                                this.state.update(cx, |s, cx| {
                                                    s.install_update(info, cx);
                                                });
                                            })),
                                    )
                                })
                                .child(
                                    Button::new("about-open-release")
                                        .outline()
                                        .with_size(Size::XSmall)
                                        .icon(Icon::new(IconName::ExternalLink))
                                        .label("Open release page")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_external(url.clone(), cx)
                                        })),
                                ),
                        ),
                )
            },
        )
        .when(
            view.update_checked && view.update_info.is_none() && view.update_error.is_none(),
            |c| {
                c.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.success)
                        .child("You are on the latest release for your channel."),
                )
            },
        )
        .when_some(view.update_error.clone(), |c, err| {
            c.child(div().text_xs().text_color(theme.colors.warning).child(err))
        });

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(section_header(
            "About",
            "Application version, release channel, and beta-aware update check.",
            &theme,
        ))
        .child(brand_card)
}

impl SettingsView {
    fn open_data_dir(&mut self, dir: std::path::PathBuf, cx: &mut Context<Self>) {
        let (backend, state) = (self.state.read(cx).backend.clone(), self.state.clone());
        spawn_with_result(
            cx,
            async move { backend.open_dir(dir).await },
            move |res, cx| {
                if let Err(err) = res {
                    state.update(cx, |s, cx| s.push_toast(err.message, ToastTone::Error, cx));
                }
            },
        );
    }

    fn toggle_scripts(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let mut next = self.scripts_settings.clone().unwrap_or_default();
        next.enabled = enabled;
        self.scripts_settings = Some(next.clone());
        cx.notify();
        let (backend, state) = (self.state.read(cx).backend.clone(), self.state.clone());
        spawn_with_result(
            cx,
            async move { backend.set_scripts_settings(next).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(()) => s.push_toast(
                        if enabled {
                            "Global scripts enabled"
                        } else {
                            "Global scripts disabled"
                        },
                        ToastTone::Info,
                        cx,
                    ),
                    Err(err) => s.push_toast(err.message, ToastTone::Error, cx),
                });
            },
        );
    }

    fn set_emu_saves(&mut self, mode: EmulatorSaves, cx: &mut Context<Self>) {
        self.emulator_saves = mode;
        cx.notify();
        let (backend, state) = (self.state.read(cx).backend.clone(), self.state.clone());
        spawn_with_result(
            cx,
            async move { backend.set_emulator_saves_mode(mode).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(()) => s.push_toast("Emulator saves mode updated", ToastTone::Success, cx),
                    Err(err) => s.push_toast(err.message, ToastTone::Error, cx),
                });
            },
        );
    }

    fn rescan_storage(&mut self, cx: &mut Context<Self>) {
        self.busy_storage = true;
        cx.notify();
        let (backend, weak) = (self.state.read(cx).backend.clone(), cx.entity().downgrade());
        spawn_with_result(
            cx,
            async move { backend.storage_usage(true).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_storage = false;
                    if let Ok(u) = res {
                        this.storage = Some(u);
                    }
                    cx.notify();
                });
            },
        );
    }

    fn run_storage_cleanup(&mut self, kind: CleanupKind, cx: &mut Context<Self>) {
        let label = match kind {
            CleanupKind::Media => "media cache",
            CleanupKind::Snapshots => "old snapshots",
        };
        self.busy_storage = true;
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                let freed = match kind {
                    CleanupKind::Media => backend.clear_media_cache().await?,
                    CleanupKind::Snapshots => backend.prune_snapshots().await?,
                };
                Ok::<(u64, Option<StorageUsage>), EngineError>((
                    freed,
                    backend.storage_usage(false).await.ok(),
                ))
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_storage = false;
                    if let Ok((_, Some(u))) = &res {
                        this.storage = Some(*u);
                    }
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok((freed, _)) => s.push_toast(
                        format!("Freed {} of {label}", format_bytes(freed)),
                        ToastTone::Success,
                        cx,
                    ),
                    Err(err) => s.push_toast(err.message, ToastTone::Error, cx),
                });
            },
        );
    }

    fn run_remove_transfers(&mut self, cx: &mut Context<Self>) {
        self.busy_storage = true;
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                let count = backend.remove_finished_transfers().await?;
                Ok::<(u32, Option<StorageUsage>), EngineError>((
                    count,
                    backend.storage_usage(false).await.ok(),
                ))
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_storage = false;
                    if let Ok((_, Some(u))) = &res {
                        this.storage = Some(*u);
                    }
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok((count, _)) => {
                        s.refresh_transfers(cx);
                        s.push_toast(
                            format!("Removed {count} finished transfer(s)"),
                            ToastTone::Info,
                            cx,
                        );
                    }
                    Err(err) => s.push_toast(err.message, ToastTone::Error, cx),
                });
            },
        );
    }

    fn check_updates(&mut self, cx: &mut Context<Self>) {
        self.checking_update = true;
        self.update_error = None;
        cx.notify();
        let (channel, state, weak) = (
            self.state.read(cx).update_channel,
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move { lapis_launcher_core::updates::check_update_for_channel(channel).await },
            move |res, cx| {
                if let Ok(info) = &res {
                    let info = info.clone();
                    state.update(cx, |s, cx| {
                        s.available_update = info;
                        cx.notify();
                    });
                }
                let _ = weak.update(cx, |this, cx| {
                    this.checking_update = false;
                    this.update_checked = true;
                    match res {
                        Ok(info) => this.update_info = info,
                        Err(err) => this.update_error = Some(err.message),
                    }
                    cx.notify();
                });
            },
        );
    }

    fn open_external(&mut self, url: String, cx: &mut Context<Self>) {
        let (backend, state) = (self.state.read(cx).backend.clone(), self.state.clone());
        spawn_with_result(
            cx,
            async move { backend.open_external_url(url).await },
            move |res, cx| {
                if let Err(err) = res {
                    state.update(cx, |s, cx| s.push_toast(err.message, ToastTone::Error, cx));
                }
            },
        );
    }
}
