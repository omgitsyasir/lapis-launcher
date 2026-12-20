//! Extension capability registry browser + install-from-repo panel for [`ExtensionsView`].

use gpui::{
    Context, Div, InteractiveElement, ParentElement, Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    Disableable, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    theme::Theme,
};

use crate::routes::ToastTone;
use crate::runtime::spawn_with_result;
use crate::views::tools::extensions::ExtensionsView;
use crate::widgets::status_pill;
use lapis_launcher_core::extension_install::InstallSourceDto;

fn capability_rows(
    registry: &lapis_engine::RegistryDto,
) -> Vec<(&'static str, Vec<&lapis_engine::CapabilityDto>)> {
    vec![
        ("Acquisition", registry.acquisition.iter().collect()),
        ("Overlay", registry.overlay.iter().collect()),
        ("Metadata", registry.metadata.iter().collect()),
        ("Companion", registry.companion.iter().collect()),
        ("Remote", registry.remote.iter().collect()),
        ("Service", registry.service.iter().collect()),
    ]
}

impl ExtensionsView {
    /// Loads the engine capability registry (installed extension capabilities + permissions).
    pub(super) fn load_registry(&mut self, cx: &mut Context<Self>) {
        if self.registry_loading {
            return;
        }
        self.registry_loading = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.extension_registry().await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.registry_loading = false;
                    match res {
                        Ok(reg) => this.registry = Some(reg),
                        Err(err) => {
                            this.state.update(cx, |s, cx| {
                                s.push_toast(
                                    format!("Registry unavailable: {}", err.message),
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

    /// Installs an extension from an `owner/repo` GitHub source (optional release tag).
    pub(super) fn install_from_repo(&mut self, cx: &mut Context<Self>) {
        if self.busy_id.is_some() {
            return;
        }
        let repo = self.repo_input.read(cx).value().trim().to_owned();
        if repo.is_empty() || !repo.contains('/') {
            self.state.update(cx, |s, cx| {
                s.push_toast("Enter a repository as owner/repo.", ToastTone::Warning, cx);
            });
            return;
        }
        let tag = self.repo_tag_input.read(cx).value().trim().to_owned();
        let source = InstallSourceDto {
            repo,
            tag: (!tag.is_empty()).then_some(tag),
            tag_prefix: None,
        };
        self.busy_id = Some("registry-install".to_owned());
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        self.run_ext_op(
            async move { backend.install_extension(source).await.map(|_| ()) },
            |this| this.busy_id = None,
            "Extension installed from repository",
            "Repository install failed",
            ToastTone::Success,
            cx,
        );
    }

    /// Renders the registry browser card (capabilities, permissions, conflicts, repo install).
    pub(super) fn render_registry_panel(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let query = self
            .registry_query_input
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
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
                                    .child("Registry Browser"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child("Installed extension capabilities from the engine registry, with permissions and conflicts. Install new packages from an owner/repo GitHub release below."),
                            ),
                    )
                    .child(
                        Button::new("registry-refresh")
                            .outline()
                            .with_size(Size::XSmall)
                            .loading(self.registry_loading)
                            .label("Refresh")
                            .on_click(cx.listener(|this, _, _, cx| this.load_registry(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1().min_w(px(200.0)).child(Input::new(&self.registry_query_input).cleanable(true)))
                    .child(div().flex_1().min_w(px(200.0)).child(Input::new(&self.repo_input).cleanable(true)))
                    .child(div().w(px(160.0)).child(Input::new(&self.repo_tag_input).cleanable(true)))
                    .child(
                        Button::new("registry-install-repo")
                            .primary()
                            .with_size(Size::Small)
                            .loading(self.busy_id.as_deref() == Some("registry-install"))
                            .disabled(self.busy_id.is_some())
                            .label("Install owner/repo")
                            .on_click(cx.listener(|this, _, _, cx| this.install_from_repo(cx))),
                    ),
            );

        let Some(registry) = self.registry.as_ref() else {
            return panel.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(if self.registry_loading {
                        "Loading registry…"
                    } else {
                        "Registry not loaded yet — press Refresh."
                    }),
            );
        };

        let installed_ids: Vec<String> = self
            .state
            .read(cx)
            .extensions
            .as_ref()
            .map(|o| o.extensions.iter().map(|e| e.id.clone()).collect())
            .unwrap_or_default();
        let update_ids: Vec<String> = self
            .updates
            .iter()
            .filter(|u| u.available)
            .map(|u| u.extension_id.clone())
            .collect();

        let mut total = 0usize;
        let mut row_idx = 0usize;
        let mut list = div().flex().flex_col().gap(px(6.0));
        for (group, caps) in capability_rows(registry) {
            let filtered: Vec<&&lapis_engine::CapabilityDto> = caps
                .iter()
                .filter(|cap| {
                    query.is_empty()
                        || cap.extension_id.to_ascii_lowercase().contains(&query)
                        || cap.key.to_ascii_lowercase().contains(&query)
                        || format!("{:?}", cap.permissions)
                            .to_ascii_lowercase()
                            .contains(&query)
                        || group.to_ascii_lowercase().contains(&query)
                })
                .collect();
            if filtered.is_empty() {
                continue;
            }
            total += filtered.len();
            list = list.child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(theme.colors.primary)
                    .child(format!("{group} · {}", filtered.len())),
            );
            for cap in filtered {
                let is_installed = installed_ids.iter().any(|id| id == &cap.extension_id);
                let has_update = update_ids.iter().any(|id| id == &cap.extension_id);
                let perms = if cap.permissions.is_empty() {
                    "no permissions".to_owned()
                } else {
                    format!("{:?}", cap.permissions)
                };
                row_idx += 1;
                let mut row = div()
                    .id(("registry-cap", row_idx))
                    .p(px(8.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.secondary)
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(theme.colors.foreground)
                                    .child(format!("{} · {}", cap.extension_id, cap.version)),
                            )
                            .child(status_pill(
                                if is_installed {
                                    "Installed"
                                } else {
                                    "Not installed"
                                },
                                if is_installed {
                                    theme.colors.success
                                } else {
                                    theme.colors.muted_foreground
                                },
                            ))
                            .when(has_update, |r| {
                                r.child(status_pill("Update available", theme.colors.primary))
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!("{} · key {}", cap.key, cap.key)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.foreground)
                            .whitespace_normal()
                            .child(format!(
                                "Permissions: {perms}{}{}",
                                cap.role
                                    .map(|r| format!(" · role {r:?}"))
                                    .unwrap_or_default(),
                                cap.emulates
                                    .as_ref()
                                    .map(|e| format!(" · emulates {e}"))
                                    .unwrap_or_default()
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!(
                                "Entry points: {}",
                                if cap.entry_points.is_empty() {
                                    "none".to_owned()
                                } else {
                                    cap.entry_points.join(", ")
                                }
                            )),
                    );
                row = row.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("Folder: {}", cap.folder.display())),
                );
                list = list.child(row);
            }
        }
        if total == 0 {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(if query.is_empty() {
                        "Registry is empty: no extension capabilities are currently registered."
                            .to_owned()
                    } else {
                        format!("No registry entries match `{query}`.")
                    }),
            );
        }

        panel = panel.child(list);
        if !registry.conflicts.is_empty() {
            let mut conflicts = div()
                .p(px(8.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(theme.colors.warning.opacity(0.45))
                .bg(theme.colors.warning.opacity(0.10))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.colors.warning)
                        .child(format!("{} registry conflict(s)", registry.conflicts.len())),
                );
            for conflict in &registry.conflicts {
                conflicts = conflicts.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .whitespace_normal()
                        .child(format!("{conflict:?}")),
                );
            }
            panel = panel.child(conflicts);
        }
        panel.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Note: the engine exposes the capability registry of installed packages, not a remote marketplace catalog. Install from owner/repo uses the existing GitHub release installer."),
        )
    }
}
