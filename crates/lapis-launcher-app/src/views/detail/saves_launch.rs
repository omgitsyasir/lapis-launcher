//! Saves & Launch tab: merged Steam Cloud save rules & snapshots, launch configs, emulator, host scan, branches, depots.

use chrono::{DateTime, Utc};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, IconName, Sizable, WindowExt,
    button::{Button, ButtonVariant, ButtonVariants},
    list::ListItem,
    tree::{Tree, TreeItem},
};
use lapis_domain::GameEntity;

use crate::runtime::spawn_with_result;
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

    let inset = theme.colors.background;
    let install_dir = game.install_dir.clone();
    let steam_rules = view
        .snapshot
        .as_ref()
        .map(|s| s.save_rules.as_slice())
        .unwrap_or(&[]);

    // Merged card: Steam Cloud Save Rules (priority) + Snapshot actions & history.
    let mut cloud_card = detail_card(card_bg, border).child(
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
                    .child(lucide_icon("icons/cloud-save.svg", 16.0).text_color(primary))
                    .child(
                        div()
                            .text_base()
                            .text_color(fg)
                            .child("Steam Cloud Save Rules"),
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
    );

    if !steam_rules.is_empty() {
        for (i, rule) in steam_rules.iter().enumerate() {
            let dir_open = lapis_launcher_core::host_scan::resolve_ufs_path(
                &rule.root,
                &rule.path,
                install_dir.as_deref(),
            )
            .or_else(|| install_dir.clone());
            cloud_card = cloud_card.child(crate::views::detail::media_carousel::render_path_bar(
                ("sl-ufs", i),
                Some(&rule.root),
                &rule.path,
                Some(&rule.pattern),
                primary,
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
    } else if !game.save_paths.is_empty() {
        for rule in &game.save_paths {
            cloud_card = cloud_card.child(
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
                    .child(div().text_xs().text_color(fg).child(rule.path.clone()))
                    .child(div().text_xs().text_color(muted).child(if rule.recursive {
                        "Recursive"
                    } else {
                        "Top level"
                    })),
            );
        }
    } else {
        cloud_card = cloud_card.child(
            div()
                .text_sm()
                .text_color(muted)
                .child("No save path rules configured for this title yet."),
        );
    }

    // Collapsible snapshot history list inside the merged Steam Cloud Save Rules card.
    if view.save_history.is_empty() {
        cloud_card = cloud_card.child(
            div()
                .pt(px(6.0))
                .border_t_1()
                .border_color(border.opacity(0.6))
                .text_xs()
                .text_color(muted)
                .child("No snapshots recorded yet."),
        );
    } else {
        cloud_card = cloud_card
            .child(
                div()
                    .pt(px(6.0))
                    .border_t_1()
                    .border_color(border.opacity(0.6))
                    .text_xs()
                    .text_color(muted)
                    .child(format!(
                        "Snapshot history ({}) · click to inspect files",
                        view.save_history.len()
                    )),
            )
            .children(view.save_history.iter().enumerate().map(|(i, entry)| {
                let save_id = entry.save_id.clone();
                let toggle_id = entry.save_id.clone();
                let expanded = view.expanded_snapshots.contains(&entry.save_id);
                let label = entry
                    .label
                    .clone()
                    .or_else(|| entry.reason.clone())
                    .unwrap_or_else(|| entry.save_id.clone());
                let node = view.save_nodes.iter().find(|n| n.save_id == entry.save_id);
                let mut detail = format!(
                    "source: {} · {} · {}",
                    entry.provider,
                    format_relative(entry.saved_at, now),
                    entry
                        .size_bytes
                        .or_else(|| node.map(|n| n.size_bytes))
                        .map(format_bytes)
                        .unwrap_or_else(|| "—".to_string())
                );
                if let Some(node) = node {
                    if let Some(dev) = node.device_name.as_deref() {
                        detail.push_str(&format!(" · {dev}"));
                    }
                    if node.is_head {
                        detail.push_str(" · head");
                    }
                    if !node.blobs_local {
                        detail.push_str(" · remote only");
                    }
                }
                let dev_line = entry.device_id.clone();
                let parent_line = entry.parent_save_id.clone();
                let node_name = node.and_then(|n| n.device_name.clone());
                let node_saved_at =
                    node.map(|n| format!("{} UTC", n.saved_at.format("%Y-%m-%d %H:%M:%S")));
                let node_playtime = node
                    .and_then(|n| n.playtime_seconds)
                    .map(crate::widgets::format_playtime);
                let node_categories = if entry.categories.is_empty() {
                    "—".to_owned()
                } else {
                    entry
                        .categories
                        .iter()
                        .map(|c| format!("{c:?}").to_ascii_lowercase())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let node_blobs = node.map(|n| {
                    if n.blobs_local {
                        "Stored locally".to_owned()
                    } else {
                        "Remote only — download before restoring".to_owned()
                    }
                });
                let node_parents = node.map(|n| n.parents.join(", ")).filter(|p| !p.is_empty());
                let note_line = entry.note.clone();
                let reason_line = entry.reason.clone();
                let copy_id = entry.save_id.clone();
                let fetch_id = entry.save_id.clone();
                let can_fetch = node.is_some_and(|n| !n.blobs_local);
                div()
                    .flex()
                    .flex_col()
                    .border_b_1()
                    .border_color(border.opacity(0.5))
                    .child(
                        div()
                            .id(("sl-snap-row", i))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .py(px(7.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(inset.opacity(0.55)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.expanded_snapshots.remove(&toggle_id) {
                                    this.expanded_snapshots.insert(toggle_id.clone());
                                }
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .min_w_0()
                                    .child(div().text_xs().text_color(primary).child(if expanded {
                                        "▾"
                                    } else {
                                        "▸"
                                    }))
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
                                                            .truncate()
                                                            .child(label),
                                                    )
                                                    .when(entry.conflict, |r| {
                                                        r.child(status_pill("Conflict", warning))
                                                    }),
                                            )
                                            .child(div().text_xs().text_color(muted).child(detail)),
                                    ),
                            )
                            .child({
                                let id = save_id.clone();
                                Button::new(("sl-restore", i))
                                    .outline()
                                    .small()
                                    .icon(Icon::new(IconName::Undo).with_size(px(12.0)))
                                    .label("Restore")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.open_restore_confirm(id.clone(), window, cx);
                                    }))
                            }),
                    )
                    .when(expanded, |col| {
                        col.child(
                            div()
                                .ml(px(18.0))
                                .mb(px(8.0))
                                .p(px(10.0))
                                .rounded(px(7.0))
                                .bg(inset)
                                .border_1()
                                .border_color(border.opacity(0.75))
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .when_some(node_name, |t, name| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(fg)
                                            .child(format!("Device: {name}")),
                                    )
                                })
                                .when_some(dev_line, |t, dev| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format!("Device id: {dev}")),
                                    )
                                })
                                .when_some(node_saved_at, |t, at| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format!("Taken: {at}")),
                                    )
                                })
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!("Categories: {node_categories}")),
                                )
                                .when_some(note_line, |t, note| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format!("Note: {note}")),
                                    )
                                })
                                .when_some(reason_line, |t, reason| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format!("Reason: {reason}")),
                                    )
                                })
                                .when_some(node_playtime, |t, pt| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format!("Playtime at snapshot: {pt}")),
                                    )
                                })
                                .when_some(node_blobs, |t, blobs| {
                                    t.child(div().text_xs().text_color(muted).child(blobs))
                                })
                                .when_some(parent_line, |t, par| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .truncate()
                                            .child(format!("Parent: {par}")),
                                    )
                                })
                                .when_some(node_parents, |t, parents| {
                                    t.child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .truncate()
                                            .child(format!("Parents: {parents}")),
                                    )
                                })
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(6.0))
                                        .pt(px(4.0))
                                        .child(
                                            Button::new(("sl-copy-save-id", i))
                                                .outline()
                                                .xsmall()
                                                .label("Copy save ID")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    cx.write_to_clipboard(
                                                        gpui::ClipboardItem::new_string(
                                                            copy_id.clone(),
                                                        ),
                                                    );
                                                    this.state.update(cx, |s, cx| {
                                                        s.push_toast(
                                                            "Save ID copied to clipboard",
                                                            crate::state::ToastTone::Info,
                                                            cx,
                                                        );
                                                    });
                                                })),
                                        )
                                        .when(can_fetch, |r| {
                                            let id = fetch_id.clone();
                                            r.child(
                                                Button::new(("sl-fetch-save", i))
                                                    .outline()
                                                    .xsmall()
                                                    .label("Download snapshot")
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.fetch_save_node(id.clone(), cx);
                                                        },
                                                    )),
                                            )
                                        }),
                                )
                                .map(|t| {
                                    if view.save_tree_loading {
                                        t.child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child("Scanning save files…"),
                                        )
                                    } else if view.save_tree.read(cx).entry(0).is_none() {
                                        t.child(
                                            div().text_xs().text_color(muted).child(
                                                "No save files found at resolved host path.",
                                            ),
                                        )
                                    } else {
                                        let tree = view.save_tree.clone();
                                        t.child(
                                            div()
                                                .h(px(180.0))
                                                .w_full()
                                                .rounded(px(6.0))
                                                .border_1()
                                                .border_color(border.opacity(0.6))
                                                .child(Tree::new(
                                                    &tree,
                                                    move |_ix, entry, _, _, _| {
                                                        let is_dir = entry.is_folder();
                                                        ListItem::new(entry.item().id.clone())
                                                        .pl(px((entry.depth() as f32) * 12.0))
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .items_center()
                                                                .gap(px(6.0))
                                                                .text_xs()
                                                                .text_color(if is_dir {
                                                                    fg
                                                                } else {
                                                                    muted
                                                                })
                                                                .child(
                                                                    lucide_icon(
                                                                        if is_dir {
                                                                            "icons/folder.svg"
                                                                        } else {
                                                                            "icons/file-text.svg"
                                                                        },
                                                                        12.0,
                                                                    )
                                                                    .text_color(if is_dir {
                                                                        primary
                                                                    } else {
                                                                        muted
                                                                    }),
                                                                )
                                                                .child(entry.item().label.clone()),
                                                        )
                                                    },
                                                )),
                                        )
                                    }
                                }),
                        )
                    })
            }));
    }

    // Merged card: Steam Launch Configurations (priority), fallback to custom game.actions.
    let steam_launches = view
        .snapshot
        .as_ref()
        .map(|s| s.launch.as_slice())
        .unwrap_or(&[]);
    let ask_each_time = view
        .state
        .read(cx)
        .ask_launch_games
        .contains(&game.id.to_string());
    let active_primary_exe = game
        .actions
        .iter()
        .find(|a| a.is_primary)
        .or_else(|| game.actions.first())
        .map(|a| a.executable.clone());
    let gid_ask = game.id;
    let mut launch_card = detail_card(card_bg, border).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(lucide_icon("icons/terminal.svg", 15.0).text_color(primary))
                    .child(
                        div()
                            .text_base()
                            .text_color(fg)
                            .child("Steam Launch Configurations"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        Button::new("sl-edit-actions")
                            .outline()
                            .small()
                            .icon(lucide_icon("icons/settings.svg", 12.0).text_color(fg))
                            .label("Edit actions")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_actions_dialog(window, cx)
                            })),
                    )
                    .child(
                        Button::new("sl-ask-each-time")
                            .when(ask_each_time, |b| b.primary())
                            .when(!ask_each_time, |b| b.outline())
                            .small()
                            .label(if ask_each_time {
                                "Ask each time: On"
                            } else {
                                "Ask each time"
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state
                                    .update(cx, |s, cx| s.toggle_ask_launch(gid_ask, cx));
                            })),
                    ),
            ),
    );
    if !steam_launches.is_empty() {
        for (i, l) in steam_launches.iter().enumerate() {
            let title = l.description.as_deref().unwrap_or(&l.executable);
            let cmd = match &l.arguments {
                Some(a) if !a.is_empty() => format!("{} {a}", l.executable),
                _ => l.executable.clone(),
            };
            let is_primary = active_primary_exe
                .as_deref()
                .is_some_and(|exe| exe.eq_ignore_ascii_case(&l.executable))
                || (active_primary_exe.is_none() && i == 0);
            let set_label = title.to_string();
            let set_exe = l.executable.clone();
            let set_args = l.arguments.clone();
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
                    .border_color(if is_primary {
                        primary.opacity(0.45)
                    } else {
                        border
                    })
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
                                    .child(div().text_sm().text_color(fg).child(title.to_string()))
                                    .when(is_primary, |r| r.child(status_pill("Primary", primary))),
                            )
                            .child(div().text_xs().text_color(muted).truncate().child(cmd)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .when(!is_primary || active_primary_exe.is_none(), |r| {
                                r.child(
                                    Button::new(("sl-set-primary", i))
                                        .outline()
                                        .small()
                                        .label("Set Primary")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_primary_launch(
                                                set_label.clone(),
                                                set_exe.clone(),
                                                set_args.clone(),
                                                cx,
                                            );
                                        })),
                                )
                            })
                            .child(crate::views::detail::media_carousel::os_icons_only(
                                l.os_list.as_deref(),
                                border,
                                card_bg,
                                fg,
                            )),
                    ),
            );
        }
    }
    if !game.actions.is_empty() {
        launch_card = launch_card.children(game.actions.iter().enumerate().map(|(i, action)| {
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
                                .gap(px(8.0))
                                .child(div().text_sm().text_color(fg).child(action.name.clone()))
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
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.launch_with_action(Some(id.clone()), window, cx)
                        })),
                )
        }));
    }
    if game.actions.is_empty() && steam_launches.is_empty() {
        launch_card = launch_card.child(div().text_sm().text_color(muted).child(
            "No launch configurations available for this title. Use Edit actions to add one.",
        ));
    }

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
        .child(cloud_card)
        .child(super::save_tester::render_save_tester(
            view, game, accent, cx,
        ))
        .child(launch_card)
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
        let inset = theme.colors.background;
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

impl GameDetailView {
    /// Opens the gpui-kit alert dialog that confirms restoring a save snapshot.
    fn open_restore_confirm(
        &mut self,
        save_id: String,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let weak = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak = weak.clone();
            let id = save_id.clone();
            alert
                .title("Restore save snapshot?")
                .description(
                    "This replaces your current local save files with the selected cloud snapshot.",
                )
                .show_cancel(true)
                .ok_text("Restore")
                .ok_variant(ButtonVariant::Danger)
                .cancel_text("Cancel")
                .on_ok(move |_, _, cx| {
                    let id = id.clone();
                    let _ = weak.update(cx, |this, cx| this.restore_save(id, cx));
                    true
                })
        });
    }

    /// Rebuilds the saved-file browser tree from the latest host scan, walking directories on
    /// the blocking pool so `read_dir` never runs on the UI thread.
    pub(super) fn rebuild_save_tree(&mut self, cx: &mut Context<Self>) {
        let roots: Vec<std::path::PathBuf> = self
            .host_scan
            .as_ref()
            .map(|h| {
                h.discovered_saves
                    .iter()
                    .map(|d| std::path::PathBuf::from(&d.resolved_path))
                    .collect()
            })
            .unwrap_or_default();
        self.save_tree_gen = self.save_tree_gen.wrapping_add(1);
        let generation = self.save_tree_gen;
        self.save_tree_loading = !roots.is_empty();
        self.save_tree
            .update(cx, |tree, cx| tree.set_items(Vec::new(), cx));
        cx.notify();
        if roots.is_empty() {
            return;
        }
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move {
                tokio::task::spawn_blocking(move || scan_save_tree(&roots))
                    .await
                    .unwrap_or_default()
            },
            move |entries, cx| {
                entity.update(cx, |this, cx| {
                    if this.save_tree_gen != generation {
                        return;
                    }
                    this.save_tree_loading = false;
                    let items = to_tree_items(entries);
                    this.save_tree
                        .update(cx, |tree, cx| tree.set_items(items, cx));
                    cx.notify();
                });
            },
        );
    }
}

/// Plain, `Send` directory snapshot produced on the blocking pool before building `TreeItem`s.
enum SaveTreeEntry {
    Dir {
        name: String,
        children: Vec<SaveTreeEntry>,
    },
    File {
        name: String,
        size: u64,
    },
}

fn scan_save_tree(roots: &[std::path::PathBuf]) -> Vec<SaveTreeEntry> {
    const MAX_ENTRIES: usize = 80;
    const MAX_DEPTH: usize = 4;

    fn walk(
        dir: &std::path::Path,
        depth: usize,
        remaining: &mut usize,
        out: &mut Vec<SaveTreeEntry>,
    ) {
        if depth > MAX_DEPTH || *remaining == 0 {
            return;
        }
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<(bool, String, std::path::PathBuf, u64)> = read
            .filter_map(|e| e.ok())
            .map(|e| {
                let p = e.path();
                let meta = e.metadata().ok();
                let is_dir = meta.as_ref().is_some_and(|m| m.is_dir());
                let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let name = e.file_name().to_string_lossy().into_owned();
                (is_dir, name, p, size)
            })
            .collect();
        entries.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase()))
        });
        for (is_dir, name, path, size) in entries {
            if *remaining == 0 {
                return;
            }
            *remaining -= 1;
            if is_dir {
                let mut children = Vec::new();
                walk(&path, depth + 1, remaining, &mut children);
                out.push(SaveTreeEntry::Dir { name, children });
            } else {
                out.push(SaveTreeEntry::File { name, size });
            }
        }
    }

    let mut out = Vec::new();
    let mut remaining = MAX_ENTRIES;
    for root in roots {
        if root.is_dir() && remaining > 0 {
            remaining -= 1;
            let name = root
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| root.to_string_lossy().into_owned());
            let mut children = Vec::new();
            walk(root, 1, &mut remaining, &mut children);
            out.push(SaveTreeEntry::Dir { name, children });
        }
    }
    out
}

fn to_tree_items(entries: Vec<SaveTreeEntry>) -> Vec<TreeItem> {
    fn convert(entries: Vec<SaveTreeEntry>, counter: &mut usize) -> Vec<TreeItem> {
        entries
            .into_iter()
            .map(|entry| {
                let id = format!("save-tree-{}", *counter);
                *counter += 1;
                match entry {
                    SaveTreeEntry::Dir { name, children } => TreeItem::new(id, format!("{name}/"))
                        .folder(true)
                        .expanded(true)
                        .children(convert(children, counter)),
                    SaveTreeEntry::File { name, size } => {
                        TreeItem::new(id, format!("{name} ({})", format_bytes(size)))
                    }
                }
            })
            .collect()
    }
    let mut counter = 0usize;
    convert(entries, &mut counter)
}
