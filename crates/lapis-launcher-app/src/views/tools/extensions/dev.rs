//! Extension developer tools: manifest/schema inspector, live config preview, log console,
//! and optional 3-second dev-folder reload watch for [`ExtensionsView`].

use std::time::Duration;

use gpui::{
    Context, Div, InteractiveElement, ParentElement, Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    Disableable, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
    switch::Switch,
    theme::Theme,
};
use lapis_domain::InstalledExtension;
use serde_json::Value;

use crate::routes::ToastTone;
use crate::runtime::spawn_with_result;
use crate::views::tools::extensions::ExtensionsView;
use crate::widgets::status_pill;

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

impl ExtensionsView {
    /// Opens developer tools for `ext_id` and loads its schema/effective config.
    pub(super) fn open_dev(&mut self, ext_id: String, cx: &mut Context<Self>) {
        self.dev_open = true;
        self.dev_ext_id = Some(ext_id.clone());
        self.dev_config = None;
        self.refresh_dev_config(ext_id, cx);
    }

    /// Fetches schema + effective (secret-free) config for the inspector.
    pub(super) fn refresh_dev_config(&mut self, ext_id: String, cx: &mut Context<Self>) {
        self.dev_loading = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.extension_config(ext_id).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.dev_loading = false;
                    match res {
                        Ok(dto) => this.dev_config = Some(dto),
                        Err(err) => {
                            this.state.update(cx, |s, cx| {
                                s.push_toast(
                                    format!("Config inspector failed: {}", err.message),
                                    ToastTone::Warning,
                                    cx,
                                );
                            });
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Enables/disables the dev folder watch (reloads extensions every 3 seconds while on).
    pub(super) fn toggle_dev_watch(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.dev_watch = enabled;
        if !enabled {
            cx.notify();
            return;
        }
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(3)).await;
                let continue_watch = weak.update(cx, |this, cx| {
                    if !this.dev_watch || !this.dev_open {
                        return false;
                    }
                    this.reload_extensions(cx);
                    if let Some(id) = this.dev_ext_id.clone() {
                        this.refresh_dev_config(id, cx);
                    }
                    true
                });
                if !matches!(continue_watch, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn render_manifest_inspector(
        &self,
        ext: &InstalledExtension,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let permissions = if ext.permissions.is_empty() {
            "none".to_owned()
        } else {
            format!("{:?}", ext.permissions)
        };
        div()
            .p(px(10.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.secondary)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(theme.colors.foreground)
                            .child(format!("{} · v{}", ext.display_name, ext.version)),
                    )
                    .child(status_pill(format!("{:?}", ext.kind), theme.colors.info))
                    .child(status_pill(
                        format!("{:?}", ext.source),
                        theme.colors.muted_foreground,
                    ))
                    .child(status_pill(
                        if ext.enabled { "Enabled" } else { "Disabled" },
                        if ext.enabled {
                            theme.colors.success
                        } else {
                            theme.colors.muted_foreground
                        },
                    )),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(format!(
                        "id {} · executable {} · provides {}",
                        ext.id,
                        ext.is_executable,
                        if ext.provides.is_empty() {
                            "none".to_owned()
                        } else {
                            ext.provides.join(", ")
                        }
                    )),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.foreground)
                    .whitespace_normal()
                    .child(format!("Manifest permissions: {permissions}")),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .whitespace_normal()
                    .child(format!("Source folder: {}", ext.folder)),
            )
            .when_some(ext.problem.clone(), |col, problem| {
                col.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.danger)
                        .whitespace_normal()
                        .child(format!("Problem: {problem}")),
                )
            })
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(format!("Installed at {}", ext.installed_at.to_rfc3339())),
            )
            .child(
                Button::new("dev-refresh-config")
                    .outline()
                    .with_size(Size::XSmall)
                    .label("Reload schema/config")
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(id) = this.dev_ext_id.clone() {
                            this.refresh_dev_config(id, cx);
                        }
                    })),
            )
    }

    /// Renders the developer tools panel (manifest inspector, schema/config JSON, log console).
    pub(super) fn render_dev_panel(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let overview = self.state.read(cx).extensions.clone();
        let all: Vec<InstalledExtension> = overview.map(|o| o.extensions).unwrap_or_default();

        let mut chips = div().flex().flex_wrap().gap(px(6.0));
        for (idx, ext) in all.iter().enumerate() {
            let selected = self.dev_ext_id.as_deref() == Some(ext.id.as_str());
            let ext_id = ext.id.clone();
            chips = chips.child(
                Button::new(("dev-ext-chip", idx))
                    .with_size(Size::XSmall)
                    .when(selected, |b| b.primary())
                    .when(!selected, |b| b.outline())
                    .label(ext.display_name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| this.open_dev(ext_id.clone(), cx))),
            );
        }

        let mut panel = div()
            .p(px(14.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.muted)
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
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
                                    .child("Extension Developer Tools"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child("Inspect installed manifests, config schema, live effective config preview, and recent extension logs. Watch reloads extensions every 3s."),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().text_xs().text_color(theme.colors.muted_foreground).child("Watch dev folder"))
                            .child(
                                Switch::new("dev-watch-switch")
                                    .checked(self.dev_watch)
                                    .on_change(cx.listener(|this, &next, _, cx| {
                                        this.toggle_dev_watch(next, cx);
                                    })),
                            )
                            .child(
                                Button::new("dev-reload-now")
                                    .outline()
                                    .with_size(Size::XSmall)
                                    .loading(self.reloading)
                                    .disabled(self.reloading)
                                    .label("Reload now")
                                    .on_click(cx.listener(|this, _, _, cx| this.reload_extensions(cx))),
                            ),
                    ),
            )
            .child(chips);

        let Some(ext_id) = self.dev_ext_id.clone() else {
            return panel.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Select an extension above (or press Inspect on a package) to open its manifest, schema, config preview, and logs."),
            );
        };
        let Some(ext) = all.iter().find(|e| e.id == ext_id).cloned() else {
            return panel.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.warning)
                    .child(format!("Extension `{ext_id}` is no longer installed.")),
            );
        };
        panel = panel.child(self.render_manifest_inspector(&ext, theme, cx));

        let (schema_text, config_text, secrets_text) = match self.dev_config.as_ref() {
            Some(dto) => (
                dto.schema
                    .as_ref()
                    .map(pretty)
                    .unwrap_or_else(|| "null (no configSchema declared)".to_owned()),
                pretty(&dto.value),
                if dto.secrets_set.is_empty() {
                    "none".to_owned()
                } else {
                    format!(
                        "{} secret field(s) stored in keychain (values never returned)",
                        dto.secrets_set.len()
                    )
                },
            ),
            None if self.dev_loading => (
                "Loading schema…".to_owned(),
                "Loading config…".to_owned(),
                String::new(),
            ),
            None => (
                "Schema unavailable (load failed).".to_owned(),
                "Config unavailable.".to_owned(),
                String::new(),
            ),
        };
        let json_block = |title: &str, body: String| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .flex_1()
                .min_w(px(280.0))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.colors.primary)
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .id(format!("dev-json-{title}"))
                        .max_h(px(220.0))
                        .overflow_y_scrollbar()
                        .p(px(8.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.secondary)
                        .text_xs()
                        .text_color(theme.colors.foreground)
                        .child(body),
                )
        };
        panel = panel.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("Secrets: {secrets_text}")),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(10.0))
                        .child(json_block("Manifest configSchema", schema_text))
                        .child(json_block("Live effective config preview", config_text)),
                ),
        );

        let logs: Vec<String> = self
            .state
            .read(cx)
            .logs
            .iter()
            .rev()
            .filter(|entry| {
                let lower = entry.message.to_ascii_lowercase();
                lower.contains(&ext_id.to_ascii_lowercase())
                    || lower.contains("extension")
                    || lower.contains("reload")
            })
            .take(24)
            .map(|entry| {
                format!(
                    "[{}] [{}] {}",
                    entry.at.format("%H:%M:%S"),
                    entry.level.label().to_uppercase(),
                    entry.message
                )
            })
            .collect();
        let console_text = if logs.is_empty() {
            "No extension-related log entries yet. Use Reload now or enable Watch to generate entries.".to_owned()
        } else {
            logs.join("\n")
        };
        let mut log_box = div()
            .id("dev-log-console")
            .max_h(px(180.0))
            .overflow_y_scrollbar()
            .p(px(8.0))
            .rounded(px(6.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.secondary)
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(theme.colors.primary)
                    .child("Log console (extension-related)"),
            );
        for line in console_text.lines() {
            log_box = log_box.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.foreground)
                    .child(line.to_owned()),
            );
        }
        panel.child(log_box)
    }
}
