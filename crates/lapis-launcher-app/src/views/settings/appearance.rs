//! Appearance settings: theme preset chips, artwork accent toggle, and live theme preview.

use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px, rgb,
};
use gpui_kit::component::{
    ActiveTheme, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    switch::Switch,
    theme::Theme,
};

use super::appearance_polish::{
    render_language_card, render_shortcuts_card, render_sidebar_editor, render_visual_polish,
};
use super::{SettingsView, card_title, divided_row, section_header, setting_row, settings_card};
use crate::i18n;
use crate::state::ToastTone;
use crate::theme::{ACCENT_SWATCHES, LapisThemePreset, swatch_hsla};
use crate::widgets::{LapisIcon, status_pill};

/// Renders the Appearance section with preset chips, artwork accent toggle, and live mini preview.
pub(super) fn render_appearance(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let state_read = view.state.read(cx);
    let current_preset = state_read.theme_preset;
    let adapt_artwork = state_read.adapt_artwork;
    let reduce_motion = state_read.reduce_motion;
    let motion_state = view.state.clone();

    let mut chips = div().flex().flex_wrap().gap(px(10.0));
    for (idx, preset) in LapisThemePreset::ALL.iter().enumerate() {
        let p = *preset;
        let selected = current_preset == p;
        let (bg_hex, accent_hex) = preset_swatches(p);
        let state_e = view.state.clone();
        chips = chips.child(
            div()
                .id(("appearance-preset", idx))
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(12.0))
                .py(px(8.0))
                .rounded(px(9.0))
                .border_1()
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
                .cursor_pointer()
                .hover(|s| s.border_color(theme.colors.primary.opacity(0.7)))
                .child(
                    div()
                        .w(px(18.0))
                        .h(px(18.0))
                        .rounded_full()
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(rgb(bg_hex))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(8.0))
                                .rounded_full()
                                .bg(rgb(accent_hex)),
                        ),
                )
                .child(
                    div()
                        .text_sm()
                        .when(selected, |d| d.font_semibold())
                        .text_color(theme.colors.foreground)
                        .child(p.label()),
                )
                .when(selected, |d| {
                    d.child(
                        Icon::new(IconName::Check)
                            .with_size(px(13.0))
                            .text_color(theme.colors.primary),
                    )
                })
                .on_click(move |_, _, cx| {
                    state_e.update(cx, |s, cx| s.apply_theme(p, cx));
                }),
        );
    }

    let mut swatches = div().flex().flex_wrap().gap(px(10.0));
    for (idx, swatch) in ACCENT_SWATCHES.iter().enumerate() {
        let hex = swatch.hex;
        let name = swatch.name;
        let color = swatch_hsla(hex);
        let swatch_state = view.state.clone();
        swatches = swatches.child(
            div()
                .id(("accent-swatch", idx))
                .w(px(30.0))
                .h(px(30.0))
                .rounded_full()
                .border_2()
                .border_color(theme.colors.border)
                .bg(color)
                .cursor_pointer()
                .hover(|s| s.border_color(theme.colors.foreground))
                .on_click(move |_, _, cx| {
                    swatch_state.update(cx, |s, cx| {
                        s.apply_accent(Some(hex), cx);
                    });
                })
                .child(
                    div()
                        .id(("swatch-tip", idx))
                        .w_full()
                        .h_full()
                        .rounded_full()
                        .tooltip(move |window, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(name).build(window, cx)
                        }),
                ),
        );
    }

    let ui_scale = state_read.ui_scale;
    let adapt_state = view.state.clone();
    let adapt_row = setting_row(
        "Adapt Accent to Artwork",
        Some("Subtly tint buttons and highlights using the selected game's dominant cover hue."),
        Switch::new("settings-adapt-artwork")
            .checked(adapt_artwork)
            .on_change(move |&next, _, cx| {
                adapt_state.update(cx, |s, cx| {
                    s.adapt_artwork = next;
                    s.persist_prefs();
                    let msg = if next {
                        "Artwork accent adaptation enabled"
                    } else {
                        "Artwork accent adaptation disabled"
                    };
                    s.push_toast(msg, ToastTone::Info, cx);
                    cx.notify();
                });
            }),
        &theme,
    );

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(section_header(
            i18n::tr("appearance.heading"),
            i18n::tr("appearance.subtitle"),
            &theme,
        ))
        .child(
            settings_card(&theme)
                .child(card_title(
                    i18n::tr("appearance.theme_title"),
                    Some(i18n::tr("appearance.theme_desc")),
                    &theme,
                ))
                .child(chips),
        )
        .child(
            settings_card(&theme)
                .child(card_title(
                    i18n::tr("appearance.accent_title"),
                    Some(i18n::tr("appearance.accent_desc")),
                    &theme,
                ))
                .child(swatches),
        )
        .child(
            settings_card(&theme).child(adapt_row).child(divided_row(
                &theme,
                setting_row(
                    i18n::tr("appearance.reduce_motion"),
                    Some(i18n::tr("appearance.reduce_motion_desc")),
                    Switch::new("settings-reduce-motion")
                        .checked(reduce_motion)
                        .accessibility_label(i18n::tr("appearance.reduce_motion"))
                        .on_change(move |&next, _, cx| {
                            motion_state.update(cx, |s, cx| s.set_reduce_motion(next, cx));
                        }),
                    &theme,
                ),
            )),
        )
        .child({
            let scale_down = view.state.clone();
            let scale_up = view.state.clone();
            let scale_reset = view.state.clone();
            let pct = format!("{}%", (ui_scale * 100.0).round() as i32);
            settings_card(&theme).child(setting_row(
                i18n::tr("appearance.ui_scale"),
                Some(i18n::tr("appearance.ui_scale_desc")),
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        Button::new("scale-minus")
                            .outline()
                            .with_size(Size::Small)
                            .label("-")
                            .on_click(move |_, _, cx| {
                                scale_down
                                    .update(cx, |s, cx| s.set_ui_scale(s.ui_scale - 0.05, cx));
                            }),
                    )
                    .child(
                        div()
                            .w(px(52.0))
                            .text_center()
                            .text_sm()
                            .font_semibold()
                            .text_color(theme.colors.foreground)
                            .child(pct),
                    )
                    .child(
                        Button::new("scale-plus")
                            .outline()
                            .with_size(Size::Small)
                            .label("+")
                            .on_click(move |_, _, cx| {
                                scale_up.update(cx, |s, cx| s.set_ui_scale(s.ui_scale + 0.05, cx));
                            }),
                    )
                    .child(
                        Button::new("scale-reset")
                            .ghost()
                            .with_size(Size::Small)
                            .label("Reset")
                            .on_click(move |_, _, cx| {
                                scale_reset.update(cx, |s, cx| {
                                    s.set_ui_scale(crate::prefs::UI_SCALE_DEFAULT, cx)
                                });
                            }),
                    ),
                &theme,
            ))
        })
        .child(render_visual_polish(view, cx))
        .child(super::theme_editor::render_theme_editor(view, cx))
        .child(render_language_card(view, cx))
        .child(render_shortcuts_card(&theme))
        .child(render_preview_card(current_preset, &theme))
        .child(render_sidebar_editor(view, cx))
}

fn render_preview_card(preset: LapisThemePreset, theme: &Theme) -> Div {
    settings_card(theme)
        .child(card_title(
            "Live Theme Preview",
            Some("Rendered directly with active cx.theme() surface, border, text, and accent tokens."),
            theme,
        ))
        .child(
            div()
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.background)
                .overflow_hidden()
                .flex()
                .child(
                    div()
                        .w(px(120.0))
                        .p(px(12.0))
                        .border_r_1()
                        .border_color(theme.colors.sidebar_border)
                        .bg(theme.colors.sidebar)
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(div().text_xs().font_bold().text_color(theme.colors.foreground).child(preset.label()))
                        .child(
                            div()
                                .px(px(8.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(theme.colors.sidebar_accent)
                                .text_xs()
                                .text_color(theme.colors.foreground)
                                .child("Library"),
                        )
                        .child(
                            div()
                                .px(px(8.0))
                                .py(px(5.0))
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Cloud Saves"),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(Icon::new(LapisIcon::Gamepad).with_size(px(16.0)).text_color(theme.colors.primary))
                                        .child(div().text_sm().font_semibold().text_color(theme.colors.foreground).child("Celeste")),
                                )
                                .child(status_pill("Synced", theme.colors.success)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Primary actions, borders, and semantic status chips reflect your active preset."),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(Button::new("preview-primary-btn").primary().with_size(Size::XSmall).label("Play"))
                                .child(Button::new("preview-secondary-btn").secondary().with_size(Size::XSmall).label("Snapshot"))
                                .child(status_pill("Conflict", theme.colors.warning))
                                .child(status_pill("Offline", theme.colors.danger)),
                        ),
                ),
        )
}

fn preset_swatches(preset: LapisThemePreset) -> (u32, u32) {
    match preset {
        LapisThemePreset::LapisOled => (0x07090d, 0x3b82f6),
        LapisThemePreset::LapisNavy => (0x0d1422, 0x4ba3ff),
        LapisThemePreset::TokyoNight => (0x1a1b26, 0x7aa2f7),
        LapisThemePreset::Catppuccin => (0x1e1e2e, 0x89b4fa),
        LapisThemePreset::LapisLight => (0xf5f7fb, 0x1d4ed8),
        LapisThemePreset::LapisHighContrast => (0x000000, 0xffe14d),
    }
}
