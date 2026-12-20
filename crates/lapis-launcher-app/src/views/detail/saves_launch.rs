//! Saves & Launch tab: snapshots, save nodes, path rules, launch actions, and Steam Emulator card.

use chrono::{DateTime, Utc};
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
};
use lapis_domain::GameEntity;

use crate::views::detail::{GameDetailView, detail_card, lucide_icon};
use crate::widgets::{LapisIcon, format_bytes, format_relative, status_pill};

pub fn render_saves_launch(
    view: &GameDetailView,
    game: &GameEntity,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let (card_bg, border, fg, muted) = (
        theme.colors.secondary,
        theme.colors.border,
        theme.colors.foreground,
        theme.colors.muted_foreground,
    );
    let (primary, success, warning) = (
        crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1),
        theme.colors.success,
        theme.colors.warning,
    );
    let now = Utc::now();

    let history_card = detail_card(card_bg, border)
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
                        .gap(px(8.0))
                        .child(
                            Icon::new(LapisIcon::MemoryCard)
                                .with_size(px(16.0))
                                .text_color(primary),
                        )
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
                                .child("Cloud Saves & Snapshots"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Button::new("sl-snapshot-btn")
                                .primary()
                                .small()
                                .icon(Icon::new(LapisIcon::CloudSave).with_size(px(13.0)))
                                .label("Take snapshot")
                                .on_click(cx.listener(|this, _, _, cx| this.take_snapshot(cx))),
                        )
                        .child(
                            Button::new("sl-media-dir-btn")
                                .outline()
                                .small()
                                .icon(lucide_icon("icons/folder-open.svg", 13.0).text_color(fg))
                                .label("Media Folder")
                                .on_click(cx.listener(|this, _, _, cx| this.open_media_folder(cx))),
                        )
                        .child(
                            Button::new("sl-emu-dir-btn")
                                .outline()
                                .small()
                                .icon(lucide_icon("icons/folder-open.svg", 13.0).text_color(fg))
                                .label("Emulator Save Dir")
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.open_emulator_save_dir(cx)),
                                ),
                        ),
                ),
        )
        .map(|p| {
            if view.save_history.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No local snapshots yet."),
                )
            } else {
                p.children(view.save_history.iter().enumerate().map(|(i, entry)| {
                    let save_id = entry.save_id.clone();
                    let label = entry
                        .label
                        .clone()
                        .or_else(|| entry.reason.clone())
                        .unwrap_or_else(|| entry.save_id.clone());
                    let detail = format!(
                        "{} · {} · {}",
                        entry.provider,
                        format_relative(entry.saved_at, now),
                        entry
                            .size_bytes
                            .map(format_bytes)
                            .unwrap_or_else(|| "—".to_string())
                    );
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .py(px(8.0))
                        .border_b_1()
                        .border_color(border.opacity(0.6))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div().text_sm().text_color(fg).truncate().child(label),
                                        )
                                        .when(entry.conflict, |r| {
                                            r.child(status_pill("Conflict", warning))
                                        }),
                                )
                                .child(div().text_xs().text_color(muted).child(detail)),
                        )
                        .child(
                            Button::new(("sl-restore", i))
                                .outline()
                                .small()
                                .icon(lucide_icon("icons/rotate-ccw.svg", 12.0).text_color(fg))
                                .label("Restore")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.restore_save(save_id.clone(), cx)
                                })),
                        )
                }))
            }
        });

    let nodes_card = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    Icon::new(LapisIcon::ServerNode)
                        .with_size(px(15.0))
                        .text_color(primary),
                )
                .child(
                    div()
                        .text_base()
                        .text_color(fg)
                        .child("Cross-device Save Nodes"),
                ),
        )
        .map(|p| {
            if view.save_nodes.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No synced save nodes reported."),
                )
            } else {
                p.children(view.save_nodes.iter().enumerate().map(|(i, node)| {
                    let save_id = node.save_id.clone();
                    let device = node
                        .device_name
                        .clone()
                        .unwrap_or_else(|| node.device_id.clone());
                    let title = node
                        .label
                        .clone()
                        .unwrap_or_else(|| format!("Node · {device}"));
                    let sub = format!(
                        "{device} · {} · {}",
                        format_relative(node.saved_at, now),
                        format_bytes(node.size_bytes)
                    );
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .py(px(8.0))
                        .border_b_1()
                        .border_color(border.opacity(0.6))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div().text_sm().text_color(fg).truncate().child(title),
                                        )
                                        .when(node.is_head, |r| {
                                            r.child(status_pill("Head", success))
                                        })
                                        .when(node.conflict, |r| {
                                            r.child(status_pill("Conflict", warning))
                                        }),
                                )
                                .child(div().text_xs().text_color(muted).child(sub)),
                        )
                        .child(if node.blobs_local {
                            status_pill("Local", success).into_any_element()
                        } else {
                            Button::new(("sl-download-node", i))
                                .primary()
                                .small()
                                .icon(
                                    lucide_icon("icons/download.svg", 12.0)
                                        .text_color(theme.colors.primary_foreground),
                                )
                                .label("Download")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.fetch_save_node(save_id.clone(), cx)
                                }))
                                .into_any_element()
                        })
                }))
            }
        });

    let rules_card = detail_card(card_bg, border)
        .child(div().text_base().text_color(fg).child("Save Path Rules"))
        .map(|p| {
            if game.save_paths.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No custom save path rules configured."),
                )
            } else {
                p.children(game.save_paths.iter().map(|rule| {
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .py(px(5.0))
                        .child(div().text_xs().text_color(fg).child(rule.path.clone()))
                        .child(div().text_xs().text_color(muted).child(if rule.recursive {
                            "Recursive"
                        } else {
                            "Top level"
                        }))
                }))
            }
        });

    let actions_card = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    Icon::new(LapisIcon::Gamepad)
                        .with_size(px(15.0))
                        .text_color(primary),
                )
                .child(div().text_base().text_color(fg).child("Launch Actions")),
        )
        .map(|p| {
            if game.actions.is_empty() {
                p.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No launch actions configured yet."),
                )
            } else {
                p.children(game.actions.iter().enumerate().map(|(i, action)| {
                    let id = if action.id.is_empty() {
                        action.name.clone()
                    } else {
                        action.id.clone()
                    };
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .py(px(8.0))
                        .border_b_1()
                        .border_color(border.opacity(0.6))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_sm()
                                                .text_color(fg)
                                                .child(action.name.clone()),
                                        )
                                        .when(action.is_primary, |r| {
                                            r.child(status_pill("Primary", primary))
                                        }),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .truncate()
                                        .child(action.executable.clone()),
                                ),
                        )
                        .child(
                            Button::new(("sl-play-action", i))
                                .outline()
                                .small()
                                .icon(lucide_icon("icons/play.svg", 12.0).text_color(fg))
                                .label("Play")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.launch_with_action(Some(id.clone()), cx)
                                })),
                        )
                }))
            }
        });

    let emu_card = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Icon::new(LapisIcon::EmulatorShield)
                                .with_size(px(16.0))
                                .text_color(primary),
                        )
                        .child(div().text_base().text_color(fg).child("Steam Emulator")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .when(view.emulator_status.is_some(), |r| {
                            r.child(
                                Button::new("sl-bind-emu")
                                    .outline()
                                    .small()
                                    .label("Bind Emulator")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_emu_dialog(window, cx)
                                    })),
                            )
                        })
                        .when(
                            view.emulator_status
                                .as_ref()
                                .and_then(|e| e.binding.as_ref())
                                .is_some(),
                            |r| {
                                r.child(
                                    Button::new("sl-clear-emu")
                                        .danger()
                                        .small()
                                        .label("Clear Binding")
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.clear_emulator(cx)),
                                        ),
                                )
                            },
                        ),
                ),
        )
        .map(|p| match view.emulator_status.as_ref() {
            Some(status) => match &status.binding {
                Some(binding) => p
                    .child(div().text_sm().text_color(fg).child(format!(
                        "Bound to {} (App ID: {})",
                        binding.extension_id,
                        binding.app_id.as_deref().unwrap_or("—")
                    )))
                    .children(
                        binding
                            .notes
                            .iter()
                            .map(|n| div().text_xs().text_color(muted).child(n.clone())),
                    ),
                None => p.child(
                    div().text_sm().text_color(muted).child(
                        status
                            .scan_error
                            .as_ref()
                            .map(|e| e.message.clone())
                            .unwrap_or_else(|| {
                                "No emulator binding active for this title.".to_string()
                            }),
                    ),
                ),
            },
            None => p.child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child("Loading emulator status…"),
            ),
        });

    let accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);
    let mut stack = div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w_full()
        .child(history_card)
        .child(nodes_card)
        .child(rules_card)
        .child(actions_card)
        .child(emu_card);

    if let Some(scan) = &view.host_scan {
        let inset = theme.colors.background;
        let mut host_card = detail_card(card_bg, border).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(lucide_icon("icons/cpu.svg", 15.0).text_color(accent))
                .child(
                    div()
                        .text_base()
                        .text_color(fg)
                        .child("Host Scan (Saves & Runtimes)"),
                ),
        );
        if !scan.redistributables.is_empty() {
            host_card = host_card.child(div().flex().flex_wrap().gap(px(6.0)).children(
                scan.redistributables.iter().map(|r| {
                    status_pill(
                        if r.present {
                            format!("{} ✓", r.name)
                        } else {
                            format!("Missing: {}", r.name)
                        },
                        if r.present { success } else { warning },
                    )
                }),
            ));
        }
        if !scan.discovered_saves.is_empty() {
            for (i, ds) in scan.discovered_saves.iter().enumerate() {
                let open_path = std::path::PathBuf::from(&ds.resolved_path);
                let meta = if ds.steam_id_dirs.len() > 1 {
                    format!(
                        "{} files · {} · {} SteamID folders detected",
                        ds.file_count,
                        format_bytes(ds.total_bytes),
                        ds.steam_id_dirs.len()
                    )
                } else {
                    format!("{} files · {}", ds.file_count, format_bytes(ds.total_bytes))
                };
                host_card = host_card.child(crate::views::detail::media_carousel::render_path_bar(
                    ("sl-host-save", i),
                    Some(&ds.rule_root),
                    &ds.resolved_path,
                    Some(&meta),
                    accent,
                    inset,
                    border,
                    fg,
                    muted,
                    move |this, cx| this.open_host_folder(open_path.clone(), cx),
                    cx,
                ));
            }
        }
        stack = stack.child(host_card);
    }

    if let Some(snap) = &view.snapshot {
        let install_dir = game.install_dir.clone();
        let inset = theme.colors.background;
        if !snap.save_rules.is_empty() {
            let mut ufs_card = detail_card(card_bg, border).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/cloud-save.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(fg)
                            .child("Steam Cloud Save Rules"),
                    ),
            );
            for (i, rule) in snap.save_rules.iter().enumerate() {
                let dir_open = install_dir.clone();
                ufs_card = ufs_card.child(crate::views::detail::media_carousel::render_path_bar(
                    ("sl-ufs", i),
                    Some(&rule.root),
                    &rule.path,
                    Some(&rule.pattern),
                    accent,
                    inset,
                    border,
                    fg,
                    muted,
                    move |this, cx| {
                        if let Some(p) = dir_open.clone() {
                            this.open_host_folder(p, cx);
                        }
                    },
                    cx,
                ));
            }
            stack = stack.child(ufs_card);
        }

        if !snap.launch.is_empty() {
            let mut launch_card = detail_card(card_bg, border).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/terminal.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(fg)
                            .child("Steam Launch Configurations"),
                    ),
            );
            for (i, l) in snap.launch.iter().enumerate() {
                let title = l.description.as_deref().unwrap_or(&l.executable);
                let cmd = match &l.arguments {
                    Some(a) if !a.is_empty() => format!("{} {a}", l.executable),
                    _ => l.executable.clone(),
                };
                launch_card = launch_card.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .p(px(10.0))
                        .rounded(px(8.0))
                        .bg(inset)
                        .border_1()
                        .border_color(border)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div().text_sm().text_color(fg).child(title.to_string()),
                                        )
                                        .when(i == 0, |r| r.child(status_pill("Primary", accent))),
                                )
                                .child(div().text_xs().text_color(muted).truncate().child(cmd)),
                        )
                        .child(crate::views::detail::media_carousel::os_icons_only(
                            l.os_list.as_deref(),
                            border,
                            card_bg,
                            fg,
                        )),
                );
            }
            stack = stack.child(launch_card);
        }

        if !snap.branches.is_empty() {
            let mut br_card = detail_card(card_bg, border).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/git-branch.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(fg)
                            .child(format!("Branches & Build IDs ({})", snap.branches.len())),
                    ),
            );
            for b in &snap.branches {
                let updated = b
                    .time_updated
                    .and_then(|s| DateTime::<Utc>::from_timestamp(s as i64, 0))
                    .map(|d| d.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "—".to_string());
                let build = b.build_id.clone().unwrap_or_else(|| "—".to_string());
                br_card = br_card.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .p(px(10.0))
                        .rounded(px(8.0))
                        .bg(inset)
                        .border_1()
                        .border_color(border)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(div().text_sm().text_color(fg).child(b.name.clone()))
                                .when(b.name == "public", |r| {
                                    r.child(status_pill("Active", success))
                                })
                                .when(b.pwd_required, |r| {
                                    r.child(
                                        lucide_icon("icons/lock.svg", 12.0)
                                            .text_color(theme.colors.warning),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(format!("{build} · {updated}")),
                        ),
                );
            }
            stack = stack.child(br_card);
        }

        if !snap.depots.is_empty() {
            let installed_ids: Vec<String> = game
                .probe
                .as_ref()
                .map(|p| p.detected_dlc_ids.clone())
                .unwrap_or_default();
            let mut dep_card = detail_card(card_bg, border).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/hard-drive.svg", 15.0).text_color(accent))
                    .child(
                        div()
                            .text_base()
                            .text_color(fg)
                            .child(format!("Depots ({})", snap.depots.len())),
                    ),
            );
            for d in snap.depots.iter().take(20) {
                let is_installed = installed_ids.iter().any(|id| id == &d.id);
                let size_str = d
                    .max_size
                    .map(format_bytes)
                    .unwrap_or_else(|| "—".to_string());
                dep_card = dep_card.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .p(px(10.0))
                        .rounded(px(8.0))
                        .bg(inset)
                        .border_1()
                        .border_color(border)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(fg)
                                        .child(format!("Depot {}", d.id)),
                                )
                                .when(is_installed, |r| r.child(status_pill("Installed", success)))
                                .when_some(d.dlc_app_id.clone(), |r, dlc| {
                                    r.child(status_pill(format!("DLC {dlc}"), accent))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(crate::views::detail::media_carousel::os_icons_only(
                                    d.os_list.as_deref(),
                                    border,
                                    card_bg,
                                    fg,
                                ))
                                .child(div().text_xs().text_color(muted).child(size_str)),
                        ),
                );
            }
            stack = stack.child(dep_card);
        }
    }

    stack
}
