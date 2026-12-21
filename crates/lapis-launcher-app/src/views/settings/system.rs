//! General & Play, Library & Saves, Storage, and About settings sections.

use chrono::Utc;
use gpui::{Context, Div, Hsla, ParentElement, Styled, div, prelude::FluentBuilder, px, relative};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    collapsible::Collapsible,
    link::Link,
    scroll::ScrollableElement,
    switch::Switch,
};
use lapis_domain::EmulatorSaves;
use lapis_engine::{EngineError, StorageUsage};

use super::{SettingsView, card_title, divided_row, section_header, setting_row, settings_card};
use crate::runtime::spawn_with_result;
use crate::state::{Route, ToastTone};
use crate::widgets::{LapisIcon, brand_gem, format_bytes, format_relative, lucide, status_pill};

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

    let start_with_os = st.start_with_os;
    let verbose_logs = st.verbose_logs;
    let nav_state = view.state.clone();
    let proc_desc = if proc_count == 0 {
        "No executable processor tools configured yet. Add Steamless or another patcher as a tool."
            .to_owned()
    } else {
        format!(
            "{proc_count} processor tool(s) configured. Enable them per game from the game's Overview tab."
        )
    };
    let hooks_card = settings_card(&theme)
        .child(setting_row(
            "Start with Windows",
            Some("Automatically start Lapis Launcher when you sign in to Windows."),
            Switch::new("gen-startup-switch")
                .checked(start_with_os)
                .on_change(cx.listener(|this, &next, _, cx| {
                    this.state.update(cx, |s, cx| s.set_start_with_os(next, cx));
                })),
            &theme,
        ))
        .child(divided_row(
            &theme,
            setting_row(
                "Verbose Debug Logs",
                Some("Include remote IDs, datasets, game counts, and sync start events in the Activity Logs tab."),
                Switch::new("gen-verbose-logs-switch")
                    .checked(verbose_logs)
                    .on_change(cx.listener(|this, &next, _, cx| {
                        this.state.update(cx, |s, cx| s.set_verbose_logs(next, cx));
                    })),
                &theme,
            ),
        ))
        .child(divided_row(
            &theme,
            setting_row(
                "Global Launch Scripts",
                Some("Run configured pre-launch and post-exit hooks around game sessions."),
                Switch::new("gen-scripts-switch")
                    .checked(scripts_enabled)
                    .on_change(cx.listener(|this, &next, _, cx| this.toggle_scripts(next, cx))),
                &theme,
            ),
        ))
        .child(divided_row(
            &theme,
            setting_row(
                "Executable Processors",
                Some(proc_desc.as_str()),
                Button::new("gen-open-extensions")
                    .outline()
                    .with_size(Size::Small)
                    .icon(Icon::new(LapisIcon::ModChip))
                    .label("Manage tools")
                    .on_click(move |_, _, cx| {
                        nav_state.update(cx, |s, cx| {
                            s.navigate(
                                Route::Settings(crate::state::SettingsSection::Processors),
                                cx,
                            )
                        });
                    }),
                &theme,
            ),
        ));

    let close_to_tray = st.close_to_tray;
    let kiosk = st.kiosk_mode;
    let auto_check = st.auto_check_updates;
    let startup_verified = st.startup_verified;
    let (startup_label, startup_tone) =
        crate::startup::startup_status_label(startup_verified, start_with_os);
    let startup_color = match startup_tone {
        "ok" => theme.colors.success,
        "warn" => theme.colors.warning,
        _ => theme.colors.muted_foreground,
    };
    let startup_card = settings_card(&theme)
        .child(setting_row(
            "Start with Windows",
            Some("Registers the launcher in HKCU Run and verifies the write with a registry read-back. Linux: use XDG autostart with --kiosk."),
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(status_pill(startup_label, startup_color))
                .child(
                    Switch::new("gen-startup-switch")
                        .checked(start_with_os)
                        .on_change(cx.listener(|this, &next, _, cx| {
                            this.state.update(cx, |s, cx| s.set_start_with_os(next, cx));
                        })),
                ),
            &theme,
        ))
        .child(divided_row(
            &theme,
            setting_row(
                "Close to Background",
                Some("Intercepts the window close button and minimizes to the taskbar instead of quitting. No tray icon is available without unsafe Win32/native tray code; restore from the taskbar."),
                Switch::new("gen-close-to-tray-switch")
                    .checked(close_to_tray)
                    .on_change(cx.listener(|this, &next, _, cx| {
                        this.state.update(cx, |s, cx| s.set_close_to_tray(next, cx));
                    })),
                &theme,
            ),
        ))
        .child(divided_row(
            &theme,
            setting_row(
                "Kiosk / Steam Deck Mode",
                Some("Hides the sidebar and top bar for a fullscreen-ish compact layout (also `--kiosk` or F11). Keyboard/gamepad nav: arrows, Enter, Space, Esc, Alt+1 Home, Alt+2 Library."),
                Switch::new("gen-kiosk-switch")
                    .checked(kiosk)
                    .on_change(cx.listener(|this, &next, _, cx| {
                        this.state.update(cx, |s, cx| s.set_kiosk_mode(next, cx));
                    })),
                &theme,
            ),
        ))
        .child(divided_row(
            &theme,
            setting_row(
                "Periodic Update Checks",
                Some("Checks GitHub Releases every 6 hours in the background and shows a topbar badge / changelog modal when a newer build is available."),
                Switch::new("gen-auto-update-switch")
                    .checked(auto_check)
                    .on_change(cx.listener(|this, &next, _, cx| {
                        this.state.update(cx, |s, cx| s.set_auto_check_updates(next, cx));
                    })),
                &theme,
            ),
        ));

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(section_header(
            "General & Play",
            "Manage engine connectivity, data folders, launch hooks, and background behavior.",
            &theme,
        ))
        .child(engine_card)
        .child(hooks_card)
        .child(startup_card)
        .child(super::power_cards::render_backup_card(view, cx))
        .child(super::power_cards::render_api_card(view, cx))
        .child(super::power_cards::render_diagnostics_card(view, cx))
        .child(super::scripts::render_global_scripts(view, cx))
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
        .child(super::power_cards::render_app_storage_card(view, cx))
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
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(
                                            Link::new("about-github-link")
                                                .text_xs()
                                                .child("GitHub repository")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.open_external(
                                                        "https://github.com/omgitsyasir/lapis-launcher"
                                                            .into(),
                                                        cx,
                                                    )
                                                })),
                                        )
                                        .child(
                                            Link::new("about-issues-link")
                                                .text_xs()
                                                .child("Report an issue")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.open_external(
                                                        "https://github.com/omgitsyasir/lapis-launcher/issues"
                                                            .into(),
                                                        cx,
                                                    )
                                                })),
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
                            Button::new("about-export-diagnostics")
                                .outline()
                                .with_size(Size::Small)
                                .label("Export diagnostics")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.update(cx, |s, cx| s.export_diagnostics(cx));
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
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(status_pill(
                    if view.state.read(cx).backend.is_mock() {
                        "Mock backend"
                    } else if crate::prefs::is_portable() {
                        "Portable mode"
                    } else {
                        "Installed mode"
                    },
                    if crate::prefs::is_portable() {
                        theme.colors.success
                    } else {
                        theme.colors.muted_foreground
                    },
                ))
                .child(status_pill(
                    format!("Last update check: {}", view.state.read(cx).last_update_check_label()),
                    theme.colors.muted_foreground,
                ))
                .when_some(
                    view.state.read(cx).snoozed_update_version.clone(),
                    |row, version| {
                        row.child(status_pill(
                            format!("Update v{version} snoozed"),
                            theme.colors.warning,
                        ))
                    },
                ),
        )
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
                let installing = view.state.read(cx).installing_update;
                let has_installer = info.installer_url.is_some();
                let notes = info.notes.clone();
                let staged = view.state.read(cx).staged_update.clone();
                let has_rollback = view.state.read(cx).has_rollback_installer();
                let checksum = info.checksum.clone();
                let checksum_source = info.checksum_source.clone();
                let install_error = view.state.read(cx).update_install_error.clone();
                let has_checksum = checksum.is_some();
                let advanced = view.state.read(cx).update_advanced_open;
                let staged_matches = staged
                    .as_ref()
                    .is_some_and(|s| s.version == info.version && s.path.is_file());
                let update_now_info = info.clone();
                let redo_info = info.clone();
                let primary_label = if installing {
                    "Updating…".to_owned()
                } else if staged_matches {
                    format!("Install v{}", info.version)
                } else {
                    format!("Update to v{}", info.version)
                };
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
                                    let label = if info.version.contains("-pre.")
                                        || info.version.contains("-rc.")
                                    {
                                        "Pre-release"
                                    } else {
                                        "Beta"
                                    };
                                    d.child(status_pill(label, theme.colors.warning))
                                }),
                        )
                        .when_some(notes, |d, notes| {
                            d.child(
                                div()
                                    .text_xs()
                                    .max_h(px(160.0))
                                    .overflow_y_scrollbar()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(plain_notes(&notes)),
                            )
                        })
                        .child(
                            div()
                                .p(px(8.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(if has_checksum {
                                    theme.colors.success.opacity(0.45)
                                } else {
                                    theme.colors.warning.opacity(0.45)
                                })
                                .text_xs()
                                .text_color(if has_checksum {
                                    theme.colors.success
                                } else {
                                    theme.colors.warning
                                })
                                .whitespace_normal()
                                .child(match (&checksum, &checksum_source) {
                                    (Some(hash), source) => format!(
                                        "Checksum verification: SHA-256 {}{}",
                                        short_hash(hash),
                                        source
                                            .as_ref()
                                            .map(|s| format!(" · {}", s))
                                            .unwrap_or_default()
                                    ),
                                    (None, _) => "Checksum verification unavailable: no published SHA-256 for this installer. Automatic download/install is disabled (fail-safe) - open the release page to download manually.".to_owned(),
                                }),
                        )
                        .when_some(staged.clone(), |d, staged| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .text_xs()
                                    .text_color(theme.colors.primary)
                                    .child(format!(
                                        "Verified installer staged: v{} · {} · SHA-256 {}{}",
                                        staged.version,
                                        format_bytes(staged.size_bytes),
                                        short_hash(&staged.sha256),
                                        if staged.path.is_file() { "" } else { " (file missing)" }
                                    ))
                                    .child(
                                        div()
                                            .text_color(theme.colors.muted_foreground)
                                            .child(staged.path.display().to_string()),
                                    ),
                            )
                        })
                        .when_some(install_error, |d, err| {
                            d.child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.danger)
                                    .whitespace_normal()
                                    .child(err),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    Button::new("about-update-now")
                                        .primary()
                                        .with_size(Size::Small)
                                        .loading(installing)
                                        .disabled(installing || !has_installer || !has_checksum)
                                        .icon(Icon::new(LapisIcon::DownloadBolt))
                                        .label(primary_label)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let info = update_now_info.clone();
                                            this.state.update(cx, |s, cx| {
                                                s.update_now(info, cx);
                                            });
                                        })),
                                )
                                .child(
                                    Button::new("about-update-advanced-toggle")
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
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.update(cx, |s, cx| {
                                                s.toggle_update_advanced(cx)
                                            });
                                        })),
                                ),
                        )
                        .child(
                            Collapsible::new()
                                .open(advanced)
                                .motion_id("about-update-advanced")
                                .content(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(8.0))
                                        .when(has_installer, |r| {
                                            r.child(
                                                Button::new("about-install-update")
                                                    .outline()
                                                    .with_size(Size::XSmall)
                                                    .disabled(installing || !has_checksum)
                                                    .label("Re-download & verify")
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        let info = redo_info.clone();
                                                        this.state.update(cx, |s, cx| {
                                                            s.stage_update(info, cx);
                                                        });
                                                    })),
                                            )
                                        })
                                        .when(staged.is_some(), |r| {
                                            r.child(
                                                Button::new("about-install-staged")
                                                    .outline()
                                                    .with_size(Size::XSmall)
                                                    .disabled(installing)
                                                    .label("Install verified installer")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.state.update(cx, |s, cx| {
                                                            s.install_staged_update(cx);
                                                        });
                                                    })),
                                            )
                                        })
                                        .when(has_rollback, |r| {
                                            r.child(
                                                Button::new("about-rollback-update")
                                                    .outline()
                                                    .with_size(Size::XSmall)
                                                    .disabled(installing)
                                                    .label("Rollback previous installer")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.state.update(cx, |s, cx| {
                                                            s.rollback_update(cx);
                                                        });
                                                    })),
                                            )
                                        })
                                        .child(
                                            Button::new("about-open-update-modal")
                                                .outline()
                                                .with_size(Size::XSmall)
                                                .label("Changelog modal")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.state.update(cx, |s, cx| {
                                                        s.open_update_modal(cx)
                                                    });
                                                })),
                                        )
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
        let previous = self.scripts_settings.clone();
        let mut next = previous.clone().unwrap_or_default();
        next.enabled = enabled;
        self.scripts_settings = Some(next.clone());
        cx.notify();
        let (backend, state) = (self.state.read(cx).backend.clone(), self.state.clone());
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.set_scripts_settings(next).await },
            move |res, cx| {
                if res.is_err() {
                    let _ = weak.update(cx, |this, cx| {
                        this.scripts_settings = previous;
                        cx.notify();
                    });
                }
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
        let previous = self.emulator_saves;
        self.emulator_saves = mode;
        cx.notify();
        let (backend, state) = (self.state.read(cx).backend.clone(), self.state.clone());
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.set_emulator_saves_mode(mode).await },
            move |res, cx| {
                if res.is_err() {
                    let _ = weak.update(cx, |this, cx| {
                        this.emulator_saves = previous;
                        cx.notify();
                    });
                }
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

/// Truncates a SHA-256 hash for compact display.
fn short_hash(raw: &str) -> String {
    if raw.len() > 16 {
        format!("{}…{}", &raw[..8], &raw[raw.len() - 8..])
    } else {
        raw.to_owned()
    }
}

/// Renders release notes from GitHub Markdown as readable plain text (no raw `**`).
fn plain_notes(notes: &str) -> String {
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
                format!("\u{2022} {rest}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
