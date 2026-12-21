//! Search header, tag discovery chips, and status notice cards for Discover view.

use gpui::{
    AnyElement, Entity, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    Disableable, Icon, Sizable, Size,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    spinner::Spinner,
    theme::Theme,
};
use lapis_engine::TagCatalog;

use super::SearchView;
use crate::state::{LauncherState, Route};
use crate::widgets::LapisIcon;

/// Renders the Discover title bar and search input bar.
pub(super) fn render_header(
    query_input: &Entity<InputState>,
    results_loading: bool,
    searching_by_tag: bool,
    can_clear: bool,
    view: &Entity<SearchView>,
    theme: &Theme,
) -> AnyElement {
    let search_view = view.clone();
    let clear_view = view.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.colors.foreground)
                        .child("Discover"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.muted_foreground)
                        .child("Browse genres or search connected metadata catalogs to find new games."),
                ),
        )
        .child(
            div()
                .p(px(12.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div().flex_1().min_w_0().child(
                        Input::new(query_input)
                            .prefix(
                                Icon::new(LapisIcon::ArcadeCompass)
                                    .with_size(px(15.0))
                                    .text_color(theme.colors.muted_foreground),
                            )
                            .cleanable(false),
                    ),
                )
                .child(
                    Button::new("search-submit")
                        .primary()
                        .with_size(Size::Small)
                        .icon(Icon::new(LapisIcon::ArcadeCompass))
                        .label("Search")
                        .loading(results_loading && !searching_by_tag)
                        .on_click(move |_, _, cx| {
                            search_view.update(cx, |this, cx| this.submit_search(cx));
                        }),
                )
                .child(
                    Button::new("search-clear")
                        .ghost()
                        .with_size(Size::Small)
                        .label("Clear")
                        .disabled(!can_clear)
                        .on_click(move |_, window, cx| {
                            clear_view.update(cx, |this, cx| this.clear_search(window, cx));
                        }),
                ),
        )
        .into_any_element()
}

const TAG_PALETTE: [u32; 12] = [
    0x60a5fa, 0x34d399, 0xfbbf24, 0xf472b6, 0xa78bfa, 0x22d3ee, 0xfb7185, 0xa3e635, 0xf97316,
    0x2dd4bf, 0xe879f9, 0x93c5fd,
];

fn tag_color(name: &str) -> Hsla {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in name.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    gpui::rgb(TAG_PALETTE[(hash as usize) % TAG_PALETTE.len()]).into()
}

fn tag_emoji(name: &str, is_mood: bool) -> &'static str {
    let key = name.trim().to_ascii_lowercase();
    let exact = match key.as_str() {
        "atmospheric" => "🌫️",
        "fantasy" => "🧚",
        "relaxing" => "🧘",
        "funny" => "😄",
        "horror" => "😱",
        "sci-fi" | "science fiction" => "🚀",
        "family friendly" => "👨‍👩‍👧",
        "retro" => "👾",
        "dark" => "🌑",
        "mystery" => "🕵️",
        "comedy" => "🤡",
        "management" => "💼",
        "psychological horror" => "🕯️",
        "survival" => "🌲",
        "magic" => "✨",
        "old school" => "🕹️",
        "modern" => "💻",
        "cats" => "🐱",
        "dystopian" => "🏚️",
        "comic book" => "💬",
        "capitalism" => "🤑",
        "psychedelic" => "🦄",
        "dragons" => "🐉",
        "wholesome" => "🤗",
        "crime" => "🚨",
        "destruction" => "💥",
        "mythology" => "🐲",
        "flight" => "✈️",
        "alternate history" => "🕰️",
        "parkour" => "🏃",
        "cooking" => "🍳",
        "memes" => "😂",
        "western" => "🤠",
        "naval" => "🚢",
        "nostalgia" => "🕯️",
        "sailing" => "⛵",
        "superhero" => "🦸",
        "football (soccer)" | "football" => "⚽",
        "assassins" => "🗡️",
        "heist" => "💎",
        "decorating" => "🎨",
        "farming" => "🌾",
        "cold war" => "☢️",
        "horses" => "🐴",
        "archery" => "🏹",
        "transhumanism" => "🧬",
        "spaceships" => "🚀",
        "offroad" => "🏎️",
        "action" => "💥",
        "adventure" => "🧭",
        "rpg" | "role-playing" => "⚔️",
        "strategy" => "♟️",
        "simulation" => "🏗️",
        "casual" => "🍃",
        "puzzle" => "🧩",
        "platformer" => "🪜",
        "racing" => "🏁",
        "sports" => "🏅",
        "shooter" => "🎯",
        "roguelike" => "🎲",
        "indie" => "💎",
        "arcade" => "🕹️",
        "fighting" => "🥊",
        "multiplayer" => "👥",
        "open world" => "🗺️",
        "story rich" => "📖",
        "anime" => "🌸",
        "cyberpunk" => "🌃",
        "zombies" => "🧟",
        "space" => "🌌",
        "medieval" => "🏰",
        "military" => "🎖️",
        _ => "",
    };
    if !exact.is_empty() {
        return exact;
    }
    if key.contains("horror") {
        "😱"
    } else if key.contains("fantasy") {
        "🧚"
    } else if key.contains("sci") {
        "🚀"
    } else if key.contains("puzzle") {
        "🧩"
    } else if key.contains("sport") || key.contains("racing") {
        "🏁"
    } else if is_mood {
        "🎭"
    } else {
        "🎮"
    }
}

/// Renders clickable genre/mood discovery tag chips when a tag catalog is available.
pub(super) fn render_tags(
    tags: Option<&TagCatalog>,
    tags_loading: bool,
    active_tag_id: Option<&str>,
    view: &Entity<SearchView>,
    theme: &Theme,
) -> Option<AnyElement> {
    if tags_loading {
        return Some(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(
                    Spinner::new()
                        .with_size(Size::Small)
                        .color(theme.colors.primary),
                )
                .child("Loading discovery tags…")
                .into_any_element(),
        );
    }

    let catalog = tags?;
    if catalog.groups.is_empty() {
        return None;
    }

    let mut sections = div().flex().flex_col().gap(px(10.0));
    let mut chip_seq = 0usize;
    for group in &catalog.groups {
        if group.tags.is_empty() {
            continue;
        }
        let mut chips = div().flex().flex_wrap().gap(px(7.0));
        let is_mood = {
            let title = group.title.to_ascii_lowercase();
            title.contains("theme") || title.contains("mood")
        };
        for tag in &group.tags {
            let selected = active_tag_id == Some(tag.id.as_str());
            let tag_id = tag.id.clone();
            let tag_name = tag.name.clone();
            let click_view = view.clone();
            let color = tag_color(&tag.name);
            let emoji = tag_emoji(&tag.name, is_mood);
            let count = tag.game_count.map(format_compact_count);
            chips = chips.child(
                div()
                    .id(("discover-tag", chip_seq))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(if selected { color } else { color.opacity(0.35) })
                    .bg(if selected {
                        color.opacity(0.30)
                    } else {
                        color.opacity(0.12)
                    })
                    .text_xs()
                    .text_color(if selected { color } else { color.opacity(0.92) })
                    .cursor_pointer()
                    .hover(move |s| s.bg(color.opacity(0.26)).border_color(color))
                    .on_click(move |_, _, cx| {
                        let id = tag_id.clone();
                        let name = tag_name.clone();
                        click_view.update(cx, |this, cx| this.select_tag(id, name, cx));
                    })
                    .child(div().text_sm().child(emoji))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tag.name.clone()),
                    )
                    .when_some(count, |pill, count| {
                        pill.child(
                            div()
                                .font_weight(FontWeight::NORMAL)
                                .text_color(theme.colors.muted_foreground.opacity(0.9))
                                .child(format!("({count})")),
                        )
                    }),
            );
            chip_seq += 1;
        }
        sections = sections.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.colors.muted_foreground)
                        .child(group.title.clone()),
                )
                .child(chips),
        );
    }
    Some(sections.into_any_element())
}

/// Renders the notice card shown when no metadata provider extension is active.
pub(super) fn render_provider_unavailable(
    state: &Entity<LauncherState>,
    view: &Entity<SearchView>,
    theme: &Theme,
) -> AnyElement {
    let ext_state = state.clone();
    let retry_view = view.clone();
    let actions = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .pt(px(4.0))
        .child(
            Button::new("search-open-extensions")
                .primary()
                .with_size(Size::Small)
                .icon(Icon::new(LapisIcon::ModChip))
                .label("Open Extensions")
                .on_click(move |_, _, cx| {
                    ext_state.update(cx, |s, cx| s.navigate(Route::Extensions, cx));
                }),
        )
        .child(
            Button::new("search-retry-tags")
                .secondary()
                .with_size(Size::Small)
                .label("Retry")
                .on_click(move |_, _, cx| {
                    retry_view.update(cx, |this, cx| this.load_tags(cx));
                }),
        )
        .into_any_element();

    notice_card(
        theme,
        None,
        Some((LapisIcon::ModChip, theme.colors.warning)),
        "No metadata extension active",
        "Enable a metadata provider extension to search the catalog and browse discovery tags.",
        Some(actions),
    )
}

/// Renders a consistent bordered notice card for loading, empty, and error states.
pub(super) fn notice_card(
    theme: &Theme,
    spinner: Option<AnyElement>,
    icon: Option<(LapisIcon, Hsla)>,
    title: impl Into<SharedString>,
    body: impl Into<SharedString>,
    actions: Option<AnyElement>,
) -> AnyElement {
    div()
        .p(px(24.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .children(spinner)
        .when_some(icon, |this, (ic, color)| {
            this.child(Icon::new(ic).with_size(px(24.0)).text_color(color))
        })
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.colors.foreground)
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child(body.into()),
        )
        .children(actions)
        .into_any_element()
}

fn format_compact_count(count: u64) -> String {
    if count >= 1_000 {
        format!("{:.1}k", count as f64 / 1_000.0)
    } else {
        count.to_string()
    }
}
