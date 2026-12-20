//! Obsidian-themed modal dialog for adding a Server & Cloud Sync remote.

use std::rc::Rc;

use gpui::{
    App, AppContext, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, Render, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_launcher_core::OauthProviders;
use serde_json::{Map, Value, json};

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};
use crate::widgets::LapisIcon;

const REMOTE_STORE_ID: &str = "lapis-remote-store";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RemoteBackendKind {
    Fs,
    Webdav,
    S3,
    Gdrive,
}

impl RemoteBackendKind {
    const ALL: [Self; 4] = [Self::Fs, Self::Webdav, Self::S3, Self::Gdrive];

    fn meta(self) -> (&'static str, &'static str, Icon) {
        match self {
            Self::Fs => (
                "Local / NAS Folder",
                "Local / NAS Folder",
                Icon::new(IconName::Folder),
            ),
            Self::Webdav => ("WebDAV", "WebDAV Server", Icon::new(IconName::Globe)),
            Self::S3 => (
                "S3-Compatible",
                "S3 Storage",
                Icon::default().path("icons/brand-s3.svg"),
            ),
            Self::Gdrive => (
                "Google Drive",
                "Google Drive",
                Icon::default().path("icons/brand-google.svg"),
            ),
        }
    }
}

type CloseCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Modal dialog for configuring and adding a new sync remote (`lapis-remote-store`).
pub struct AddRemoteDialog {
    state: Entity<LauncherState>,
    on_close: CloseCallback,
    kind: RemoteBackendKind,
    name_input: Entity<InputState>,
    fs_path_input: Entity<InputState>,
    webdav_endpoint_input: Entity<InputState>,
    webdav_user_input: Entity<InputState>,
    webdav_pass_input: Entity<InputState>,
    s3_endpoint_input: Entity<InputState>,
    s3_bucket_input: Entity<InputState>,
    s3_region_input: Entity<InputState>,
    s3_access_key_input: Entity<InputState>,
    s3_secret_key_input: Entity<InputState>,
    gdrive_client_id_input: Entity<InputState>,
    gdrive_advanced_open: bool,
    oauth_providers: Option<OauthProviders>,
    added_gdrive: Option<(String, String)>,
    submitting: bool,
    authorizing: bool,
    error: Option<String>,
}

impl AddRemoteDialog {
    /// Creates the Add Sync Remote modal dialog and queries build OAuth provider availability.
    pub fn new(
        state: Entity<LauncherState>,
        on_close: CloseCallback,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name_input = make_input("Remote name…", false, window, cx);
        let default_name = RemoteBackendKind::Fs.meta().1.to_string();
        name_input.update(cx, |s, cx| s.set_value(default_name, window, cx));
        let (backend, weak) = (state.read(cx).backend.clone(), cx.entity().downgrade());
        spawn_with_result(
            cx,
            async move { backend.oauth_providers().await },
            move |providers, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.oauth_providers = Some(providers);
                    cx.notify();
                });
            },
        );
        Self {
            state,
            on_close,
            kind: RemoteBackendKind::Fs,
            name_input,
            fs_path_input: make_input("D:\\Backups\\Lapis or \\\\NAS\\Saves", false, window, cx),
            webdav_endpoint_input: make_input("https://dav.example.com/lapis", false, window, cx),
            webdav_user_input: make_input("username", false, window, cx),
            webdav_pass_input: make_input("password", true, window, cx),
            s3_endpoint_input: make_input(
                "https://s3.example.com (optional for AWS)",
                false,
                window,
                cx,
            ),
            s3_bucket_input: make_input("my-lapis-saves", false, window, cx),
            s3_region_input: make_input("us-east-1 or auto", false, window, cx),
            s3_access_key_input: make_input("Access key ID", false, window, cx),
            s3_secret_key_input: make_input("Secret access key", true, window, cx),
            gdrive_client_id_input: make_input(
                "Optional OAuth Client ID override",
                false,
                window,
                cx,
            ),
            gdrive_advanced_open: false,
            oauth_providers: None,
            added_gdrive: None,
            submitting: false,
            authorizing: false,
            error: None,
        }
    }

    fn select_kind(
        &mut self,
        next: RemoteBackendKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.kind == next {
            return;
        }
        let (prev_default, next_default) = (self.kind.meta().1, next.meta().1.to_string());
        let cur = self.name_input.read(cx).value();
        if cur.trim().is_empty() || cur.trim() == prev_default {
            self.name_input
                .update(cx, |s, cx| s.set_value(next_default, window, cx));
        }
        self.kind = next;
        self.error = None;
        cx.notify();
    }

    fn browse_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select sync folder".into()),
        });
        let fs_path_input = self.fs_path_input.clone();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let path_str = path.to_string_lossy().to_string();
            let _ =
                cx.update(|w, cx| fs_path_input.update(cx, |s, cx| s.set_value(path_str, w, cx)));
            let _ = this.update(cx, |view, cx| {
                view.error = None;
                cx.notify();
            });
        })
        .detach();
    }

    fn build_config(&self, cx: &App) -> Result<(String, Value), String> {
        let trimmed = |e: &Entity<InputState>| e.read(cx).value().trim().to_string();
        let name = trimmed(&self.name_input);
        if name.is_empty() {
            return Err("Remote name is required.".into());
        }
        let mut map = Map::new();
        match self.kind {
            RemoteBackendKind::Fs => {
                let root = trimmed(&self.fs_path_input);
                if root.is_empty() {
                    return Err("Select or enter a local or NAS folder path.".into());
                }
                map.extend([
                    ("backend".into(), json!("fs")),
                    ("root".into(), json!(root)),
                ]);
            }
            RemoteBackendKind::Webdav => {
                let (ep, user, pass) = (
                    trimmed(&self.webdav_endpoint_input),
                    trimmed(&self.webdav_user_input),
                    self.webdav_pass_input.read(cx).value().to_string(),
                );
                if ep.is_empty() || user.is_empty() {
                    return Err("WebDAV endpoint URL and username are required.".into());
                }
                map.extend([
                    ("backend".into(), json!("webdav")),
                    ("endpoint".into(), json!(ep)),
                    ("username".into(), json!(user)),
                ]);
                if !pass.is_empty() {
                    map.insert("password".into(), json!(pass));
                }
            }
            RemoteBackendKind::S3 => {
                let (ep, bucket, region, ak, sk) = (
                    trimmed(&self.s3_endpoint_input),
                    trimmed(&self.s3_bucket_input),
                    trimmed(&self.s3_region_input),
                    trimmed(&self.s3_access_key_input),
                    self.s3_secret_key_input.read(cx).value().to_string(),
                );
                if bucket.is_empty() || region.is_empty() || ak.is_empty() {
                    return Err("S3 bucket, region, and access key are required.".into());
                }
                map.extend([
                    ("backend".into(), json!("s3")),
                    ("bucket".into(), json!(bucket)),
                    ("region".into(), json!(region)),
                    ("accessKeyId".into(), json!(ak)),
                ]);
                if !ep.is_empty() {
                    map.insert("endpoint".into(), json!(ep));
                }
                if !sk.is_empty() {
                    map.insert("secretAccessKey".into(), json!(sk));
                }
            }
            RemoteBackendKind::Gdrive => {
                map.insert("backend".into(), json!("gdrive"));
                let cid = trimmed(&self.gdrive_client_id_input);
                if !cid.is_empty() {
                    map.insert("clientId".into(), json!(cid));
                }
            }
        }
        Ok((name, Value::Object(map)))
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (name, config) = match self.build_config(cx) {
            Ok(pair) => pair,
            Err(msg) => {
                self.error = Some(msg);
                cx.notify();
                return;
            }
        };
        let is_gdrive = self.kind == RemoteBackendKind::Gdrive;
        self.submitting = true;
        self.error = None;
        cx.notify();
        let (backend, state, on_close, weak, win) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            self.on_close.clone(),
            cx.entity().downgrade(),
            window.window_handle(),
        );
        spawn_with_result(
            cx,
            async move {
                backend
                    .add_remote(REMOTE_STORE_ID.to_string(), config, Some(name))
                    .await
            },
            move |res, cx| match res {
                Ok(remote) => {
                    state.update(cx, |s, cx| {
                        s.refresh_sync(cx);
                        s.push_toast(
                            format!("Added remote {}", remote.name),
                            ToastTone::Success,
                            cx,
                        );
                    });
                    if is_gdrive {
                        let _ = weak.update(cx, |t, cx| {
                            t.submitting = false;
                            t.added_gdrive = Some((remote.remote_id, remote.name));
                            cx.notify();
                        });
                    } else {
                        let _ = win.update(cx, |_, w, cx| (on_close)(w, cx));
                    }
                }
                Err(err) => {
                    let _ = weak.update(cx, |t, cx| {
                        t.submitting = false;
                        t.error = Some(err.message);
                        cx.notify();
                    });
                }
            },
        );
    }

    fn authorize_gdrive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((remote_id, _)) = self.added_gdrive.clone() else {
            return;
        };
        self.authorizing = true;
        self.error = None;
        cx.notify();
        let (backend, state, on_close, weak, win) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            self.on_close.clone(),
            cx.entity().downgrade(),
            window.window_handle(),
        );
        spawn_with_result(
            cx,
            async move {
                let val = backend
                    .remote_call(
                        REMOTE_STORE_ID.to_string(),
                        remote_id,
                        "authorize".to_string(),
                        json!({}),
                    )
                    .await?;
                if let Some(url) = extract_auth_url(&val) {
                    backend.open_external_url(url.to_string()).await?;
                    Ok(true)
                } else {
                    Ok(false)
                }
            },
            move |res: Result<bool, lapis_engine::EngineError>, cx| match res {
                Ok(opened) => {
                    let msg = if opened {
                        "Opened Google Drive authorization in your browser"
                    } else {
                        "Google Drive authorization triggered"
                    };
                    state.update(cx, |s, cx| {
                        s.refresh_sync(cx);
                        s.push_toast(msg, ToastTone::Success, cx);
                    });
                    let _ = win.update(cx, |_, w, cx| (on_close)(w, cx));
                }
                Err(err) => {
                    let _ = weak.update(cx, |t, cx| {
                        t.authorizing = false;
                        t.error = Some(err.message);
                        cx.notify();
                    });
                }
            },
        );
    }

    fn render_kind_chips(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().gap(px(8.0));
        for (idx, kind) in RemoteBackendKind::ALL.iter().copied().enumerate() {
            let (selected, (label, _, icon)) = (self.kind == kind, kind.meta());
            row = row.child(
                div()
                    .id(("remote-kind-chip", idx))
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .px(px(11.0))
                    .py(px(7.0))
                    .rounded(px(8.0))
                    .border_1()
                    .cursor_pointer()
                    .border_color(if selected {
                        theme.colors.primary
                    } else {
                        theme.colors.border
                    })
                    .bg(if selected {
                        theme.colors.primary.opacity(0.14)
                    } else {
                        theme.colors.muted
                    })
                    .hover(|s| s.border_color(theme.colors.primary.opacity(0.7)))
                    .child(icon.with_size(px(14.0)).text_color(if selected {
                        theme.colors.primary
                    } else {
                        theme.colors.muted_foreground
                    }))
                    .child(
                        div()
                            .text_xs()
                            .when(selected, |d| d.font_semibold())
                            .text_color(theme.colors.foreground)
                            .child(label),
                    )
                    .on_click(cx.listener(move |this, _, w, cx| this.select_kind(kind, w, cx))),
            );
        }
        row
    }

    fn render_backend_fields(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        match self.kind {
            RemoteBackendKind::Fs => div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("Folder Path (Local or Mapped NAS)"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(&self.fs_path_input).cleanable(false)),
                        )
                        .child(
                            Button::new("add-remote-browse")
                                .outline()
                                .with_size(Size::Small)
                                .icon(Icon::new(IconName::Folder))
                                .label("Browse…")
                                .on_click(cx.listener(|this, _, w, cx| this.browse_folder(w, cx))),
                        ),
                ),
            RemoteBackendKind::Webdav => div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(field_row(
                    "WebDAV Endpoint URL",
                    &self.webdav_endpoint_input,
                    false,
                    theme,
                ))
                .child(field_row("Username", &self.webdav_user_input, false, theme))
                .child(field_row("Password", &self.webdav_pass_input, true, theme)),
            RemoteBackendKind::S3 => div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(field_row(
                    "Endpoint URL (optional for AWS)",
                    &self.s3_endpoint_input,
                    false,
                    theme,
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(10.0))
                        .child(div().flex_1().min_w_0().child(field_row(
                            "Bucket",
                            &self.s3_bucket_input,
                            false,
                            theme,
                        )))
                        .child(div().w(px(160.0)).child(field_row(
                            "Region",
                            &self.s3_region_input,
                            false,
                            theme,
                        ))),
                )
                .child(field_row(
                    "Access Key ID",
                    &self.s3_access_key_input,
                    false,
                    theme,
                ))
                .child(field_row(
                    "Secret Access Key",
                    &self.s3_secret_key_input,
                    true,
                    theme,
                )),
            RemoteBackendKind::Gdrive => {
                let (color, title, body) = match self.oauth_providers {
                    Some(p) if p.gdrive => (
                        theme.colors.info,
                        "Built-in Google Drive OAuth configured",
                        "This build includes a Google Drive OAuth client ID. After adding, click Authorize to sign in via your browser.",
                    ),
                    Some(_) => (
                        theme.colors.warning,
                        "No built-in Google Drive client ID",
                        "This build has no bundled client ID. Provide your own OAuth Client ID under Advanced before authorizing.",
                    ),
                    None => (
                        theme.colors.muted_foreground,
                        "Checking OAuth status…",
                        "Querying build-time Google Drive OAuth configuration.",
                    ),
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .p(px(12.0))
                            .rounded(px(10.0))
                            .border_1()
                            .border_color(color.opacity(0.35))
                            .bg(color.opacity(0.08))
                            .flex()
                            .items_start()
                            .gap(px(10.0))
                            .child(
                                Icon::new(IconName::Info)
                                    .with_size(px(16.0))
                                    .text_color(color),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(theme.colors.foreground)
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.colors.muted_foreground)
                                            .child(body),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("gdrive-adv-toggle")
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .child(
                                Icon::new(if self.gdrive_advanced_open {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .with_size(px(14.0))
                                .text_color(theme.colors.muted_foreground),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child("Advanced: custom OAuth Client ID override"),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.gdrive_advanced_open = !this.gdrive_advanced_open;
                                cx.notify();
                            })),
                    )
                    .when(self.gdrive_advanced_open, |d| {
                        d.child(field_row(
                            "OAuth Client ID (optional)",
                            &self.gdrive_client_id_input,
                            false,
                            theme,
                        ))
                    })
            }
        }
    }

    fn render_footer(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let on_cancel = self.on_close.clone();
        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(20.0))
            .py(px(14.0))
            .border_t_1()
            .border_color(theme.colors.border);
        if self.added_gdrive.is_some() {
            return footer
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("You can also authorize later from Sync settings."),
                )
                .child(
                    Button::new("add-remote-done")
                        .secondary()
                        .with_size(Size::Small)
                        .label("Done")
                        .on_click(move |_, w, cx| (on_cancel)(w, cx)),
                );
        }
        footer
            .child(
                Button::new("add-remote-cancel")
                    .ghost()
                    .with_size(Size::Small)
                    .label("Cancel")
                    .on_click(move |_, w, cx| (on_cancel)(w, cx)),
            )
            .child(
                Button::new("add-remote-submit")
                    .primary()
                    .with_size(Size::Small)
                    .loading(self.submitting)
                    .disabled(self.submitting)
                    .icon(Icon::new(IconName::Check))
                    .label("Add Remote")
                    .on_click(cx.listener(|this, _, w, cx| this.submit(w, cx))),
            )
    }
}

impl Render for AddRemoteDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (body, on_backdrop, on_close_btn) = (
            if let Some((_, ref remote_name)) = self.added_gdrive {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .p(px(16.0))
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(theme.colors.success.opacity(0.4))
                    .bg(theme.colors.success.opacity(0.08))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                Icon::new(IconName::Check)
                                    .with_size(px(16.0))
                                    .text_color(theme.colors.success),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(theme.colors.foreground)
                                    .child(format!("Added \"{remote_name}\"")),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(
                                "Authorize Google Drive in your browser to grant save sync access.",
                            ),
                    )
                    .child(
                        div().flex().items_center().gap(px(8.0)).child(
                            Button::new("gdrive-auth-now")
                                .primary()
                                .with_size(Size::Small)
                                .loading(self.authorizing)
                                .disabled(self.authorizing)
                                .icon(Icon::new(IconName::ExternalLink))
                                .label("Authorize Google Drive")
                                .on_click(
                                    cx.listener(|this, _, w, cx| this.authorize_gdrive(w, cx)),
                                ),
                        ),
                    )
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child("Storage Backend"),
                            )
                            .child(self.render_kind_chips(&theme, cx)),
                    )
                    .child(field_row("Remote Name", &self.name_input, false, &theme))
                    .child(self.render_backend_fields(&theme, cx))
            },
            self.on_close.clone(),
            self.on_close.clone(),
        );
        let header = div().flex().items_center().justify_between().px(px(20.0)).py(px(16.0)).border_b_1().border_color(theme.colors.border)
            .child(div().flex().items_center().gap(px(10.0)).child(Icon::new(LapisIcon::ServerNode).with_size(px(18.0)).text_color(theme.colors.primary))
                .child(div().flex().flex_col().gap(px(2.0)).child(div().text_base().font_semibold().text_color(theme.colors.foreground).child("Add Sync Remote"))
                    .child(div().text_xs().text_color(theme.colors.muted_foreground).child("Connect a folder, WebDAV, S3-compatible bucket, or Google Drive."))))
            .child(Button::new("add-remote-close").ghost().with_size(Size::XSmall).icon(Icon::new(IconName::Close)).on_click(move |_, w, cx| (on_close_btn)(w, cx)));
        let modal = div()
            .id("add-remote-modal")
            .w(px(580.0))
            .max_h(px(640.0))
            .flex()
            .flex_col()
            .rounded(px(14.0))
            .bg(theme.colors.popover)
            .border_1()
            .border_color(theme.colors.border)
            .shadow_lg()
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(header)
            .child(
                div()
                    .id("add-remote-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .p(px(20.0))
                    .child(body),
            )
            .when_some(self.error.clone(), |d, err| {
                d.child(
                    div()
                        .px(px(20.0))
                        .py(px(10.0))
                        .bg(theme.colors.danger.opacity(0.12))
                        .border_t_1()
                        .border_color(theme.colors.danger.opacity(0.35))
                        .text_xs()
                        .text_color(theme.colors.danger)
                        .child(err),
                )
            })
            .child(self.render_footer(&theme, cx));
        div()
            .id("add-remote-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.colors.overlay.opacity(0.68))
            .on_click(move |_, w, cx| (on_backdrop)(w, cx))
            .child(modal)
    }
}

fn make_input(
    placeholder: &str,
    masked: bool,
    window: &mut Window,
    cx: &mut Context<AddRemoteDialog>,
) -> Entity<InputState> {
    let ph = placeholder.to_string();
    cx.new(|cx| {
        let mut input = InputState::new(window, cx);
        input.set_placeholder(ph, window, cx);
        if masked {
            input.set_masked(true, window, cx);
        }
        input
    })
}

fn field_row(label: &'static str, input: &Entity<InputState>, masked: bool, theme: &Theme) -> Div {
    let field = if masked {
        Input::new(input).mask_toggle().cleanable(false)
    } else {
        Input::new(input).cleanable(false)
    };
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(field)
}

fn extract_auth_url(value: &Value) -> Option<&str> {
    value
        .get("url")
        .or_else(|| value.get("authUrl"))
        .or_else(|| value.get("authorizationUrl"))
        .and_then(Value::as_str)
        .filter(|s| s.starts_with("https://"))
}
