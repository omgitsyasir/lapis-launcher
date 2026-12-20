//! Executable Processor tool management: add/remove command-line patchers such as Steamless.

use gpui::{Context, Div, Entity, ParentElement, Styled, div, px};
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
}
