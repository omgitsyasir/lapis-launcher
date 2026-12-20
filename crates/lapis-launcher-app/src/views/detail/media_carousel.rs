//! Shared media carousel (videos first!), lightbox viewer, recessed path bars, and OS icon pills.

use gpui::{
    AnyElement, Context, Div, Hsla, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, IconName, Sizable, Size,
    button::{Button, ButtonVariants},
};
use lapis_launcher_core::GameDetails;

use crate::image_cache::CachedImage;
use crate::views::detail::{GameDetailView, lucide_icon};

/// Unified media item for both Overview strip and enlarged lightbox carousel.
#[derive(Debug, Clone)]
pub enum MediaItem {
    Video {
        title: String,
        thumb: Option<String>,
        /// Stream links in preference order: label (`MP4`, `WebM`, `HLS`) and address.
        links: Vec<(String, String)>,
    },
    Image {
        thumb: String,
        full: String,
    },
}

impl MediaItem {
    pub fn thumb(&self) -> Option<&str> {
        match self {
            Self::Video { thumb, .. } => thumb.as_deref(),
            Self::Image { thumb, .. } => Some(thumb.as_str()),
        }
    }

    pub fn is_video(&self) -> bool {
        matches!(self, Self::Video { .. })
    }

    pub fn stream_links(&self) -> &[(String, String)] {
        match self {
            Self::Video { links, .. } => links.as_slice(),
            Self::Image { .. } => &[],
        }
    }

    pub fn primary_url(&self) -> Option<String> {
        match self {
            Self::Video { links, .. } => links.first().map(|(_, url)| url.clone()),
            Self::Image { full, .. } => Some(full.clone()),
        }
    }

    /// The image that should be decoded lazily when this item is shown in the lightbox.
    pub fn full_source(&self) -> Option<String> {
        match self {
            Self::Video { thumb, .. } => thumb.clone(),
            Self::Image { full, .. } => Some(full.clone()),
        }
    }
}

/// Builds the unified media list with **trailers/videos always first**, followed by screenshots.
pub fn build_media_items(details: &GameDetails) -> Vec<MediaItem> {
    let mut items = Vec::with_capacity(details.trailers.len() + details.screenshots.len());
    for tr in &details.trailers {
        let mut links: Vec<(String, String)> = Vec::new();
        for (label, value) in [
            ("MP4", tr.mp4.as_ref()),
            ("WebM", tr.webm.as_ref()),
            ("HLS", tr.hls.as_ref()),
        ] {
            if let Some(url) = value.filter(|u| !u.trim().is_empty()) {
                links.push((label.to_owned(), url.clone()));
            }
        }
        items.push(MediaItem::Video {
            title: tr.name.clone(),
            thumb: tr.poster.clone(),
            links,
        });
    }
    for shot in &details.screenshots {
        items.push(MediaItem::Image {
            thumb: shot.thumb.clone(),
            full: shot.full.clone(),
        });
    }
    items
}

/// Renders one clickable 16:9 media tile (with play overlay for trailers).
#[allow(clippy::too_many_arguments)]
pub fn render_media_tile(
    item: &MediaItem,
    idx: usize,
    width: f32,
    height: f32,
    view: &GameDetailView,
    border: Hsla,
    bg: Hsla,
    muted: Hsla,
    accent: Hsla,
    id_prefix: &'static str,
    cx: &mut Context<GameDetailView>,
) -> AnyElement {
    let cached = item.thumb().and_then(|u| view.image_cache.get(u));
    let tile = div()
        .id((id_prefix, idx))
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(8.0))
        .overflow_hidden()
        .border_1()
        .border_color(border)
        .bg(bg)
        .cursor_pointer()
        .hover(|s| s.border_color(accent).mt(px(-3.0)).shadow_md())
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_lightbox(idx, cx);
        }));

    let with_img = match cached {
        Some(CachedImage::Ready(r)) => {
            tile.child(img(r.clone()).size_full().object_fit(ObjectFit::Cover))
        }
        _ => tile.child(
            lucide_icon(
                if item.is_video() {
                    "icons/monitor.svg"
                } else {
                    "icons/image.svg"
                },
                22.0,
            )
            .text_color(muted),
        ),
    };

    match item {
        MediaItem::Video { title, .. } => with_img
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(gpui::black().opacity(0.32))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px(36.0))
                            .h(px(36.0))
                            .rounded_full()
                            .bg(gpui::black().opacity(0.76))
                            .border_2()
                            .border_color(accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(accent)
                            .child("▶"),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(6.0))
                    .right(px(6.0))
                    .bottom(px(4.0))
                    .text_xs()
                    .text_color(gpui::white())
                    .truncate()
                    .child(title.clone()),
            )
            .into_any_element(),
        MediaItem::Image { .. } => with_img.into_any_element(),
    }
}

/// Renders the full-screen enlarged media carousel lightbox (with thumbnail strip!).
pub fn render_lightbox(
    view: &GameDetailView,
    items: &[MediaItem],
    active_idx: usize,
    accent: Hsla,
    cx: &mut Context<GameDetailView>,
) -> AnyElement {
    let Some(item) = items.get(active_idx) else {
        return div().into_any_element();
    };
    let theme = cx.theme().clone();
    let total = items.len();
    let stage_src = match item {
        MediaItem::Video { thumb, .. } => thumb.as_deref(),
        MediaItem::Image { full, thumb } => {
            if matches!(
                view.image_cache.get(full.as_str()),
                Some(CachedImage::Ready(_))
            ) {
                Some(full.as_str())
            } else {
                Some(thumb.as_str())
            }
        }
    };
    let cached_stage = stage_src.and_then(|s| view.image_cache.get(s));
    let label = match item {
        MediaItem::Video { title, .. } => {
            format!("{} of {total} · Trailer: {title}", active_idx + 1)
        }
        MediaItem::Image { .. } => format!("{} of {total} · Screenshot", active_idx + 1),
    };
    let ext_url = item.primary_url();
    let zoom = view.lightbox_zoom.clamp(1.0, 4.0);
    let pan = view.lightbox_pan;
    let stage_img: AnyElement = match cached_stage {
        Some(CachedImage::Ready(r)) => div()
            .relative()
            .left(px(pan.0))
            .top(px(pan.1))
            .w(px(960.0 * zoom))
            .h(px(540.0 * zoom))
            .flex_shrink_0()
            .child(img(r.clone()).size_full().object_fit(ObjectFit::Contain))
            .into_any_element(),
        _ => lucide_icon("icons/monitor.svg", 36.0)
            .text_color(theme.colors.muted_foreground)
            .into_any_element(),
    };
    let mut zoom_bar = div()
        .absolute()
        .bottom(px(8.0))
        .right(px(10.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            Button::new("lb-zoom-out")
                .outline()
                .with_size(Size::XSmall)
                .label("−")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_lightbox_zoom(this.lightbox_zoom - 0.25, cx)
                })),
        )
        .child(
            div()
                .px(px(4.0))
                .text_xs()
                .text_color(theme.colors.foreground)
                .child(format!("{:.0}%", zoom * 100.0)),
        )
        .child(
            Button::new("lb-zoom-in")
                .outline()
                .with_size(Size::XSmall)
                .label("+")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_lightbox_zoom(this.lightbox_zoom + 0.25, cx)
                })),
        )
        .child(
            Button::new("lb-zoom-reset")
                .ghost()
                .with_size(Size::XSmall)
                .label("Reset")
                .on_click(cx.listener(|this, _, _, cx| this.set_lightbox_zoom(1.0, cx))),
        );
    if zoom > 1.0 {
        zoom_bar = zoom_bar
            .child(
                Button::new("lb-pan-left")
                    .outline()
                    .with_size(Size::XSmall)
                    .label("←")
                    .on_click(cx.listener(|this, _, _, cx| this.pan_lightbox(-60.0, 0.0, cx))),
            )
            .child(
                Button::new("lb-pan-right")
                    .outline()
                    .with_size(Size::XSmall)
                    .label("→")
                    .on_click(cx.listener(|this, _, _, cx| this.pan_lightbox(60.0, 0.0, cx))),
            )
            .child(
                Button::new("lb-pan-up")
                    .outline()
                    .with_size(Size::XSmall)
                    .label("↑")
                    .on_click(cx.listener(|this, _, _, cx| this.pan_lightbox(0.0, -40.0, cx))),
            )
            .child(
                Button::new("lb-pan-down")
                    .outline()
                    .with_size(Size::XSmall)
                    .label("↓")
                    .on_click(cx.listener(|this, _, _, cx| this.pan_lightbox(0.0, 40.0, cx))),
            );
    }

    let stage = div()
        .relative()
        .flex_1()
        .w_full()
        .min_h_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(56.0))
        .child(
            div()
                .relative()
                .w(px(960.0))
                .max_w_full()
                .h(px(540.0))
                .rounded(px(10.0))
                .overflow_hidden()
                .border_1()
                .border_color(theme.colors.border)
                .bg(gpui::black())
                .flex()
                .items_center()
                .justify_center()
                .child(stage_img)
                .child(zoom_bar),
        )
        .child(
            div().absolute().left(px(16.0)).child(
                Button::new("lb-prev")
                    .outline()
                    .with_size(Size::Small)
                    .label("‹")
                    .on_click(cx.listener(|this, _, _, cx| this.step_lightbox(-1, cx))),
            ),
        )
        .child(
            div().absolute().right(px(16.0)).child(
                Button::new("lb-next")
                    .outline()
                    .with_size(Size::Small)
                    .label("›")
                    .on_click(cx.listener(|this, _, _, cx| this.step_lightbox(1, cx))),
            ),
        )
        .child(
            div().absolute().top(px(4.0)).right(px(16.0)).child(
                Button::new("lb-close")
                    .ghost()
                    .with_size(Size::Small)
                    .icon(Icon::new(IconName::Close))
                    .on_click(cx.listener(|this, _, _, cx| this.close_lightbox(cx))),
            ),
        );

    let mut strip = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .max_w(px(1040.0));
    for (i, m) in items.iter().enumerate() {
        let is_active = i == active_idx;
        let thumb_img = m.thumb().and_then(|u| view.image_cache.get(u));
        strip = strip.child(
            div()
                .id(("lb-thumb", i))
                .relative()
                .w(px(78.0))
                .h(px(44.0))
                .rounded(px(6.0))
                .overflow_hidden()
                .border_2()
                .border_color(if is_active {
                    accent
                } else {
                    gpui::transparent_black()
                })
                .opacity(if is_active { 1.0 } else { 0.55 })
                .cursor_pointer()
                .bg(theme.colors.background)
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(move |this, _, _, cx| this.open_lightbox(i, cx)))
                .map(|b| match thumb_img {
                    Some(CachedImage::Ready(r)) => {
                        b.child(img(r.clone()).size_full().object_fit(ObjectFit::Cover))
                    }
                    _ => b.child(
                        lucide_icon("icons/image.svg", 14.0)
                            .text_color(theme.colors.muted_foreground),
                    ),
                })
                .when(m.is_video(), |b| {
                    b.child(
                        div()
                            .absolute()
                            .right(px(2.0))
                            .bottom(px(2.0))
                            .px(px(3.0))
                            .rounded(px(3.0))
                            .bg(gpui::black().opacity(0.8))
                            .text_xs()
                            .text_color(accent)
                            .child("▶"),
                    )
                }),
        );
    }

    div()
        .id("detail-lightbox-backdrop")
        .occlude()
        .absolute()
        .inset_0()
        .bg(gpui::black().opacity(0.94))
        .flex()
        .flex_col()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .p(px(20.0))
        .child(stage)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(label),
                )
                .when_some(ext_url, |row, url| {
                    row.child(
                        Button::new("lb-open-ext")
                            .outline()
                            .with_size(Size::XSmall)
                            .icon(
                                lucide_icon("icons/external-link.svg", 11.0)
                                    .text_color(theme.colors.foreground),
                            )
                            .label(if item.is_video() {
                                "Watch trailer externally"
                            } else {
                                "Open full size"
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_external_url(url.clone(), cx);
                            })),
                    )
                })
                .when(matches!(item, MediaItem::Image { .. }), |row| {
                    let source = item.full_source().unwrap_or_default();
                    row.child(
                        Button::new("lb-save-shot")
                            .outline()
                            .with_size(Size::XSmall)
                            .icon(
                                lucide_icon("icons/folder-open.svg", 11.0)
                                    .text_color(theme.colors.foreground),
                            )
                            .label("Save screenshot…")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.save_lightbox_screenshot(
                                    source.clone(),
                                    format!("screenshot-{}", active_idx + 1),
                                    cx,
                                );
                            })),
                    )
                })
                .children(
                    item.stream_links()
                        .iter()
                        .enumerate()
                        .map(|(i, (kind, url))| {
                            let url = url.clone();
                            Button::new(("lb-stream-link", i))
                                .ghost()
                                .with_size(Size::XSmall)
                                .icon(
                                    lucide_icon("icons/play.svg", 11.0)
                                        .text_color(theme.colors.foreground),
                                )
                                .label(format!("{kind} stream"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_external_url(url.clone(), cx);
                                }))
                        }),
                ),
        )
        .child(strip)
        .into_any_element()
}

/// Recessed dark interactive path bar with capsule variable pills (`WinAppDataLocalLow`, `{Steam3AccountID}`).
#[allow(clippy::too_many_arguments)]
pub fn render_path_bar(
    id: impl Into<gpui::ElementId>,
    root_var: Option<&str>,
    sub_path: &str,
    trailing: Option<&str>,
    accent: Hsla,
    bg: Hsla,
    border: Hsla,
    fg: Hsla,
    muted: Hsla,
    on_open: impl Fn(&mut GameDetailView, &mut Context<GameDetailView>) + 'static,
    cx: &mut Context<GameDetailView>,
) -> AnyElement {
    let mut segs = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(4.0))
        .min_w_0();
    if let Some(var) = root_var
        && !var.is_empty()
    {
        segs = segs.child(var_pill(var, accent));
    }
    for part in split_path_vars(sub_path) {
        match part {
            PathPart::Var(v) => segs = segs.child(var_pill(&v, accent)),
            PathPart::Text(t) => segs = segs.child(div().text_xs().text_color(fg).child(t)),
        }
    }

    div()
        .id(id)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .hover(|s| s.border_color(accent))
        .on_click(cx.listener(move |this, _, _, cx| on_open(this, cx)))
        .child(segs)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .flex_shrink_0()
                .when_some(trailing, |r, tr| {
                    r.child(div().text_xs().text_color(muted).child(tr.to_string()))
                })
                .child(lucide_icon("icons/external-link.svg", 12.0).text_color(muted)),
        )
        .into_any_element()
}

enum PathPart {
    Var(String),
    Text(String),
}

fn split_path_vars(raw: &str) -> Vec<PathPart> {
    let mut parts = Vec::new();
    let mut rest = raw;
    while !rest.is_empty() {
        if let Some(start) = rest.find('{')
            && let Some(end_rel) = rest[start..].find('}')
        {
            if start > 0 {
                parts.push(PathPart::Text(rest[..start].to_string()));
            }
            let end = start + end_rel + 1;
            parts.push(PathPart::Var(rest[start..end].to_string()));
            rest = &rest[end..];
        } else {
            parts.push(PathPart::Text(rest.to_string()));
            break;
        }
    }
    parts
}

fn var_pill(label: &str, accent: Hsla) -> Div {
    div()
        .px(px(7.0))
        .py(px(2.0))
        .rounded_full()
        .border_1()
        .border_color(accent.opacity(0.45))
        .bg(accent.opacity(0.14))
        .text_xs()
        .text_color(accent)
        .child(label.to_string())
}

/// Renders compact OS logo-only pills (Windows / Linux / macOS / Globe fallback).
pub fn os_icons_only(os_list: Option<&str>, border: Hsla, bg: Hsla, fg: Hsla) -> Div {
    let mut row = div().flex().items_center().gap(px(4.0));
    let raw = os_list.unwrap_or("").to_ascii_lowercase();
    let mut added = false;
    for (needle, path) in [
        ("windows", "icons/os-windows.svg"),
        ("linux", "icons/os-linux.svg"),
        ("mac", "icons/os-apple.svg"),
    ] {
        if raw.contains(needle) {
            row = row.child(os_icon_pill(path, border, bg, fg));
            added = true;
        }
    }
    if !added {
        row = row.child(os_icon_pill("icons/globe.svg", border, bg, fg));
    }
    row
}

pub fn os_icon_pill(path: &'static str, border: Hsla, bg: Hsla, fg: Hsla) -> Div {
    div()
        .w(px(24.0))
        .h(px(22.0))
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .child(lucide_icon(path, 12.0).text_color(fg))
}
