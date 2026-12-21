//! Media manager dialog: reorder or remove custom screenshots and trailers, add new ones by
//! local path or URL, or reset both lists back to the provider's media.

use std::path::{Path, PathBuf};

use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size, WindowExt,
    alert::Alert,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
};
use lapis_domain::{GameEntity, MediaOverride, ScreenshotOverride, TrailerOverride};
use lapis_engine::{MediaOverrideInput, ScreenshotInput, TrailerInput};
use lapis_launcher_core::GameDetails;

use super::dialogs::{ModalCtx, make_input, modal_footer};
use crate::state::LauncherState;

#[derive(Clone)]
struct ShotDraft {
    full: MediaOverrideInput,
    thumb: Option<MediaOverrideInput>,
    preview: String,
}

#[derive(Clone, Default)]
struct TrailerDraft {
    name: String,
    poster: Option<MediaOverrideInput>,
    preview: Option<String>,
    mp4: String,
    webm: String,
    hls: String,
}

fn stored_path(root: Option<&Path>, path: &str) -> String {
    match root {
        Some(root) => {
            let mut full = root.to_path_buf();
            for part in path.split(['/', '\\']).filter(|p| !p.is_empty()) {
                full.push(part);
            }
            full.to_string_lossy().into_owned()
        }
        None => path.to_owned(),
    }
}

fn preview_of(input: &MediaOverrideInput, root: Option<&Path>) -> String {
    match input {
        MediaOverrideInput::Url { url } => url.clone(),
        MediaOverrideInput::File { source } => source.to_string_lossy().into_owned(),
        MediaOverrideInput::Stored { path } => stored_path(root, path),
        MediaOverrideInput::Keep => String::new(),
    }
}

fn input_from_raw(raw: &str) -> MediaOverrideInput {
    let raw = raw.trim();
    if crate::user_details::is_web_url(raw) {
        MediaOverrideInput::Url {
            url: raw.to_owned(),
        }
    } else {
        MediaOverrideInput::File {
            source: PathBuf::from(raw),
        }
    }
}

fn override_preview(media: &MediaOverride, root: Option<&Path>) -> String {
    preview_of(&crate::user_details::override_to_input(media), root)
}

fn store_shots(details: Option<&GameDetails>) -> Vec<ShotDraft> {
    details
        .map(|d| {
            d.screenshots
                .iter()
                .map(|shot| {
                    let full = input_from_raw(&shot.full);
                    let thumb = (shot.thumb != shot.full).then(|| input_from_raw(&shot.thumb));
                    ShotDraft {
                        full,
                        thumb,
                        preview: shot.thumb.clone(),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

fn store_trailers(details: Option<&GameDetails>) -> Vec<TrailerDraft> {
    details
        .map(|d| {
            d.trailers
                .iter()
                .map(|tr| {
                    let poster = tr
                        .poster
                        .as_deref()
                        .filter(|p| !p.trim().is_empty())
                        .map(input_from_raw);
                    TrailerDraft {
                        name: if tr.name == "Trailer" {
                            String::new()
                        } else {
                            tr.name.clone()
                        },
                        preview: tr.poster.clone(),
                        poster,
                        mp4: tr.mp4.clone().unwrap_or_default(),
                        webm: tr.webm.clone().unwrap_or_default(),
                        hls: tr.hls.clone().unwrap_or_default(),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

fn user_shots(game: &GameEntity, root: Option<&Path>) -> Vec<ShotDraft> {
    game.user
        .screenshots
        .as_ref()
        .map(|list| {
            list.iter()
                .map(|shot| {
                    let full = crate::user_details::override_to_input(&shot.full);
                    let preview = match &shot.thumb {
                        Some(t) => override_preview(t, root),
                        None => preview_of(&full, root),
                    };
                    ShotDraft {
                        full,
                        thumb: shot
                            .thumb
                            .as_ref()
                            .map(crate::user_details::override_to_input),
                        preview,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

fn user_trailers(game: &GameEntity, root: Option<&Path>) -> Vec<TrailerDraft> {
    game.user
        .trailers
        .as_ref()
        .map(|list| {
            list.iter()
                .map(|tr| TrailerDraft {
                    name: tr.name.clone().unwrap_or_default(),
                    poster: tr
                        .poster
                        .as_ref()
                        .map(crate::user_details::override_to_input),
                    preview: tr.poster.as_ref().map(|p| override_preview(p, root)),
                    mp4: tr.mp4.clone().unwrap_or_default(),
                    webm: tr.webm.clone().unwrap_or_default(),
                    hls: tr.hls.clone().unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Modal dialog for managing custom screenshots and trailers.
pub struct MediaManagerDialog {
    ctx: ModalCtx,
    game: GameEntity,
    media_root: Option<PathBuf>,
    shots: Vec<ShotDraft>,
    trailers: Vec<TrailerDraft>,
    source_shots: Vec<ShotDraft>,
    source_trailers: Vec<TrailerDraft>,
    shots_edited: bool,
    trailers_edited: bool,
    shots_cleared: bool,
    trailers_cleared: bool,
    new_shot: Entity<InputState>,
    new_trailer_name: Entity<InputState>,
    new_trailer_poster: Entity<InputState>,
    new_trailer_mp4: Entity<InputState>,
    new_trailer_webm: Entity<InputState>,
    new_trailer_hls: Entity<InputState>,
}

impl MediaManagerDialog {
    pub(super) fn new(
        state: Entity<LauncherState>,
        game: &GameEntity,
        details: Option<&GameDetails>,
        media_root: Option<PathBuf>,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let root = media_root.as_deref();
        let source_shots = store_shots(details);
        let source_trailers = store_trailers(details);
        let shots = if game.user.screenshots.is_some() {
            user_shots(game, root)
        } else {
            source_shots.clone()
        };
        let trailers = if game.user.trailers.is_some() {
            user_trailers(game, root)
        } else {
            source_trailers.clone()
        };
        Self {
            ctx: ModalCtx::new(state, game.id, on_close),
            game: game.clone(),
            media_root,
            shots,
            trailers,
            source_shots,
            source_trailers,
            shots_edited: false,
            trailers_edited: false,
            shots_cleared: false,
            trailers_cleared: false,
            new_shot: make_input("Image path or https:// URL", "", window, cx),
            new_trailer_name: make_input("Trailer name", "", window, cx),
            new_trailer_poster: make_input(
                "Poster path or https:// URL (optional)",
                "",
                window,
                cx,
            ),
            new_trailer_mp4: make_input("MP4 URL (optional)", "", window, cx),
            new_trailer_webm: make_input("WebM URL (optional)", "", window, cx),
            new_trailer_hls: make_input("HLS URL (optional)", "", window, cx),
        }
    }

    fn add_shot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.new_shot.read(cx).value().trim().to_string();
        if raw.is_empty() {
            self.ctx.error = Some("Enter an image path or URL first.".into());
            cx.notify();
            return;
        }
        self.ctx.error = None;
        let full = input_from_raw(&raw);
        self.shots.push(ShotDraft {
            preview: preview_of(&full, self.media_root.as_deref()),
            thumb: None,
            full,
        });
        self.shots_edited = true;
        self.shots_cleared = false;
        self.new_shot
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn add_trailer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = |input: &Entity<InputState>, cx: &mut Context<Self>| {
            input.read(cx).value().trim().to_string()
        };
        let name = read(&self.new_trailer_name, cx);
        let poster_raw = read(&self.new_trailer_poster, cx);
        let mp4 = read(&self.new_trailer_mp4, cx);
        let webm = read(&self.new_trailer_webm, cx);
        let hls = read(&self.new_trailer_hls, cx);
        if mp4.is_empty() && webm.is_empty() && hls.is_empty() {
            self.ctx.error = Some("A trailer needs at least one stream URL.".into());
            cx.notify();
            return;
        }
        self.ctx.error = None;
        let poster = (!poster_raw.is_empty()).then(|| input_from_raw(&poster_raw));
        self.trailers.push(TrailerDraft {
            name,
            preview: poster
                .as_ref()
                .map(|p| preview_of(p, self.media_root.as_deref())),
            poster,
            mp4,
            webm,
            hls,
        });
        self.trailers_edited = true;
        self.trailers_cleared = false;
        for input in [
            &self.new_trailer_name,
            &self.new_trailer_poster,
            &self.new_trailer_mp4,
            &self.new_trailer_webm,
            &self.new_trailer_hls,
        ] {
            input.update(cx, |i, cx| i.set_value("", window, cx));
        }
        cx.notify();
    }

    fn original_shots(&self) -> Option<Vec<ScreenshotInput>> {
        self.game
            .user
            .screenshots
            .as_ref()
            .map(|list| list.iter().map(shot_to_input).collect())
    }

    fn original_trailers(&self) -> Option<Vec<TrailerInput>> {
        self.game
            .user
            .trailers
            .as_ref()
            .map(|list| list.iter().map(trailer_to_input).collect())
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        let screenshots = if self.shots_cleared {
            None
        } else if self.shots_edited {
            Some(
                self.shots
                    .iter()
                    .map(|d| ScreenshotInput {
                        full: d.full.clone(),
                        thumb: d.thumb.clone(),
                    })
                    .collect(),
            )
        } else {
            self.original_shots()
        };
        let trailers = if self.trailers_cleared {
            None
        } else if self.trailers_edited {
            Some(
                self.trailers
                    .iter()
                    .map(|d| TrailerInput {
                        name: (!d.name.trim().is_empty()).then(|| d.name.trim().to_owned()),
                        poster: d.poster.clone(),
                        mp4: (!d.mp4.trim().is_empty()).then(|| d.mp4.trim().to_owned()),
                        webm: (!d.webm.trim().is_empty()).then(|| d.webm.trim().to_owned()),
                        hls: (!d.hls.trim().is_empty()).then(|| d.hls.trim().to_owned()),
                    })
                    .collect(),
            )
        } else {
            self.original_trailers()
        };
        let mut input = crate::user_details::user_details_input(&self.game);
        input.screenshots = screenshots;
        input.trailers = trailers;
        let backend = self.ctx.state.read(cx).backend.clone();
        let game_id = self.ctx.game_id;
        self.ctx.run_op(
            window,
            cx,
            "Media updated",
            "Media update failed",
            false,
            |d| &mut d.ctx,
            async move { backend.set_user_details(game_id, input).await },
        );
    }
}

fn shot_to_input(shot: &ScreenshotOverride) -> ScreenshotInput {
    crate::user_details::shot_override_to_input(shot)
}

fn trailer_to_input(trailer: &TrailerOverride) -> TrailerInput {
    crate::user_details::trailer_override_to_input(trailer)
}

impl Render for MediaManagerDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (fg, muted, border) = (
            theme.colors.foreground,
            theme.colors.muted_foreground,
            theme.colors.border,
        );
        let busy = self.ctx.busy;
        let mut body = div().flex().flex_col().gap(px(14.0));

        // Screenshots section.
        let mut shots_box = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_sm()
                            .text_color(fg)
                            .child(format!("Screenshots ({})", self.shots.len())),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .when(self.shots_cleared, |r| {
                                r.child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.colors.warning)
                                        .child("Resets to store on save"),
                                )
                            })
                            .child(
                                Button::new("mm-shots-reset")
                                    .outline()
                                    .xsmall()
                                    .disabled(busy)
                                    .label(if self.shots_cleared {
                                        "Reset pending"
                                    } else {
                                        "Reset to store"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.shots = this.source_shots.clone();
                                        this.shots_cleared = true;
                                        this.shots_edited = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        if self.shots.is_empty() {
            shots_box = shots_box.child(div().text_xs().text_color(muted).child("No screenshots."));
        }
        for (i, shot) in self.shots.iter().cloned().enumerate() {
            let label = match &shot.full {
                MediaOverrideInput::Url { url } => format!("URL · {url}"),
                MediaOverrideInput::File { source } => {
                    format!("File · {}", source.to_string_lossy())
                }
                MediaOverrideInput::Stored { .. } => format!("Stored · {}", shot.preview),
                MediaOverrideInput::Keep => "Keep".to_string(),
            };
            shots_box = shots_box.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(7.0))
                    .bg(theme.colors.background)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(fg)
                            .truncate()
                            .child(format!("#{} · {label}", i + 1)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                Button::new(("mm-shot-up", i))
                                    .ghost()
                                    .xsmall()
                                    .disabled(busy || i == 0)
                                    .label("↑")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if i > 0 {
                                            this.shots.swap(i - 1, i);
                                            this.shots_edited = true;
                                            this.shots_cleared = false;
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                Button::new(("mm-shot-down", i))
                                    .ghost()
                                    .xsmall()
                                    .disabled(busy || i + 1 >= self.shots.len())
                                    .label("↓")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if i + 1 < this.shots.len() {
                                            this.shots.swap(i, i + 1);
                                            this.shots_edited = true;
                                            this.shots_cleared = false;
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                Button::new(("mm-shot-remove", i))
                                    .ghost()
                                    .xsmall()
                                    .disabled(busy)
                                    .label("Remove")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if i < this.shots.len() {
                                            this.shots.remove(i);
                                        }
                                        this.shots_edited = true;
                                        this.shots_cleared = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }
        shots_box = shots_box.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .pt(px(4.0))
                .child(div().flex_1().child(Input::new(&self.new_shot)))
                .child(
                    Button::new("mm-shot-add")
                        .outline()
                        .small()
                        .disabled(busy)
                        .label("Add screenshot")
                        .on_click(cx.listener(|this, _, w, cx| this.add_shot(w, cx))),
                ),
        );
        body = body.child(shots_box);

        // Trailers section.
        let mut trailers_box = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_sm()
                            .text_color(fg)
                            .child(format!("Trailers ({})", self.trailers.len())),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .when(self.trailers_cleared, |r| {
                                r.child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.colors.warning)
                                        .child("Resets to store on save"),
                                )
                            })
                            .child(
                                Button::new("mm-trailers-reset")
                                    .outline()
                                    .xsmall()
                                    .disabled(busy)
                                    .label(if self.trailers_cleared {
                                        "Reset pending"
                                    } else {
                                        "Reset to store"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.trailers = this.source_trailers.clone();
                                        this.trailers_cleared = true;
                                        this.trailers_edited = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        if self.trailers.is_empty() {
            trailers_box =
                trailers_box.child(div().text_xs().text_color(muted).child("No trailers."));
        }
        for (i, trailer) in self.trailers.iter().cloned().enumerate() {
            let name = if trailer.name.trim().is_empty() {
                format!("Trailer #{}", i + 1)
            } else {
                trailer.name.clone()
            };
            let mut streams: Vec<&str> = Vec::new();
            if !trailer.mp4.trim().is_empty() {
                streams.push("MP4");
            }
            if !trailer.webm.trim().is_empty() {
                streams.push("WebM");
            }
            if !trailer.hls.trim().is_empty() {
                streams.push("HLS");
            }
            let meta = format!(
                "{name} · {} · poster: {}",
                if streams.is_empty() {
                    "no streams".to_string()
                } else {
                    streams.join(" / ")
                },
                trailer.preview.as_deref().unwrap_or("none"),
            );
            trailers_box = trailers_box.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(7.0))
                    .bg(theme.colors.background)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(fg)
                            .truncate()
                            .child(meta),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                Button::new(("mm-trailer-up", i))
                                    .ghost()
                                    .xsmall()
                                    .disabled(busy || i == 0)
                                    .label("↑")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if i > 0 {
                                            this.trailers.swap(i - 1, i);
                                            this.trailers_edited = true;
                                            this.trailers_cleared = false;
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                Button::new(("mm-trailer-down", i))
                                    .ghost()
                                    .xsmall()
                                    .disabled(busy || i + 1 >= self.trailers.len())
                                    .label("↓")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if i + 1 < this.trailers.len() {
                                            this.trailers.swap(i, i + 1);
                                            this.trailers_edited = true;
                                            this.trailers_cleared = false;
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                Button::new(("mm-trailer-remove", i))
                                    .ghost()
                                    .xsmall()
                                    .disabled(busy)
                                    .label("Remove")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if i < this.trailers.len() {
                                            this.trailers.remove(i);
                                        }
                                        this.trailers_edited = true;
                                        this.trailers_cleared = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }
        trailers_box = trailers_box
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .pt(px(4.0))
                    .child(Input::new(&self.new_trailer_name))
                    .child(Input::new(&self.new_trailer_poster))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().flex_1().child(Input::new(&self.new_trailer_mp4)))
                            .child(div().flex_1().child(Input::new(&self.new_trailer_webm)))
                            .child(div().flex_1().child(Input::new(&self.new_trailer_hls))),
                    )
                    .child(
                        div().flex().justify_end().child(
                            Button::new("mm-trailer-add")
                                .outline()
                                .small()
                                .disabled(busy)
                                .label("Add trailer")
                                .on_click(cx.listener(|this, _, w, cx| this.add_trailer(w, cx))),
                        ),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("Custom lists replace the store's media. Trailers only link to stream URLs; nothing is downloaded."),
            );
        body = body.child(trailers_box);

        let footer = modal_footer(
            "mm-cancel",
            "mm-save",
            if busy { "Saving…" } else { "Save Media" },
            false,
            busy,
            false,
            self.ctx.on_close.clone(),
            cx.listener(|this, _, w, cx| this.save(w, cx)),
        );
        div()
            .id("media-manager")
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().max_h(px(460.0)).overflow_y_scrollbar().child(body))
            .when_some(self.ctx.error.as_deref(), |d, msg| {
                d.child(Alert::error("media-manager-error", msg.to_string()).with_size(Size::Small))
            })
            .child(footer)
    }
}

impl super::GameDetailView {
    pub(super) fn open_media_manager_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let details = self.details.clone();
        let media_root = self.state.read(cx).backend.media_root();
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            MediaManagerDialog::new(
                state,
                &game,
                details.as_ref(),
                media_root,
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
                .title("Media Manager")
                .w(px(720.0))
                .child(dlg.clone())
        });
    }
}
