//! Phase 10 Appearance cards: density/radius/ambient polish, language, sidebar editor, shortcuts.

use gpui::{Context, Div, ParentElement, StatefulInteractiveElement, Styled, div, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    switch::Switch,
    theme::Theme,
};

use super::{
    SettingsView, card_title, choice_chip, divided_row, setting_block, setting_row, settings_card,
};
use crate::i18n::{self, Lang};
use crate::state::ToastTone;
use crate::theme::CornerRadiusPreset;

/// Density, corner rounding, ambient backdrop, and high-contrast controls.
pub(super) fn render_visual_polish(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let (compact, ambient, high_contrast, radius) = {
        let s = view.state.read(cx);
        (
            s.compact_mode,
            s.ambient_background,
            s.high_contrast,
            s.corner_radius,
        )
    };

    let compact_state = view.state.clone();
    let compact_row = setting_row(
        i18n::tr("appearance.compact"),
        Some(i18n::tr("appearance.compact_desc")),
        Switch::new("settings-compact-mode")
            .checked(compact)
            .accessibility_label(i18n::tr("appearance.compact"))
            .on_change(move |&next, _, cx| {
                compact_state.update(cx, |s, cx| s.set_compact_mode(next, cx));
            }),
        &theme,
    );
    let ambient_state = view.state.clone();
    let ambient_row = setting_row(
        i18n::tr("appearance.ambient"),
        Some(i18n::tr("appearance.ambient_desc")),
        Switch::new("settings-ambient-background")
            .checked(ambient)
            .accessibility_label(i18n::tr("appearance.ambient"))
            .on_change(move |&next, _, cx| {
                ambient_state.update(cx, |s, cx| s.set_ambient_background(next, cx));
            }),
        &theme,
    );
    let hc_state = view.state.clone();
    let hc_row = setting_row(
        i18n::tr("appearance.high_contrast"),
        Some(i18n::tr("appearance.high_contrast_desc")),
        Switch::new("settings-high-contrast")
            .checked(high_contrast)
            .accessibility_label(i18n::tr("appearance.high_contrast"))
            .on_change(move |&next, _, cx| {
                hc_state.update(cx, |s, cx| s.set_high_contrast(next, cx));
            }),
        &theme,
    );

    let mut radius_row = div().flex().items_center().gap(px(6.0));
    for preset in CornerRadiusPreset::ALL.iter().copied() {
        let state_e = view.state.clone();
        radius_row = radius_row.child(
            choice_chip(
                ("radius-choice", preset as usize),
                preset.label(),
                radius == preset,
                &theme,
            )
            .on_click(move |_, _, cx| {
                state_e.update(cx, |s, cx| s.set_corner_radius(preset, cx));
            }),
        );
    }
    let radius_block = setting_block(
        i18n::tr("appearance.radius"),
        Some(i18n::tr("appearance.radius_desc")),
        radius_row,
        &theme,
    );

    settings_card(&theme)
        .child(card_title(
            "Window & Density",
            Some("Applied app-wide through shared radius tokens, rem scale, and shell surfaces."),
            &theme,
        ))
        .child(compact_row)
        .child(divided_row(&theme, ambient_row))
        .child(divided_row(&theme, hc_row))
        .child(divided_row(&theme, radius_block))
}

/// Language picker card.
pub(super) fn render_language_card(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let current = view.state.read(cx).language;
    let mut chips = div().flex().items_center().gap(px(6.0));
    for lang in Lang::ALL.iter().copied() {
        let state_e = view.state.clone();
        chips = chips.child(
            choice_chip(
                ("lang-choice", lang as usize),
                lang.label(),
                current == lang,
                &theme,
            )
            .on_click(move |_, _, cx| {
                state_e.update(cx, |s, cx| s.set_language(lang, cx));
            }),
        );
    }
    settings_card(&theme)
        .child(card_title(
            i18n::tr("appearance.language"),
            Some(i18n::tr("appearance.language_desc")),
            &theme,
        ))
        .child(chips)
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Coverage: main navigation, top bar, settings headings, Appearance, onboarding, and notifications. Detail/install/Discord panels remain English."),
        )
}

/// Sidebar show/hide + reorder editor persisted through `UiPrefs`.
pub(super) fn render_sidebar_editor(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let entries = view.state.read(cx).sidebar_entries();
    let count = entries.len();
    let mut list = div().flex().flex_col().gap(px(6.0));
    for (idx, entry) in entries.iter().enumerate() {
        let key = entry.key;
        let label = i18n::tr(key.label_key());
        let visible = entry.visible;
        let toggle_state = view.state.clone();
        let up_state = view.state.clone();
        let down_state = view.state.clone();
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.muted)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .min_w_0()
                    .child(
                        gpui_kit::component::Icon::new(key.icon())
                            .with_size(px(15.0))
                            .text_color(if visible {
                                theme.colors.primary
                            } else {
                                theme.colors.muted_foreground
                            }),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(if visible {
                                theme.colors.foreground
                            } else {
                                theme.colors.muted_foreground
                            })
                            .child(label),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        Button::new(("sidebar-up", key as usize))
                            .ghost()
                            .with_size(Size::XSmall)
                            .label("↑")
                            .tooltip("Move section up")
                            .disabled(idx == 0)
                            .on_click(move |_, _, cx| {
                                up_state.update(cx, |s, cx| s.move_sidebar_item(key, -1, cx));
                            }),
                    )
                    .child(
                        Button::new(("sidebar-down", key as usize))
                            .ghost()
                            .with_size(Size::XSmall)
                            .label("↓")
                            .tooltip("Move section down")
                            .disabled(idx + 1 >= count)
                            .on_click(move |_, _, cx| {
                                down_state.update(cx, |s, cx| s.move_sidebar_item(key, 1, cx));
                            }),
                    )
                    .child(
                        Switch::new(("sidebar-visible", key as usize))
                            .checked(visible)
                            .accessibility_label(label)
                            .on_change(move |&next, _, cx| {
                                let _ = next;
                                toggle_state.update(cx, |s, cx| s.toggle_sidebar_item(key, cx));
                            }),
                    ),
            );
        list = list.child(row);
    }
    let reset_state = view.state.clone();
    settings_card(&theme)
        .child(card_title(
            i18n::tr("appearance.sidebar"),
            Some(i18n::tr("appearance.sidebar_desc")),
            &theme,
        ))
        .child(list)
        .child(
            Button::new("sidebar-reset")
                .outline()
                .with_size(Size::Small)
                .label(i18n::tr("common.reset"))
                .on_click(move |_, _, cx| {
                    reset_state.update(cx, |s, cx| {
                        s.reset_sidebar(cx);
                        s.push_toast("Sidebar layout reset", ToastTone::Info, cx);
                    });
                }),
        )
}

/// Keyboard shortcut reference card.
pub(super) fn render_shortcuts_card(theme: &Theme) -> Div {
    let rows: &[(&str, &str)] = &[
        (
            "Ctrl+K",
            "Open command palette (actions, settings, install/launch)",
        ),
        ("Ctrl+F", "Focus Library search"),
        ("↑ ↓ ← →", "Move keyboard cursor across library cards"),
        ("Enter", "Open the focused game's details"),
        ("Space", "Launch / stop the focused installed game"),
        ("F", "Toggle favorite on the focused game"),
        (
            "Esc",
            "Close palette, dialogs, onboarding, lightbox, notifications",
        ),
        ("Ctrl + / - / 0", "Zoom UI in / out / reset"),
    ];
    let mut list = div().flex().flex_col().gap(px(6.0));
    for (keys, desc) in rows {
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .w(px(120.0))
                        .flex_shrink_0()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.colors.primary)
                        .child(*keys),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(*desc),
                ),
        );
    }
    settings_card(theme)
        .child(card_title(
            i18n::tr("appearance.shortcuts"),
            Some(i18n::tr("appearance.shortcuts_desc")),
            theme,
        ))
        .child(list)
}
