//! Executable processor card with diagnostics: tool path, last run record, output and cache
//! folder, plus the existing run-now and clear-cache actions.

use std::path::PathBuf;

use gpui::{
    AnyElement, Context, Div, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Sizable,
    button::{Button, ButtonVariants},
};
use lapis_domain::{GameEntity, ProcessorStatus};

use super::{GameDetailView, detail_card, lucide_icon};
use crate::state::{Route, SettingsSection};
use crate::widgets::format_relative;

fn info_row(label: &'static str, value: String, fg: Hsla, muted: Hsla) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex_shrink_0()
                .w(px(110.0))
                .text_xs()
                .text_color(muted)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(fg)
                .child(value),
        )
}

/// Renders the per-game Executable Processor card (Steamless-style patcher selection) with
/// diagnostics for the tool, the last run record, and the cache folder.
pub fn render_processor_card(
    view: &GameDetailView,
    game: &GameEntity,
    accent: Hsla,
    cx: &mut Context<GameDetailView>,
) -> Div {
    let theme = cx.theme().clone();
    let (fg, muted, border, inset) = (
        theme.colors.foreground,
        theme.colors.muted_foreground,
        theme.colors.border,
        theme.colors.background,
    );
    let proc_state = game.processor.status;
    let (status_label, status_color) = match proc_state {
        ProcessorStatus::Applied => ("Applied", theme.colors.success),
        ProcessorStatus::NotNeeded => ("No changes needed", theme.colors.info),
        ProcessorStatus::Failed => ("Failed", theme.colors.danger),
        ProcessorStatus::Pending => ("Pending", theme.colors.warning),
        ProcessorStatus::Off => ("Off", muted),
    };
    let tools = view
        .processor_settings
        .as_ref()
        .map(|p| p.tools.clone())
        .unwrap_or_default();
    let mut card = detail_card(theme.colors.secondary, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(lucide_icon("icons/mod-chip.svg", 15.0).text_color(accent))
                        .child(div().text_base().text_color(fg).child("Executable Processor")),
                )
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(status_color.opacity(0.45))
                        .bg(status_color.opacity(0.12))
                        .text_xs()
                        .text_color(status_color)
                        .child(status_label),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child("Run a configured patcher (for example Steamless) on a copy of the primary game executable before launch."),
        );

    if tools.is_empty() {
        let nav = view.state.clone();
        return card.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(fg)
                        .child("No processor tools configured yet."),
                )
                .child(
                    Button::new("ov-proc-configure")
                        .outline()
                        .small()
                        .icon(lucide_icon("icons/settings.svg", 12.0).text_color(fg))
                        .label("Configure tools")
                        .on_click(move |_, _, cx| {
                            nav.update(cx, |s, cx| {
                                s.navigate(Route::Settings(SettingsSection::Processors), cx)
                            });
                        }),
                ),
        );
    }

    let selected_id = if game.processor.enabled {
        game.processor.tool_id.clone()
    } else {
        None
    };
    let mut chips = div().flex().items_center().flex_wrap().gap(px(6.0));
    chips = chips.child(
        div()
            .id("ov-proc-off")
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(7.0))
            .border_1()
            .border_color(if selected_id.is_none() {
                accent.opacity(0.7)
            } else {
                border
            })
            .bg(if selected_id.is_none() {
                accent.opacity(0.16)
            } else {
                theme.colors.muted
            })
            .text_xs()
            .text_color(if selected_id.is_none() { accent } else { muted })
            .cursor_pointer()
            .child("Off")
            .on_click(cx.listener(|this, _, _, cx| this.set_game_processor(None, cx))),
    );
    for (idx, tool) in tools.iter().enumerate() {
        let active = selected_id.as_deref() == Some(tool.id.as_str());
        let tool_id = tool.id.clone();
        chips = chips.child(
            div()
                .id(("ov-proc-tool", idx))
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(if active { accent.opacity(0.7) } else { border })
                .bg(if active {
                    accent.opacity(0.16)
                } else {
                    theme.colors.muted
                })
                .text_xs()
                .text_color(if active { accent } else { muted })
                .cursor_pointer()
                .child(tool.name.clone())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_game_processor(Some(tool_id.clone()), cx)
                })),
        );
    }
    card = card.child(chips);

    if let Some(tool_id) = selected_id {
        let steamless_flags = tools
            .iter()
            .find(|t| t.id == tool_id)
            .filter(|t| crate::processor_presets::is_steamless_tool(t))
            .map(crate::processor_presets::flags_of_tool);
        let exe = lapis_domain::default_processor_exe(game).unwrap_or_else(|| {
            "primary executable (set a launch action to choose another)".to_string()
        });
        let tool = tools.iter().find(|t| t.id == tool_id);
        let record = game.processor.current_record();
        let mut diag = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .p(px(10.0))
            .rounded(px(8.0))
            .bg(inset)
            .border_1()
            .border_color(border)
            .child(div().text_xs().text_color(accent).child("Diagnostics"))
            .child(info_row("Target exe", exe, fg, muted));
        if let Some(tool) = tool {
            diag = diag
                .child(info_row(
                    "Tool",
                    format!("{} · id {}", tool.name, tool.id),
                    fg,
                    muted,
                ))
                .child(info_row("Tool path", tool.path.clone(), fg, muted))
                .child(info_row(
                    "Arguments",
                    if tool.args.is_empty() {
                        "(none)".to_owned()
                    } else {
                        tool.args.clone()
                    },
                    fg,
                    muted,
                ))
                .child(info_row(
                    "Output pattern",
                    format!("{} · timeout {} s", tool.output_pattern, tool.timeout_sec),
                    fg,
                    muted,
                ));
        } else {
            diag = diag.child(info_row(
                "Tool",
                format!("{tool_id} (not in current processor settings)"),
                theme.colors.warning,
                muted,
            ));
        }
        let mut cache_path: Option<PathBuf> = None;
        match record {
            Some(record) => {
                let short_sha: String = record.source_sha256.chars().take(12).collect();
                let msg = record
                    .message
                    .clone()
                    .filter(|m| !m.trim().is_empty())
                    .unwrap_or_else(|| "—".to_owned());
                diag = diag
                    .child(info_row(
                        "Last run",
                        format!(
                            "{} UTC ({}) · {:?}",
                            record.ran_at.format("%Y-%m-%d %H:%M"),
                            format_relative(record.ran_at, chrono::Utc::now()),
                            record.status
                        ),
                        fg,
                        muted,
                    ))
                    .child(info_row("Message", msg, fg, muted))
                    .child(info_row(
                        "Source SHA",
                        format!("{short_sha}… (tool {})", record.tool_id),
                        fg,
                        muted,
                    ))
                    .child(info_row(
                        "Output file",
                        record
                            .output_path
                            .as_ref()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "—".to_owned()),
                        fg,
                        muted,
                    ));
                if let Some(data_dir) = view.state.read(cx).backend.data_dir() {
                    let folder = data_dir
                        .join("exe-cache")
                        .join(&record.source_sha256)
                        .join(&record.tool_id);
                    let exists = folder.is_dir();
                    diag = diag.child(info_row(
                        "Cache folder",
                        format!(
                            "{} · {}",
                            folder.to_string_lossy(),
                            if exists { "present" } else { "missing" }
                        ),
                        fg,
                        muted,
                    ));
                    if exists {
                        cache_path = Some(folder);
                    }
                }
            }
            None => {
                diag = diag.child(info_row(
                    "Last run",
                    "No run recorded yet — run now or launch the game to apply.".to_owned(),
                    fg,
                    muted,
                ));
            }
        }
        card = card.child(diag);
        if let Some(current) = steamless_flags {
            let mut flag_row = div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Steamless flags for this game (selects or creates the matching preset tool and re-targets the game)"),
                );
            let mut flag_chips = div().flex().items_center().flex_wrap().gap(px(6.0));
            for (flag_idx, flag) in crate::processor_presets::SteamlessFlag::ALL
                .into_iter()
                .enumerate()
            {
                let active = flag.is_set(&current);
                let mut next = current;
                flag.set(&mut next, !active);
                flag_chips = flag_chips.child(
                    div()
                        .id(("ov-proc-flag", flag_idx))
                        .px(px(9.0))
                        .py(px(4.0))
                        .rounded(px(7.0))
                        .border_1()
                        .border_color(if active { accent.opacity(0.7) } else { border })
                        .bg(if active {
                            accent.opacity(0.16)
                        } else {
                            theme.colors.muted
                        })
                        .text_xs()
                        .text_color(if active { accent } else { muted })
                        .cursor_pointer()
                        .child(flag.label())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_game_processor_flags(next, cx)
                        })),
                );
            }
            flag_row = flag_row.child(flag_chips);
            card = card.child(flag_row);
        }
        let open_cache: Option<AnyElement> = cache_path.map(|path| {
            Button::new("ov-proc-open-cache")
                .outline()
                .small()
                .icon(lucide_icon("icons/folder-open.svg", 12.0).text_color(fg))
                .label("Open cache folder")
                .on_click(
                    cx.listener(move |this, _, _, cx| this.open_host_folder(path.clone(), cx)),
                )
                .into_any_element()
        });
        card = card.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("ov-proc-run")
                        .primary()
                        .small()
                        .icon(
                            lucide_icon("icons/play.svg", 12.0)
                                .text_color(theme.colors.primary_foreground),
                        )
                        .label("Run now")
                        .on_click(cx.listener(|this, _, _, cx| this.rerun_processor(cx))),
                )
                .when(record.is_some(), |row| {
                    row.child(
                        Button::new("ov-proc-clear")
                            .outline()
                            .small()
                            .label("Clear cache")
                            .on_click(cx.listener(|this, _, _, cx| this.clear_processor_cache(cx))),
                    )
                    .when_some(open_cache, |r, el| r.child(el))
                }),
        );
    }
    card
}
