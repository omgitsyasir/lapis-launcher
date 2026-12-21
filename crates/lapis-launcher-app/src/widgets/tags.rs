//! Metadata tag pills shared by Home cards, the featured hero, and library surfaces.

use gpui::{Div, Hsla, ParentElement, SharedString, Styled, div, px};
use gpui_kit::component::theme::Theme;
use lapis_domain::{EffectiveDetails, GameEntity};

const TAG_WIDTH_PER_CHAR: f32 = 6.4;
const TAG_HORIZONTAL_CHROME: f32 = 20.0;
const TAG_GAP: f32 = 6.0;
const TAG_MAX_CHARS: usize = 18;

fn shorten_tag(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.chars().count() <= TAG_MAX_CHARS {
        trimmed.to_string()
    } else {
        let mut out: String = trimmed.chars().take(TAG_MAX_CHARS - 1).collect();
        out.push('\u{2026}');
        out
    }
}

/// Collects up to `limit` unique genre/tag labels from effective game metadata.
pub fn game_tags(game: &GameEntity, limit: usize) -> Vec<String> {
    let details = EffectiveDetails::of(game);
    let mut out: Vec<String> = Vec::new();
    for raw in details.genres.iter().chain(details.tags.iter()) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if out.iter().any(|t| t.eq_ignore_ascii_case(trimmed)) {
            continue;
        }
        out.push(shorten_tag(trimmed));
        if out.len() >= limit {
            break;
        }
    }
    out
}

/// Picks 2–3 tags that fit within `max_width` pixels (always keeping the first two when
/// available, then adding a third only if it fits).
pub fn fitting_tags(game: &GameEntity, max_width: f32, max_count: usize) -> Vec<String> {
    let tags = game_tags(game, max_count);
    let min_count = 2.min(tags.len());
    let mut out: Vec<String> = Vec::new();
    let mut used = 0.0f32;
    for tag in tags {
        let est = tag.chars().count() as f32 * TAG_WIDTH_PER_CHAR + TAG_HORIZONTAL_CHROME;
        if out.len() < min_count || used + est <= max_width {
            used += est + TAG_GAP;
            out.push(tag);
        } else {
            break;
        }
    }
    out
}

/// Small rounded tag pill tinted with the active accent.
pub fn tag_pill(label: impl Into<SharedString>, accent: Hsla, _theme: &Theme) -> Div {
    div()
        .flex_shrink_0()
        .px(px(8.0))
        .py(px(2.0))
        .rounded_full()
        .border_1()
        .border_color(accent.opacity(0.38))
        .bg(accent.opacity(0.16))
        .text_xs()
        .text_color(accent)
        .child(label.into())
}

/// Horizontal row of tag pills.
pub fn tag_pills(tags: &[String], accent: Hsla, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(TAG_GAP))
        .children(tags.iter().map(|tag| tag_pill(tag.clone(), accent, theme)))
}
