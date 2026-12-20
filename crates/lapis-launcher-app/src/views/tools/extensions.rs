//! Extensions manager view: Official (Bundled) and Added extensions with reload/update/toggle.

use gpui::{
    AnyElement, AppContext, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Subscription, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_domain::{ExtensionKind, ExtensionLoadError, ExtensionSource, InstalledExtension};
use lapis_engine::{EngineError, ExtensionConfigDto, ExtensionUpdate, RegistryDto};

mod dev;
mod registry;

use crate::routes::ToastTone;
use crate::runtime::spawn_with_result;
use crate::state::LauncherState;
use crate::widgets::{LapisIcon, status_pill};

/// Extensions management view for Official (Bundled) and Added packages.
pub struct ExtensionsView {
    state: Entity<LauncherState>,
    busy_id: Option<String>,
    reloading: bool,
    checking_updates: bool,
    updates: Vec<ExtensionUpdate>,
    config_dialog: Option<Entity<super::ext_config::ExtensionConfigDialog>>,
    install_open: bool,
    install_path_input: Entity<InputState>,
    registry: Option<RegistryDto>,
    registry_loading: bool,
    show_registry: bool,
    registry_query_input: Entity<InputState>,
    repo_input: Entity<InputState>,
    repo_tag_input: Entity<InputState>,
    dev_open: bool,
    dev_ext_id: Option<String>,
    dev_config: Option<ExtensionConfigDto>,
    dev_loading: bool,
    dev_watch: bool,
    _subscriptions: Vec<Subscription>,
}

impl ExtensionsView {
    /// Creates a new [`ExtensionsView`] observing [`LauncherState`].
    pub fn new(state: Entity<LauncherState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sub = cx.observe(&state, |_, _, cx| cx.notify());
        let install_path_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Path to an extension .zip file or folder...")
        });
        let registry_query_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Search registry capabilities, keys, permissions…")
        });
        let repo_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Install from GitHub: owner/repo"));
        let repo_tag_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Release tag (optional)"));
        let query_sub = cx.subscribe(
            &registry_query_input,
            |_, _, event: &gpui_kit::component::input::InputEvent, cx| {
                if matches!(event, gpui_kit::component::input::InputEvent::Change) {
                    cx.notify();
                }
            },
        );
        Self {
            state,
            busy_id: None,
            reloading: false,
            checking_updates: false,
            updates: Vec::new(),
            config_dialog: None,
            install_open: false,
            install_path_input,
            registry: None,
            registry_loading: false,
            show_registry: false,
            registry_query_input,
            repo_input,
            repo_tag_input,
            dev_open: false,
            dev_ext_id: None,
            dev_config: None,
            dev_loading: false,
            dev_watch: false,
            _subscriptions: vec![sub, query_sub],
        }
    }

    fn open_config(
        &mut self,
        ext_id: String,
        display_name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            super::ext_config::ExtensionConfigDialog::new(
                state,
                ext_id,
                display_name,
                move |_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.config_dialog = None;
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        self.config_dialog = Some(dlg);
        cx.notify();
    }

    fn install_from_path(&mut self, folder: bool, cx: &mut Context<Self>) {
        if self.busy_id.is_some() {
            return;
        }
        let path = self.install_path_input.read(cx).value().trim().to_string();
        if path.is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "Enter a .zip file path or extension folder.",
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        }
        self.busy_id = Some("install".to_owned());
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        self.run_ext_op(
            async move {
                if folder {
                    backend.install_extension_folder(path).await.map(|_| ())
                } else {
                    backend.install_extension_file(path).await.map(|_| ())
                }
            },
            |this| {
                this.busy_id = None;
                this.install_open = false;
            },
            "Extension installed",
            "Install failed",
            ToastTone::Success,
            cx,
        );
    }

    fn render_install_panel(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .p(px(14.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.primary.opacity(0.45))
            .bg(theme.colors.primary.opacity(0.08))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(260.0))
                    .child(Input::new(&self.install_path_input).cleanable(true)),
            )
            .child(
                Button::new("ext-install-zip")
                    .primary()
                    .with_size(Size::Small)
                    .loading(self.busy_id.as_deref() == Some("install"))
                    .disabled(self.busy_id.is_some())
                    .label("Install .zip")
                    .on_click(cx.listener(|this, _, _, cx| this.install_from_path(false, cx))),
            )
            .child(
                Button::new("ext-install-folder")
                    .outline()
                    .with_size(Size::Small)
                    .disabled(self.busy_id.is_some())
                    .label("Install folder")
                    .on_click(cx.listener(|this, _, _, cx| this.install_from_path(true, cx))),
            )
            .child(
                Button::new("ext-install-cancel")
                    .ghost()
                    .with_size(Size::Small)
                    .label("Cancel")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.install_open = false;
                        cx.notify();
                    })),
            )
    }

    fn reload_extensions(&mut self, cx: &mut Context<Self>) {
        if self.reloading {
            return;
        }
        self.reloading = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        self.run_ext_op(
            async move { backend.reload_extensions().await },
            |this| this.reloading = false,
            "Extensions reloaded",
            "Reload failed",
            ToastTone::Success,
            cx,
        );
    }

    fn check_updates(&mut self, cx: &mut Context<Self>) {
        if self.checking_updates {
            return;
        }
        self.checking_updates = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let state_entity = self.state.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.check_extension_updates().await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.checking_updates = false;
                    if let Ok(list) = &res {
                        this.updates = list.clone();
                    }
                    cx.notify();
                });
                state_entity.update(cx, |s, cx| match res {
                    Ok(list) => {
                        let available = list.iter().filter(|u| u.available).count();
                        let (msg, tone) = if available == 0 {
                            ("All extensions are up to date".to_string(), ToastTone::Info)
                        } else {
                            (
                                format!("{available} extension update(s) available"),
                                ToastTone::Success,
                            )
                        };
                        s.push_toast(msg, tone, cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Update check failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    fn update_extension(&mut self, id: String, cx: &mut Context<Self>) {
        if self.busy_id.is_some() {
            return;
        }
        self.busy_id = Some(id.clone());
        self.updates.retain(|u| u.extension_id != id);
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        self.run_ext_op(
            async move { backend.update_extension(id).await.map(|_| ()) },
            |this| this.busy_id = None,
            "Extension updated",
            "Update failed",
            ToastTone::Success,
            cx,
        );
    }

    fn toggle_enabled(&mut self, id: String, currently_enabled: bool, cx: &mut Context<Self>) {
        if self.busy_id.is_some() {
            return;
        }
        self.busy_id = Some(id.clone());
        cx.notify();
        let next_enabled = !currently_enabled;
        let backend = self.state.read(cx).backend.clone();
        let ok_msg = if next_enabled {
            "Extension enabled"
        } else {
            "Extension disabled"
        };
        self.run_ext_op(
            async move { backend.set_extension_enabled(id, next_enabled).await },
            |this| this.busy_id = None,
            ok_msg,
            "Could not update extension",
            ToastTone::Success,
            cx,
        );
    }

    fn uninstall_extension(&mut self, id: String, cx: &mut Context<Self>) {
        if self.busy_id.is_some() {
            return;
        }
        self.busy_id = Some(id.clone());
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        self.run_ext_op(
            async move { backend.uninstall_extension(id).await },
            |this| this.busy_id = None,
            "Extension uninstalled",
            "Uninstall failed",
            ToastTone::Info,
            cx,
        );
    }

    fn run_ext_op<F, C>(
        &self,
        fut: F,
        clear_flag: C,
        ok_msg: &'static str,
        err_prefix: &'static str,
        ok_tone: ToastTone,
        cx: &mut Context<Self>,
    ) where
        F: std::future::Future<Output = Result<(), EngineError>> + Send + 'static,
        C: FnOnce(&mut Self) + 'static,
    {
        let state_entity = self.state.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(cx, fut, move |res, cx| {
            let _ = weak.update(cx, |this, cx| {
                clear_flag(this);
                cx.notify();
            });
            state_entity.update(cx, |s, cx| match res {
                Ok(()) => {
                    s.refresh_extensions(cx);
                    s.push_toast(ok_msg, ok_tone, cx);
                }
                Err(err) => s.push_toast(
                    format!("{err_prefix}: {}", err.message),
                    ToastTone::Error,
                    cx,
                ),
            });
        });
    }

    fn render_header(&self, subtitle: &str, cx: &mut Context<Self>, theme: &Theme) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(subtitle.to_string()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("ext-install-btn")
                            .outline()
                            .with_size(Size::Small)
                            .icon(Icon::new(IconName::Plus).with_size(px(13.0)))
                            .label("Install")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.install_open = !this.install_open;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("ext-registry-btn")
                            .with_size(Size::Small)
                            .when(self.show_registry, |b| b.primary())
                            .when(!self.show_registry, |b| b.outline())
                            .label("Registry")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_registry = !this.show_registry;
                                if this.show_registry && this.registry.is_none() {
                                    this.load_registry(cx);
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("ext-dev-btn")
                            .with_size(Size::Small)
                            .when(self.dev_open, |b| b.primary())
                            .when(!self.dev_open, |b| b.outline())
                            .label("Dev Tools")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dev_open = !this.dev_open;
                                if !this.dev_open {
                                    this.dev_watch = false;
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("ext-reload-btn")
                            .outline()
                            .with_size(Size::Small)
                            .loading(self.reloading)
                            .disabled(self.reloading)
                            .label("Reload Extensions")
                            .on_click(cx.listener(|this, _, _, cx| this.reload_extensions(cx))),
                    )
                    .child(
                        Button::new("ext-updates-btn")
                            .primary()
                            .with_size(Size::Small)
                            .icon(Icon::new(LapisIcon::ModChip).with_size(px(13.0)))
                            .loading(self.checking_updates)
                            .disabled(self.checking_updates)
                            .label("Check Updates")
                            .on_click(cx.listener(|this, _, _, cx| this.check_updates(cx))),
                    ),
            )
    }

    fn render_section(
        &self,
        title: &'static str,
        description: &'static str,
        items: &[&InstalledExtension],
        allow_uninstall: bool,
        cx: &mut Context<Self>,
        theme: &Theme,
    ) -> AnyElement {
        let section = div().flex().flex_col().gap(px(10.0)).child(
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
                                .text_base()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(description),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("{} package(s)", items.len())),
                ),
        );

        if items.is_empty() {
            let empty_msg = if allow_uninstall {
                "No added extensions installed."
            } else {
                "No official bundled extensions found."
            };
            return section
                .child(
                    div()
                        .p(px(16.0))
                        .rounded(px(10.0))
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.muted)
                        .text_sm()
                        .text_color(theme.colors.muted_foreground)
                        .child(empty_msg),
                )
                .into_any_element();
        }

        let mut list = div().flex().flex_col().gap(px(10.0));
        for (idx, ext) in items.iter().enumerate() {
            list = list.child(self.render_extension_row(idx, ext, allow_uninstall, cx, theme));
        }
        section.child(list).into_any_element()
    }

    fn render_extension_row(
        &self,
        idx: usize,
        ext: &InstalledExtension,
        allow_uninstall: bool,
        cx: &mut Context<Self>,
        theme: &Theme,
    ) -> Div {
        let enabled = ext.enabled;
        let is_busy = self.busy_id.as_deref() == Some(ext.id.as_str());
        let update_tag = self
            .updates
            .iter()
            .find(|u| u.extension_id == ext.id && u.available)
            .and_then(|u| u.latest_tag.clone());
        let has_update = update_tag.is_some();
        let update_ext_id = ext.id.clone();
        let (status_label, status_color) = if enabled {
            ("Enabled", theme.colors.success)
        } else {
            ("Disabled", theme.colors.muted_foreground)
        };
        let toggle_prefix = if allow_uninstall {
            "ext-toggle-added"
        } else {
            "ext-toggle-official"
        };
        let toggle_ext_id = ext.id.clone();
        let cfg_ext_id = ext.id.clone();
        let cfg_display_name = ext.display_name.clone();
        let cfg_prefix = if allow_uninstall {
            "ext-cfg-added"
        } else {
            "ext-cfg-official"
        };

        let inspect_ext_id = ext.id.clone();
        let mut actions = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .flex_shrink_0()
            .child(
                Button::new(("ext-inspect", idx))
                    .ghost()
                    .with_size(Size::Small)
                    .icon(Icon::new(IconName::Search).with_size(px(13.0)))
                    .label("Inspect")
                    .on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.open_dev(inspect_ext_id.clone(), cx)
                        }),
                    ),
            )
            .child(
                Button::new((cfg_prefix, idx))
                    .ghost()
                    .with_size(Size::Small)
                    .icon(Icon::new(IconName::Settings2).with_size(px(14.0)))
                    .label("Configure")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_config(cfg_ext_id.clone(), cfg_display_name.clone(), window, cx)
                    })),
            )
            .child(
                Button::new((toggle_prefix, idx))
                    .with_size(Size::Small)
                    .when(enabled, |b| b.outline())
                    .when(!enabled, |b| b.primary())
                    .loading(is_busy)
                    .disabled(self.busy_id.is_some())
                    .label(if enabled { "Disable" } else { "Enable" })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_enabled(toggle_ext_id.clone(), enabled, cx)
                    })),
            );

        if has_update {
            actions = actions.child(
                Button::new(("ext-update", idx))
                    .primary()
                    .with_size(Size::Small)
                    .loading(is_busy)
                    .disabled(self.busy_id.is_some())
                    .label("Update")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update_extension(update_ext_id.clone(), cx)
                    })),
            );
        }

        if allow_uninstall {
            let uninstall_id = ext.id.clone();
            actions = actions.child(
                Button::new(("ext-uninstall", idx))
                    .danger()
                    .outline()
                    .with_size(Size::Small)
                    .disabled(self.busy_id.is_some())
                    .label("Uninstall")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.uninstall_extension(uninstall_id.clone(), cx)
                    })),
            );
        }

        div()
            .p(px(14.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.muted)
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(theme.colors.foreground)
                                    .child(ext.display_name.clone()),
                            )
                            .child(status_pill(status_label, status_color))
                            .child(status_pill(kind_label(ext.kind), theme.colors.info))
                            .when_some(update_tag, |row, tag| {
                                row.child(status_pill(
                                    format!("Update {tag}"),
                                    theme.colors.primary,
                                ))
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!(
                                "{} · v{} · {}",
                                ext.id,
                                ext.version,
                                source_label(ext.source)
                            )),
                    )
                    .when_some(ext.problem.clone(), |col, problem| {
                        col.child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.danger)
                                .child(problem),
                        )
                    }),
            )
            .child(actions)
    }
}

impl Render for ExtensionsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let overview = self.state.read(cx).extensions.clone();
        let all = overview
            .as_ref()
            .map(|o| o.extensions.as_slice())
            .unwrap_or(&[]);
        let load_errors = overview
            .as_ref()
            .map(|o| o.errors.as_slice())
            .unwrap_or(&[]);
        let official: Vec<&InstalledExtension> = all
            .iter()
            .filter(|e| e.source == ExtensionSource::Bundled)
            .collect();
        let added: Vec<&InstalledExtension> = all
            .iter()
            .filter(|e| e.source != ExtensionSource::Bundled)
            .collect();
        let enabled_count = all.iter().filter(|e| e.enabled).count();
        let subtitle = format!(
            "{} installed ({enabled_count} enabled) · {} official · {} added",
            all.len(),
            official.len(),
            added.len()
        );

        let mut root = div().relative().size_full().overflow_hidden().child(
            div()
                .id("tools-extensions-scroll")
                .size_full()
                .overflow_y_scrollbar()
                .p(px(24.0))
                .flex()
                .flex_col()
                .gap(px(18.0))
                .child(self.render_header(&subtitle, cx, &theme))
                .when(self.install_open, |col| {
                    col.child(self.render_install_panel(&theme, cx))
                })
                .when(self.show_registry, |col| {
                    col.child(self.render_registry_panel(&theme, cx))
                })
                .when(self.dev_open, |col| {
                    col.child(self.render_dev_panel(&theme, cx))
                })
                .when(!load_errors.is_empty(), |col| {
                    col.child(render_load_errors(load_errors, &theme))
                })
                .child(self.render_section(
                    "Official (Bundled)",
                    "Shipped with Lapis Launcher. Can be disabled, never uninstalled.",
                    &official,
                    false,
                    cx,
                    &theme,
                ))
                .child(self.render_section(
                    "Added",
                    "Community or local packages installed into your extensions folder.",
                    &added,
                    true,
                    cx,
                    &theme,
                )),
        );
        if let Some(dlg) = self.config_dialog.clone() {
            root = root.child(dlg);
        }
        root
    }
}

fn render_load_errors(errors: &[ExtensionLoadError], theme: &Theme) -> Div {
    let mut box_div = div()
        .p(px(12.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(theme.colors.danger.opacity(0.45))
        .bg(theme.colors.danger.opacity(0.10))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(theme.colors.danger)
                .child(format!("{} extension load error(s)", errors.len())),
        );
    for err in errors {
        let name = err.extension_id.as_deref().unwrap_or(&err.folder);
        box_div = box_div.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(format!("{name}: {}", err.message)),
        );
    }
    box_div
}

fn kind_label(kind: ExtensionKind) -> &'static str {
    match kind {
        ExtensionKind::Overlay => "Overlay",
        ExtensionKind::Acquisition => "Acquisition",
        ExtensionKind::MetadataProvider => "Metadata",
        ExtensionKind::Companion => "Companion",
        ExtensionKind::Remote => "Remote",
        ExtensionKind::Service => "Service",
    }
}

fn source_label(source: ExtensionSource) -> &'static str {
    match source {
        ExtensionSource::Bundled => "Official Bundled",
        ExtensionSource::Github => "GitHub",
        ExtensionSource::File => "Package File",
        ExtensionSource::Folder => "Local Folder",
    }
}
