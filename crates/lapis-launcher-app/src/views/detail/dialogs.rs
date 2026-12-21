//! Obsidian-themed modal dialogs for editing game details and binding an emulator to a game.

use std::{path::PathBuf, rc::Rc};

use gpui::{
    AnyElement, App, AppContext, ClickEvent, Context, Entity, FontWeight, Hsla, InteractiveElement,
    IntoElement, ParentElement, PathPromptOptions, Render, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size,
    alert::Alert,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_domain::GameEntity;
use lapis_engine::EngineError;
use lapis_launcher_core::EmulatorStatus;
use uuid::Uuid;

use crate::{
    runtime::spawn_with_result,
    state::{LauncherState, Route, ToastTone},
    widgets::{LapisIcon, status_pill},
};

pub(super) type CloseCb = Rc<dyn Fn(&mut Window, &mut App)>;

pub(super) struct ModalCtx {
    pub(super) state: Entity<LauncherState>,
    pub(super) game_id: Uuid,
    pub(super) busy: bool,
    pub(super) error: Option<String>,
    pub(super) on_close: CloseCb,
}

impl ModalCtx {
    pub(super) fn new(
        state: Entity<LauncherState>,
        game_id: Uuid,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            game_id,
            busy: false,
            error: None,
            on_close: Rc::new(on_close),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_op<T: 'static, R: Send + 'static>(
        &mut self,
        window: &mut Window,
        cx: &mut Context<T>,
        ok_msg: impl Into<String>,
        err_prefix: &'static str,
        nav_library: bool,
        modal_of: fn(&mut T) -> &mut ModalCtx,
        fut: impl std::future::Future<Output = Result<R, EngineError>> + Send + 'static,
    ) {
        self.busy = true;
        self.error = None;
        cx.notify();
        let (state, on_close, weak, win) = (
            self.state.clone(),
            self.on_close.clone(),
            cx.entity().downgrade(),
            window.window_handle(),
        );
        let ok_msg = ok_msg.into();
        spawn_with_result(cx, fut, move |res, cx| match res {
            Ok(_) => {
                state.update(cx, |s, cx| {
                    s.refresh_games(cx);
                    s.push_toast(ok_msg, ToastTone::Success, cx);
                    if nav_library {
                        s.navigate(Route::Library, cx);
                    }
                });
                let _ = cx.update_window(win, |_, w, cx| (on_close)(w, cx));
            }
            Err(err) => {
                let msg = err.message;
                let _ = weak.update(cx, |t, cx| {
                    let m = modal_of(t);
                    m.busy = false;
                    m.error = Some(msg.clone());
                    cx.notify();
                });
                state.update(cx, |s, cx| {
                    s.push_toast(format!("{err_prefix}: {msg}"), ToastTone::Error, cx)
                });
            }
        });
    }
}

/// Modal dialog for editing a game's title, install directory, and canonical store link.
pub struct EditGameDialog {
    ctx: ModalCtx,
    orig_title: String,
    orig_dir: String,
    orig_canonical: String,
    title_input: Entity<InputState>,
    dir_input: Entity<InputState>,
    canonical_input: Entity<InputState>,
}

impl EditGameDialog {
    /// Creates an [`EditGameDialog`] pre-populated with `game`'s current metadata.
    pub fn new(
        state: Entity<LauncherState>,
        game: &GameEntity,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let orig_title = game.title.clone();
        let orig_dir = game
            .install_dir
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let orig_canonical = game.canonical_id.to_string();
        Self {
            ctx: ModalCtx::new(state, game.id, on_close),
            title_input: make_input("Game title", &orig_title, window, cx),
            dir_input: make_input("C:\\Games\\Title", &orig_dir, window, cx),
            canonical_input: make_input("e.g. steam:504230", &orig_canonical, window, cx),
            orig_title,
            orig_dir,
            orig_canonical,
        }
    }

    fn browse_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select game install folder".into()),
        });
        let dir_input = self.dir_input.clone();
        cx.spawn_in(window, async move |_, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let text = path.to_string_lossy().into_owned();
            let _ = cx.update(|w, cx| dir_input.update(cx, |i, cx| i.set_value(text, w, cx)));
        })
        .detach();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        let (title, dir, cid) = (
            self.title_input.read(cx).value().trim().to_string(),
            self.dir_input.read(cx).value().trim().to_string(),
            self.canonical_input.read(cx).value().trim().to_string(),
        );
        if title.is_empty() {
            self.ctx.error = Some("Title cannot be empty.".into());
            cx.notify();
            return;
        }
        let title_chg = (title != self.orig_title).then_some(title);
        let dir_chg = (dir != self.orig_dir).then(|| (!dir.is_empty()).then(|| PathBuf::from(dir)));
        let cid_chg = (!cid.is_empty() && cid != self.orig_canonical).then_some(cid);
        if title_chg.is_none() && dir_chg.is_none() && cid_chg.is_none() {
            (self.ctx.on_close)(window, cx);
            return;
        }
        let (backend, game_id) = (self.ctx.state.read(cx).backend.clone(), self.ctx.game_id);
        self.ctx.run_op(
            window,
            cx,
            "Game details updated",
            "Save failed",
            false,
            |d| &mut d.ctx,
            async move {
                if let Some(t) = title_chg {
                    backend.set_title(game_id, t).await?;
                }
                if let Some(d) = dir_chg {
                    backend.set_install_dir(game_id, d).await?;
                }
                if let Some(c) = cid_chg {
                    backend.relink_game(game_id, c).await?;
                }
                Ok(())
            },
        );
    }
}

impl Render for EditGameDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let body = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(labeled("Title", Input::new(&self.title_input), &theme))
            .child(labeled(
                "Install Directory",
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1().child(Input::new(&self.dir_input)))
                    .child(
                        Button::new("edit-game-browse")
                            .outline()
                            .disabled(self.ctx.busy)
                            .label("Browse…")
                            .on_click(cx.listener(|this, _, w, cx| this.browse_dir(w, cx))),
                    ),
                &theme,
            ))
            .child(labeled(
                "Canonical Store ID (optional relink)",
                Input::new(&self.canonical_input),
                &theme,
            ));
        let footer = modal_footer(
            "edit-game-cancel",
            "edit-game-save",
            if self.ctx.busy { "Saving…" } else { "Save" },
            false,
            self.ctx.busy,
            false,
            self.ctx.on_close.clone(),
            cx.listener(|this, _, w, cx| this.save(w, cx)),
        );
        modal_shell(
            "edit-game",
            520.0,
            "Edit Game Details",
            LapisIcon::Cartridge,
            theme.colors.primary,
            &self.ctx,
            body,
            footer,
            &theme,
        )
    }
}

/// Modal dialog for selecting an installed Steam emulator extension and App ID for a game.
pub struct EmulatorBindDialog {
    ctx: ModalCtx,
    status: EmulatorStatus,
    selected_id: Option<String>,
    app_id_input: Entity<InputState>,
}

impl EmulatorBindDialog {
    /// Creates an [`EmulatorBindDialog`] from `status`, pre-filling the active or suggested App ID.
    pub fn new(
        state: Entity<LauncherState>,
        game_id: Uuid,
        status: EmulatorStatus,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected_id = status
            .binding
            .as_ref()
            .map(|b| b.extension_id.clone())
            .filter(|id| status.candidates.iter().any(|c| c.id == *id))
            .or_else(|| {
                status
                    .candidates
                    .iter()
                    .find(|c| c.usable)
                    .map(|c| c.id.clone())
            })
            .or_else(|| status.candidates.first().map(|c| c.id.clone()));
        let app_id = status
            .binding
            .as_ref()
            .and_then(|b| b.app_id.as_deref())
            .or(status.suggested_app_id.as_deref())
            .unwrap_or("");
        Self {
            ctx: ModalCtx::new(state, game_id, on_close),
            app_id_input: make_input("e.g. 504230", app_id, window, cx),
            status,
            selected_id,
        }
    }

    fn bind(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        let Some(ext_id) = self.selected_id.clone() else {
            self.ctx.error = Some("Select an emulator candidate first.".into());
            cx.notify();
            return;
        };
        let app_id = self.app_id_input.read(cx).value().trim().to_string();
        if app_id.is_empty() {
            self.ctx.error = Some("Enter a Steam App ID.".into());
            cx.notify();
            return;
        }
        let (backend, game_id) = (self.ctx.state.read(cx).backend.clone(), self.ctx.game_id);
        self.ctx.run_op(
            window,
            cx,
            "Emulator bound",
            "Bind failed",
            false,
            |d| &mut d.ctx,
            async move {
                backend
                    .bind_emulator(game_id, ext_id, app_id, true, None)
                    .await
            },
        );
    }
}

impl Render for EmulatorBindDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let cand_list = if self.status.candidates.is_empty() {
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child("No emulator extensions installed.")
        } else {
            div().flex().flex_col().gap(px(8.0)).children(
                self.status.candidates.iter().enumerate().map(|(i, c)| {
                    let (selected, id) = (
                        self.selected_id.as_deref() == Some(c.id.as_str()),
                        c.id.clone(),
                    );
                    let (badge, color) = if c.usable {
                        ("Ready", theme.colors.success)
                    } else if !c.enabled {
                        ("Disabled", theme.colors.warning)
                    } else {
                        ("Unavailable", theme.colors.danger)
                    };
                    div()
                        .id(("emu-cand", i))
                        .p(px(10.0))
                        .rounded(px(8.0))
                        .border_1()
                        .cursor_pointer()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .border_color(if selected {
                            theme.colors.primary
                        } else {
                            theme.colors.border
                        })
                        .bg(if selected {
                            theme.colors.primary.opacity(0.12)
                        } else {
                            theme.colors.secondary.opacity(0.45)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected_id = Some(id.clone());
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(theme.colors.foreground)
                                        .child(format!("{} v{}", c.display_name, c.version)),
                                )
                                .child(status_pill(badge, color)),
                        )
                        .when_some(c.problem.clone(), |d, prob| {
                            d.child(div().text_xs().text_color(theme.colors.warning).child(prob))
                        })
                }),
            )
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(labeled("Emulator Package", cand_list, &theme))
            .child(labeled(
                "Steam App ID",
                Input::new(&self.app_id_input),
                &theme,
            ))
            .when_some(self.status.scan_error.as_ref(), |d, err| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.warning)
                        .child(err.message.clone()),
                )
            });
        let footer = modal_footer(
            "emu-bind-cancel",
            "emu-bind-submit",
            if self.ctx.busy {
                "Binding…"
            } else {
                "Bind Emulator"
            },
            false,
            self.ctx.busy,
            self.selected_id.is_none(),
            self.ctx.on_close.clone(),
            cx.listener(|this, _, w, cx| this.bind(w, cx)),
        );
        div()
            .id("emu-bind")
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().max_h(px(420.0)).overflow_y_scrollbar().child(body))
            .when_some(self.ctx.error.as_deref(), |d, msg| {
                d.child(Alert::error("emu-bind-error", msg.to_string()).with_size(Size::Small))
            })
            .child(footer)
    }
}

pub(super) fn make_input<V: 'static>(
    ph: &str,
    init: &str,
    w: &mut Window,
    cx: &mut Context<V>,
) -> Entity<InputState> {
    let (ph, init) = (ph.to_owned(), init.to_owned());
    cx.new(|cx| {
        let mut i = InputState::new(w, cx);
        i.set_placeholder(ph, w, cx);
        if !init.is_empty() {
            i.set_value(init, w, cx);
        }
        i
    })
}

pub(super) fn labeled(
    label: &'static str,
    control: impl IntoElement,
    theme: &Theme,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(control)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn modal_footer(
    cancel_id: &'static str,
    ok_id: &'static str,
    ok_label: &'static str,
    danger: bool,
    busy: bool,
    ok_disabled: bool,
    on_close: CloseCb,
    on_ok: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let ok = Button::new(ok_id)
        .loading(busy)
        .disabled(busy || ok_disabled)
        .label(ok_label)
        .on_click(on_ok);
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(8.0))
        .child(
            Button::new(cancel_id)
                .ghost()
                .disabled(busy)
                .label("Cancel")
                .on_click(move |_, w, cx| (on_close)(w, cx)),
        )
        .child(if danger { ok.danger() } else { ok.primary() })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn modal_shell(
    id: &'static str,
    width: f32,
    title: &'static str,
    icon: LapisIcon,
    accent: Hsla,
    ctx: &ModalCtx,
    body: impl IntoElement,
    footer: AnyElement,
    theme: &Theme,
) -> AnyElement {
    let (busy, on_close, close_btn) = (ctx.busy, ctx.on_close.clone(), ctx.on_close.clone());
    let modal = div()
        .id((id, 1usize))
        .w(px(width))
        .max_h(px(620.0))
        .flex()
        .flex_col()
        .rounded(px(14.0))
        .bg(theme.colors.popover)
        .border_1()
        .border_color(theme.colors.border)
        .shadow_lg()
        .overflow_hidden()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(20.0))
                .py(px(14.0))
                .border_b_1()
                .border_color(theme.colors.border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(Icon::new(icon).with_size(px(18.0)).text_color(accent))
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.colors.foreground)
                                .child(title),
                        ),
                )
                .child(
                    Button::new((id, 2usize))
                        .ghost()
                        .xsmall()
                        .disabled(busy)
                        .icon(Icon::new(IconName::Close))
                        .on_click(move |_, w, cx| (close_btn)(w, cx)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .p(px(20.0))
                .child(body),
        )
        .when_some(ctx.error.as_deref(), |d, msg| {
            d.child(
                div()
                    .mx(px(20.0))
                    .mb(px(8.0))
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(8.0))
                    .bg(theme.colors.danger.opacity(0.14))
                    .border_1()
                    .border_color(theme.colors.danger.opacity(0.4))
                    .text_xs()
                    .text_color(theme.colors.danger)
                    .child(msg.to_string()),
            )
        })
        .child(
            div()
                .px(px(20.0))
                .py(px(14.0))
                .border_t_1()
                .border_color(theme.colors.border)
                .child(footer),
        );
    div()
        .id((id, 0usize))
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme.colors.overlay.opacity(0.72))
        .on_click(move |_, w, cx| {
            if !busy {
                (on_close)(w, cx);
            }
        })
        .child(modal)
        .into_any_element()
}
