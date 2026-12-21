//! Per-game artwork picker dialog: cover, hero/background, logo and icon from a local file
//! or an https URL, or reset back to the provider's artwork.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, PathPromptOptions, Render, Styled, StyledImage, Window, div, img,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size, WindowExt,
    alert::Alert,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
};
use lapis_domain::GameEntity;
use lapis_engine::MediaOverrideInput;

use super::GameDetailView;
use super::dialogs::{ModalCtx, make_input, modal_footer};
use crate::image_cache::CachedImage;
use crate::state::LauncherState;

const SLOTS: [(&str, &str); 5] = [
    ("Cover", "Poster art shown on cards and the library."),
    ("Hero / Background", "Wide banner behind the game header."),
    (
        "Logo",
        "Transparent game logo; fallback title when a game has no capsule.",
    ),
    ("Icon", "Small square icon used in lists and Discord."),
    (
        "Capsule",
        "616x353 landscape capsule with the title logo (Home, game headers, library rows).",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotMode {
    Keep,
    Set,
    Clear,
}

struct SlotRow {
    label: &'static str,
    hint: &'static str,
    input: Entity<InputState>,
    current: String,
    preview: Option<Arc<gpui::RenderImage>>,
}

/// Modal dialog for picking custom artwork per game.
pub struct ArtworkPickerDialog {
    ctx: ModalCtx,
    game: GameEntity,
    rows: Vec<SlotRow>,
    modes: [SlotMode; 5],
}

impl ArtworkPickerDialog {
    pub(super) fn new(
        state: Entity<LauncherState>,
        game: &GameEntity,
        previews: [Option<Arc<gpui::RenderImage>>; 5],
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let overrides = [
            &game.user.cover,
            &game.user.background,
            &game.user.logo,
            &game.user.icon,
            &game.user.header,
        ];
        let mut rows = Vec::with_capacity(5);
        for (i, (label, hint)) in SLOTS.iter().enumerate() {
            let (initial, current) = match overrides[i] {
                Some(lapis_domain::MediaOverride::Remote { url }) => {
                    (url.clone(), format!("Custom URL: {url}"))
                }
                Some(lapis_domain::MediaOverride::Local { path, .. }) => {
                    (String::new(), format!("Custom file: {path}"))
                }
                None => (String::new(), "Using store artwork".to_string()),
            };
            rows.push(SlotRow {
                label,
                hint,
                input: make_input("Local image path or https:// URL", &initial, window, cx),
                current,
                preview: previews[i].clone(),
            });
        }
        Self {
            ctx: ModalCtx::new(state, game.id, on_close),
            game: game.clone(),
            rows,
            modes: [SlotMode::Keep; 5],
        }
    }

    fn browse(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select artwork image".into()),
        });
        let weak = cx.entity().downgrade();
        cx.spawn_in(window, async move |_, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let text = path.to_string_lossy().into_owned();
            let _ = cx.update(|w, cx| {
                let _ = weak.update(cx, |this, cx| {
                    if let Some(row) = this.rows.get(idx) {
                        row.input
                            .update(cx, |input, cx| input.set_value(text, w, cx));
                    }
                    if let Some(mode) = this.modes.get_mut(idx) {
                        *mode = SlotMode::Set;
                    }
                    cx.notify();
                });
            });
        })
        .detach();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        let mut resolved: Vec<Option<MediaOverrideInput>> = Vec::with_capacity(5);
        for (i, mode) in self.modes.iter().enumerate() {
            match mode {
                SlotMode::Keep => resolved.push(Some(MediaOverrideInput::Keep)),
                SlotMode::Clear => resolved.push(None),
                SlotMode::Set => {
                    let raw = self.rows[i].input.read(cx).value().trim().to_string();
                    if raw.is_empty() {
                        self.ctx.error = Some(format!("{} has no path or URL.", SLOTS[i].0));
                        cx.notify();
                        return;
                    }
                    if crate::user_details::is_web_url(&raw) {
                        resolved.push(Some(MediaOverrideInput::Url { url: raw }));
                    } else {
                        resolved.push(Some(MediaOverrideInput::File {
                            source: PathBuf::from(raw),
                        }));
                    }
                }
            }
        }
        let mut input = crate::user_details::user_details_input(&self.game);
        input.cover = resolved[0].take();
        input.background = resolved[1].take();
        input.logo = resolved[2].take();
        input.icon = resolved[3].take();
        input.header = resolved[4].take();
        let backend = self.ctx.state.read(cx).backend.clone();
        let game_id = self.ctx.game_id;
        self.ctx.run_op(
            window,
            cx,
            "Artwork updated",
            "Artwork update failed",
            false,
            |d| &mut d.ctx,
            async move { backend.set_user_details(game_id, input).await },
        );
    }
}

impl Render for ArtworkPickerDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let busy = self.ctx.busy;
        let row_border = theme.colors.border;
        let mut body = div().flex().flex_col().gap(px(12.0));
        for (i, row) in self.rows.iter().enumerate() {
            let mode = self.modes[i];
            let preview: AnyElement = match &row.preview {
                Some(image) => img(image.clone())
                    .w(px(96.0))
                    .h(px(54.0))
                    .rounded(px(6.0))
                    .object_fit(ObjectFit::Cover)
                    .into_any_element(),
                None => div()
                    .w(px(96.0))
                    .h(px(54.0))
                    .rounded(px(6.0))
                    .bg(theme.colors.secondary)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("No art")
                    .into_any_element(),
            };
            let mode_button = |id: (&'static str, usize), label: &'static str, active: bool| {
                let b = Button::new(id).xsmall().disabled(busy).label(label);
                match (active, id.0 == "art-mode-clear") {
                    (true, true) => b.danger(),
                    (true, false) => b.primary(),
                    _ => b.outline(),
                }
            };
            let status_text = if mode == SlotMode::Clear {
                "Will reset to store artwork on save".to_string()
            } else if mode == SlotMode::Set {
                format!("Will use the input above · {}", row.current)
            } else {
                row.current.clone()
            };
            body = body.child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .p(px(12.0))
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(row_border.opacity(0.0))
                    .hover(move |s| s.border_color(row_border))
                    .bg(theme.colors.secondary.opacity(0.45))
                    .child(preview)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .flex_1()
                            .min_w_0()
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
                                            .child(row.label),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(4.0))
                                            .child(
                                                mode_button(
                                                    ("art-mode-keep", i),
                                                    "Keep",
                                                    mode == SlotMode::Keep,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.modes[i] = SlotMode::Keep;
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                mode_button(
                                                    ("art-mode-set", i),
                                                    "Use input",
                                                    mode == SlotMode::Set,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.modes[i] = SlotMode::Set;
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                mode_button(
                                                    ("art-mode-clear", i),
                                                    "Reset to store",
                                                    mode == SlotMode::Clear,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.modes[i] = SlotMode::Clear;
                                                    cx.notify();
                                                })),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(row.hint),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(div().flex_1().child(Input::new(&row.input)))
                                    .child(
                                        Button::new(("art-browse", i))
                                            .outline()
                                            .small()
                                            .disabled(busy)
                                            .label("Browse…")
                                            .on_click(cx.listener(move |this, _, w, cx| {
                                                this.browse(i, w, cx)
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if mode == SlotMode::Clear {
                                        theme.colors.warning
                                    } else {
                                        theme.colors.muted_foreground
                                    })
                                    .child(status_text),
                            ),
                    ),
            );
        }
        let footer = modal_footer(
            "art-picker-cancel",
            "art-picker-save",
            if busy { "Saving…" } else { "Save Artwork" },
            false,
            busy,
            false,
            self.ctx.on_close.clone(),
            cx.listener(|this, _, w, cx| this.save(w, cx)),
        );
        div()
            .id("art-picker")
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().max_h(px(460.0)).overflow_y_scrollbar().child(body))
            .when_some(self.ctx.error.as_deref(), |d, msg| {
                d.child(Alert::error("art-picker-error", msg.to_string()).with_size(Size::Small))
            })
            .child(footer)
    }
}

pub(super) fn cached_preview(
    art: Option<&lapis_domain::ArtworkImage>,
    cache: &std::collections::HashMap<String, CachedImage>,
) -> Option<Arc<gpui::RenderImage>> {
    let art = art?;
    let key = art
        .local_path
        .as_ref()
        .filter(|p| !p.is_empty())
        .or(art.remote_url.as_ref().filter(|u| !u.is_empty()))?;
    match cache.get(key) {
        Some(CachedImage::Ready(image)) => Some(image.clone()),
        _ => None,
    }
}

impl GameDetailView {
    pub(super) fn open_artwork_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let previews = [
            cached_preview(game.effective.cover.as_ref(), &self.image_cache),
            cached_preview(game.effective.background.as_ref(), &self.image_cache),
            cached_preview(game.effective.logo.as_ref(), &self.image_cache),
            cached_preview(game.effective.icon.as_ref(), &self.image_cache),
            cached_preview(game.effective.header.as_ref(), &self.image_cache),
        ];
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            ArtworkPickerDialog::new(
                state,
                &game,
                previews,
                move |window, cx| {
                    window.close_dialog(cx);
                    let _ = weak.update(cx, |this, cx| {
                        this.reload_all(cx);
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("Artwork Picker")
                .w(px(680.0))
                .child(dlg.clone())
        });
    }
}
