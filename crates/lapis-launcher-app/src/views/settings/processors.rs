//! Executable Processor tool management: add/remove command-line patchers such as Steamless.

use gpui::{Context, Div, Entity, ParentElement, Styled, Window, div, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    theme::Theme,
};
use lapis_domain::{ProcessorSettings, ProcessorTool};

use super::{SettingsView, card_title, section_header, settings_card};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{LapisIcon, status_pill};

/// Renders the Executable Processors settings section.
pub(super) fn render_processors(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let tools = view
        .processor_settings
        .as_ref()
        .map(|p| p.tools.clone())
        .unwrap_or_default();

    let mut list_card = settings_card(&theme).child(card_title(
        "Configured Processor Tools",
        Some("Lapis ships no tools. Add Steamless or another patcher, then enable it per game (Game Detail → Overview → Executable Processor)."),
        &theme,
    ));
    if tools.is_empty() {
        list_card = list_card.child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child("No tools configured yet. Add one below."),
        );
    } else {
        for (idx, tool) in tools.iter().enumerate() {
            let id = tool.id.clone();
            list_card = list_card.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.muted)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .min_w_0()
                            .flex_1()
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
                                            .child(tool.name.clone()),
                                    )
                                    .child(status_pill(tool.id.clone(), theme.colors.info)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .truncate()
                                    .child(tool.path.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(format!(
                                        "args: {}  •  output: {}  •  timeout: {}s",
                                        if tool.args.is_empty() {
                                            "(none)"
                                        } else {
                                            &tool.args
                                        },
                                        if tool.output_pattern.is_empty() {
                                            "{exeName}"
                                        } else {
                                            &tool.output_pattern
                                        },
                                        tool.timeout_sec
                                    )),
                            ),
                    )
                    .child(
                        Button::new(("processor-remove", idx))
                            .danger()
                            .outline()
                            .with_size(Size::Small)
                            .disabled(view.busy_processor)
                            .label("Remove")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_processor_tool(id.clone(), cx)
                            })),
                    ),
            );
        }
    }

    let add_card = settings_card(&theme)
        .child(card_title(
            "Add Processor Tool",
            Some("Placeholders: {input} (work copy of the exe), {output} (where the result goes), {dir} (work folder), {exeName}. Output pattern is relative to the work folder."),
            &theme,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(12.0))
                .child(field(&theme, "ID", &view.proc_id_input, 180.0))
                .child(field(&theme, "Display Name", &view.proc_name_input, 200.0))
                .child(field(&theme, "Program Path", &view.proc_path_input, 360.0))
                .child(field(&theme, "Arguments", &view.proc_args_input, 260.0))
                .child(field(&theme, "Output Pattern", &view.proc_output_input, 200.0))
                .child(field(&theme, "Timeout (s)", &view.proc_timeout_input, 130.0)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .w_full()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(220.0))
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("The program must be an absolute path to an existing file."),
                )
                .child(
                    Button::new("processor-add")
                        .primary()
                        .with_size(Size::Small)
                        .flex_shrink_0()
                        .loading(view.busy_processor)
                        .disabled(view.busy_processor)
                        .icon(Icon::new(IconName::Plus))
                        .label("Add tool")
                        .on_click(cx.listener(|this, _, _, cx| this.add_processor_tool(cx))),
                ),
        );

    let has_base_steamless = view
        .processor_settings
        .as_ref()
        .and_then(crate::processor_presets::base_steamless_tool)
        .is_some();
    let flag_presets_card = settings_card(&theme)
        .child(card_title(
            "Steamless Flag Presets",
            Some("Adds or updates ready-made Steamless tools with CLI flags (--keepbind, --realign, --recalcchecksum, --keepstub). Per-game flags in Game Detail → Overview use the same derived tools."),
            &theme,
        ))
        .child(
            div()
                .text_xs()
                .text_color(if has_base_steamless {
                    theme.colors.success
                } else {
                    theme.colors.warning
                })
                .child(if has_base_steamless {
                    "Steamless base tool found — pick a flag preset to add its derived tool."
                } else {
                    "No Steamless tool configured yet. Use “Download Steamless CLI” above first."
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(6.0))
                .child({
                    let flags = crate::processor_presets::SteamlessFlags::default();
                    Button::new("processor-preset-standard")
                        .outline()
                        .with_size(Size::XSmall)
                        .disabled(view.busy_processor)
                        .label("Standard (--quiet)")
                        .on_click(cx.listener(move |this, _, _, cx| this.apply_flag_preset(flags, cx)))
                })
                .children(
                    crate::processor_presets::SteamlessFlag::ALL
                        .into_iter()
                        .map(|flag| {
                            let mut flags = crate::processor_presets::SteamlessFlags::default();
                            flag.set(&mut flags, true);
                            let label = format!("{} ({})", flag.label(), flag.cli());
                            Button::new(("processor-preset-flag", flag as usize))
                                .outline()
                                .with_size(Size::XSmall)
                                .disabled(view.busy_processor)
                                .label(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.apply_flag_preset(flags, cx)
                                }))
                        }),
                )
                .child({
                    let flags = crate::processor_presets::SteamlessFlags {
                        keep_bind: true,
                        realign: true,
                        recalc_checksum: true,
                        keep_stub: true,
                    };
                    Button::new("processor-preset-all-flags")
                        .outline()
                        .with_size(Size::XSmall)
                        .disabled(view.busy_processor)
                        .label("All four flags")
                        .on_click(cx.listener(move |this, _, _, cx| this.apply_flag_preset(flags, cx)))
                }),
        );

    let custom_presets = view.state.read(cx).processor_presets.clone();
    let mut templates_row = div().flex().items_center().flex_wrap().gap(px(6.0));
    for (idx, template) in crate::processor_presets::BUILTIN_TEMPLATES
        .iter()
        .enumerate()
    {
        let name = template.name;
        let args = template.args.to_owned();
        let output = template.output_pattern.to_owned();
        templates_row = templates_row.child(
            Button::new(("processor-template", idx))
                .outline()
                .with_size(Size::XSmall)
                .disabled(view.busy_processor)
                .label(format!("Load template: {name}"))
                .tooltip(template.description)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.load_preset_into_form(args.clone(), output.clone(), 120, window, cx)
                })),
        );
    }
    let mut preset_list = div().flex().flex_col().gap(px(6.0));
    if custom_presets.is_empty() {
        preset_list = preset_list.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No custom presets saved yet. Fill the Add Processor Tool form and save it as a preset (stored in preferences; no downloads)."),
        );
    }
    for (idx, preset) in custom_presets.iter().enumerate() {
        let name = preset.name.clone();
        let args = preset.args.clone();
        let output = preset.output_pattern.clone();
        let timeout = preset.timeout_sec;
        let remove_name = preset.name.clone();
        preset_list = preset_list.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .p(px(8.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.colors.foreground)
                                .child(name),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!(
                                    "args: {} · output: {} · timeout: {}s",
                                    preset.args, preset.output_pattern, preset.timeout_sec
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            Button::new(("processor-preset-load", idx))
                                .outline()
                                .with_size(Size::XSmall)
                                .label("Load into form")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.load_preset_into_form(
                                        args.clone(),
                                        output.clone(),
                                        timeout,
                                        window,
                                        cx,
                                    )
                                })),
                        )
                        .child(
                            Button::new(("processor-preset-remove", idx))
                                .danger()
                                .outline()
                                .with_size(Size::XSmall)
                                .label("Remove")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.remove_custom_preset(remove_name.clone(), cx)
                                })),
                        ),
                ),
        );
    }
    let presets_card = settings_card(&theme)
        .child(card_title(
            "Custom Tool Presets",
            Some("Save argument/output templates for your own patchers, or load a built-in template into the Add Processor Tool form. Presets never download files; you supply the program path. Goldberg/emulator overlays are managed in the Emulator tab, not here."),
            &theme,
        ))
        .child(templates_row)
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(8.0))
                .child(div().w(px(210.0)).child(Input::new(&view.preset_name_input).cleanable(false)))
                .child(
                    Button::new("processor-preset-save-form")
                        .outline()
                        .with_size(Size::XSmall)
                        .disabled(view.busy_processor)
                        .label("Save current form as preset")
                        .on_click(cx.listener(|this, _, _, cx| this.save_form_preset(cx))),
                ),
        )
        .child(preset_list);

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .justify_between()
                .gap(px(12.0))
                .w_full()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(260.0))
                        .child(section_header(
                            "Executable Processors",
                            "Configure command-line tools that patch a copy of a game executable at launch.",
                            &theme,
                        )),
                )
                .child(
                    Button::new("processor-download-steamless")
                        .primary()
                        .with_size(Size::Small)
                        .flex_shrink_0()
                        .loading(view.busy_processor)
                        .disabled(view.busy_processor)
                        .icon(Icon::new(LapisIcon::DownloadBolt).with_size(px(13.0)))
                        .label("Download Steamless CLI")
                        .on_click(cx.listener(|this, _, _, cx| this.download_steamless(cx))),
                ),
        )
        .child(list_card)
        .child(flag_presets_card)
        .child(presets_card)
        .child(add_card)
}

fn field(theme: &Theme, label: &'static str, input: &Entity<InputState>, width: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .w(px(width))
        .max_w_full()
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(Input::new(input).cleanable(false))
}

impl SettingsView {
    fn add_processor_tool(&mut self, cx: &mut Context<Self>) {
        if self.busy_processor {
            return;
        }
        let id = self
            .proc_id_input
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let name = self.proc_name_input.read(cx).value().trim().to_string();
        let path = self.proc_path_input.read(cx).value().trim().to_string();
        let args = self.proc_args_input.read(cx).value().trim().to_string();
        let output_pattern = self.proc_output_input.read(cx).value().trim().to_string();
        let timeout_raw = self.proc_timeout_input.read(cx).value().trim().to_string();
        if id.is_empty() || name.is_empty() || path.is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "Tool ID, name and program path are required.",
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        }
        let timeout_sec = timeout_raw.parse::<u32>().unwrap_or(120).clamp(1, 3600);
        let mut next = self.processor_settings.clone().unwrap_or_default();
        if next.tools.iter().any(|t| t.id.eq_ignore_ascii_case(&id)) {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    format!("A tool with id '{id}' already exists."),
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        }
        next.tools.push(ProcessorTool {
            id,
            name,
            path,
            args,
            output_pattern: if output_pattern.is_empty() {
                "{exeName}".to_owned()
            } else {
                output_pattern
            },
            timeout_sec,
        });
        self.save_processor_settings(next, cx);
    }

    fn download_steamless(&mut self, cx: &mut Context<Self>) {
        if self.busy_processor {
            return;
        }
        self.busy_processor = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move {
                let tool = backend.download_steamless_tool().await?;
                let mut settings = backend.processor_settings().await?;
                settings
                    .tools
                    .retain(|t| !t.id.eq_ignore_ascii_case(&tool.id));
                settings.tools.push(tool);
                backend.set_processor_settings(settings.clone()).await?;
                Ok::<_, lapis_engine::EngineError>(settings)
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_processor = false;
                    if let Ok(settings) = &res {
                        this.processor_settings = Some(settings.clone());
                    }
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(_) => s.push_toast(
                        "Steamless CLI downloaded and configured (--quiet {input}, output {exeName}.unpacked.exe)",
                        ToastTone::Success,
                        cx,
                    ),
                    Err(err) => s.push_toast(
                        format!("Steamless download failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    fn remove_processor_tool(&mut self, id: String, cx: &mut Context<Self>) {
        if self.busy_processor {
            return;
        }
        let mut next = self.processor_settings.clone().unwrap_or_default();
        next.tools.retain(|t| t.id != id);
        self.save_processor_settings(next, cx);
    }

    fn save_processor_settings(&mut self, settings: ProcessorSettings, cx: &mut Context<Self>) {
        self.busy_processor = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let saved = settings.clone();
        spawn_with_result(
            cx,
            async move { backend.set_processor_settings(settings).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.busy_processor = false;
                    if res.is_ok() {
                        this.processor_settings = Some(saved.clone());
                    }
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(()) => s.push_toast("Processor tools saved", ToastTone::Success, cx),
                    Err(err) => s.push_toast(
                        format!("Processor settings failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    fn apply_flag_preset(
        &mut self,
        flags: crate::processor_presets::SteamlessFlags,
        cx: &mut Context<Self>,
    ) {
        if self.busy_processor {
            return;
        }
        let mut next = self.processor_settings.clone().unwrap_or_default();
        match crate::processor_presets::apply_flag_preset(&mut next, flags) {
            crate::processor_presets::FlagPresetResult::ToolId(id) => {
                self.state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("Steamless preset tool ready: {id}"),
                        ToastTone::Info,
                        cx,
                    )
                });
                self.save_processor_settings(next, cx);
            }
            crate::processor_presets::FlagPresetResult::NoBaseTool => {
                self.state.update(cx, |s, cx| {
                    s.push_toast(
                        "Configure or download a Steamless tool before adding flag presets.",
                        ToastTone::Warning,
                        cx,
                    )
                });
            }
            crate::processor_presets::FlagPresetResult::Failed(err) => {
                self.state.update(cx, |s, cx| {
                    s.push_toast(format!("Preset failed: {err}"), ToastTone::Error, cx)
                });
            }
        }
    }

    fn load_preset_into_form(
        &mut self,
        args: String,
        output: String,
        timeout: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (args_input, output_input, timeout_input) = (
            self.proc_args_input.clone(),
            self.proc_output_input.clone(),
            self.proc_timeout_input.clone(),
        );
        window.defer(cx, move |window, cx| {
            args_input.update(cx, |input, cx| input.set_value(args, window, cx));
            output_input.update(cx, |input, cx| input.set_value(output, window, cx));
            timeout_input.update(cx, |input, cx| {
                input.set_value(timeout.to_string(), window, cx)
            });
        });
        self.state.update(cx, |s, cx| {
            s.push_toast(
                "Preset loaded into the Add Processor Tool form",
                ToastTone::Info,
                cx,
            )
        });
    }

    fn save_form_preset(&mut self, cx: &mut Context<Self>) {
        let name = self.preset_name_input.read(cx).value().trim().to_owned();
        if name.is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast("Enter a preset name first.", ToastTone::Warning, cx)
            });
            return;
        }
        let args = self.proc_args_input.read(cx).value().trim().to_owned();
        let output = self.proc_output_input.read(cx).value().trim().to_owned();
        let timeout_sec = self
            .proc_timeout_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(120)
            .clamp(1, 600);
        let preset = crate::processor_presets::ProcessorPreset {
            name: name.clone(),
            args,
            output_pattern: if output.is_empty() {
                "{exeName}".to_owned()
            } else {
                output
            },
            timeout_sec,
        };
        let saved = self
            .state
            .update(cx, |s, cx| s.save_processor_preset(preset, cx));
        self.state.update(cx, |s, cx| {
            s.push_toast(
                if saved {
                    format!("Preset saved: {name}")
                } else {
                    "Preset was not saved (blank name or preset limit reached).".to_owned()
                },
                if saved {
                    ToastTone::Success
                } else {
                    ToastTone::Warning
                },
                cx,
            )
        });
    }

    fn remove_custom_preset(&mut self, name: String, cx: &mut Context<Self>) {
        self.state
            .update(cx, |s, cx| s.delete_processor_preset(&name, cx));
        self.state.update(cx, |s, cx| {
            s.push_toast(format!("Preset removed: {name}"), ToastTone::Info, cx)
        });
    }
}
