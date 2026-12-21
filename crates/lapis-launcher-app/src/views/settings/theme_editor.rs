//! Appearance theme editor: custom token colors, saved profiles, JSON theme pack import/export.

use std::path::PathBuf;

use gpui::{Context, Div, ParentElement, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    ActiveTheme, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    color_picker::{ColorPicker, ColorPickerState},
    input::Input,
};

use super::{SettingsView, card_title, divided_row, settings_card};
use crate::state::ToastTone;
use crate::theme_profile::{
    ThemeProfile, export_pack, format_hex_color, import_pack, parse_hex_color, upsert_profile,
};

fn color_field(
    label: &str,
    input: &gpui::Entity<gpui_kit::component::input::InputState>,
    picker: &gpui::Entity<ColorPickerState>,
    color: gpui::Hsla,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .min_w(px(200.0))
        .flex_1()
        .child(div().text_xs().text_color(color).child(label.to_owned()))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(Input::new(input).cleanable(true)),
                )
                .child(
                    ColorPicker::new(picker)
                        .with_size(Size::Small)
                        .icon(crate::widgets::lucide("icons/palette.svg").with_size(px(13.0))),
                ),
        )
}

/// Renders the custom theme token/profile editor and community theme pack card.
pub(super) fn render_theme_editor(view: &SettingsView, cx: &mut Context<SettingsView>) -> Div {
    let theme = cx.theme().clone();
    let st = view.state.read(cx);
    let profiles = st.theme_profiles.clone();
    let active = st.active_theme_profile.clone();
    let bg_hex = st.custom_background_hex;
    let surface_hex = st.custom_surface_hex;
    let fg_hex = st.custom_foreground_hex;
    let base_label = st.theme_preset.label();

    let mut card = settings_card(&theme)
        .child(card_title(
            "Theme Editor & Community Theme Packs",
            Some("Layer custom background/surface/foreground colors over the active built-in preset (accent, radius, density and motion remain controlled by the cards above). Save profiles, export JSON packs, or import community packs — built-in presets are unchanged."),
            &theme,
        ))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(format!(
                    "Base preset: {base_label} · custom tokens: bg {} · surface {} · fg {}",
                    bg_hex.map(format_hex_color).unwrap_or_else(|| "preset".to_owned()),
                    surface_hex.map(format_hex_color).unwrap_or_else(|| "preset".to_owned()),
                    fg_hex.map(format_hex_color).unwrap_or_else(|| "preset".to_owned()),
                )),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.0))
                .child(color_field("Background (#rrggbb, blank = preset)", &view.power.theme_bg_input, &view.power.theme_bg_picker, theme.colors.muted_foreground))
                .child(color_field("Surface (#rrggbb, blank = preset)", &view.power.theme_surface_input, &view.power.theme_surface_picker, theme.colors.muted_foreground))
                .child(color_field("Foreground (#rrggbb, blank = preset)", &view.power.theme_fg_input, &view.power.theme_fg_picker, theme.colors.muted_foreground)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("theme-apply-tokens")
                        .primary()
                        .with_size(Size::Small)
                        .label("Apply custom tokens")
                        .on_click(cx.listener(|this, _, window, cx| this.apply_theme_tokens(window, cx))),
                )
                .child(
                    Button::new("theme-clear-tokens")
                        .outline()
                        .with_size(Size::Small)
                        .label("Clear custom tokens")
                        .on_click(cx.listener(|this, _, window, cx| this.clear_theme_tokens(window, cx))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(Input::new(&view.power.theme_name_input).cleanable(true))
                        .child(
                            Button::new("theme-save-profile")
                                .outline()
                                .with_size(Size::Small)
                                .label("Save as profile")
                                .on_click(cx.listener(|this, _, _, cx| this.save_theme_profile(cx))),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(Input::new(&view.power.theme_export_input).cleanable(true))
                .child(
                    Button::new("theme-export-pack")
                        .outline()
                        .with_size(Size::Small)
                        .label("Export JSON pack")
                        .on_click(cx.listener(|this, _, _, cx| this.export_theme_pack(cx))),
                ),
        )
        .child(divided_row(
            &theme,
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(Input::new(&view.power.theme_import_input).cleanable(true))
                .child(
                    Button::new("theme-import-pack")
                        .outline()
                        .with_size(Size::Small)
                        .label("Import theme pack")
                        .on_click(cx.listener(|this, _, _, cx| this.import_theme_pack(cx))),
                ),
        ));

    if profiles.is_empty() {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No custom theme profiles saved yet. Adjust tokens above, name it, and Save as profile."),
        );
    } else {
        let mut list = div().flex().flex_col().gap(px(6.0));
        for (idx, profile) in profiles.iter().enumerate() {
            let is_active = active.as_deref() == Some(profile.name.as_str());
            let apply_profile = profile.clone();
            let export_profile = profile.clone();
            let delete_name = profile.name.clone();
            let summary = format!(
                "base {} · accent {} · radius {} · bg {} · surface {} · fg {}{}",
                profile.base_preset,
                profile
                    .accent_hex
                    .map(format_hex_color)
                    .unwrap_or_else(|| "preset".to_owned()),
                profile.radius,
                profile
                    .background_hex
                    .map(format_hex_color)
                    .unwrap_or_else(|| "preset".to_owned()),
                profile
                    .surface_hex
                    .map(format_hex_color)
                    .unwrap_or_else(|| "preset".to_owned()),
                profile
                    .foreground_hex
                    .map(format_hex_color)
                    .unwrap_or_else(|| "preset".to_owned()),
                if profile.compact_mode {
                    " · compact"
                } else {
                    ""
                },
            );
            list = list.child(
                div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(if is_active {
                        theme.colors.primary.opacity(0.55)
                    } else {
                        theme.colors.border
                    })
                    .bg(theme.colors.muted)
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
                            .min_w(px(220.0))
                            .flex_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(theme.colors.foreground)
                                            .child(profile.name.clone()),
                                    )
                                    .when(is_active, |row| {
                                        row.child(crate::widgets::status_pill(
                                            "Active",
                                            theme.colors.success,
                                        ))
                                    }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(summary),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                Button::new(("theme-profile-apply", idx))
                                    .primary()
                                    .with_size(Size::XSmall)
                                    .label("Apply")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let profile = apply_profile.clone();
                                        this.state
                                            .update(cx, |s, cx| s.apply_theme_profile(profile, cx));
                                        this.sync_theme_inputs_from_state(window, cx);
                                    })),
                            )
                            .child(
                                Button::new(("theme-profile-export", idx))
                                    .outline()
                                    .with_size(Size::XSmall)
                                    .label("Export")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.write_theme_pack(&export_profile, cx);
                                    })),
                            )
                            .child(
                                Button::new(("theme-profile-delete", idx))
                                    .outline()
                                    .with_size(Size::XSmall)
                                    .label("Delete")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let name = delete_name.clone();
                                        this.state
                                            .update(cx, |s, cx| s.delete_theme_profile(&name, cx));
                                    })),
                            ),
                    ),
            );
        }
        card = card.child(list);
    }
    card.child(
        div()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child("Theme pack schema: lapis-theme-pack-v1 (single profile object or array also accepted)."),
    )
}

fn parse_optional_hex(raw: &str) -> Result<Option<u32>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    parse_hex_color(trimmed)
        .map(Some)
        .ok_or_else(|| format!("`{trimmed}` is not a valid #rrggbb color."))
}

impl SettingsView {
    pub(super) fn apply_theme_tokens(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<SettingsView>,
    ) {
        let bg = parse_optional_hex(&self.power.theme_bg_input.read(cx).value());
        let surface = parse_optional_hex(&self.power.theme_surface_input.read(cx).value());
        let fg = parse_optional_hex(&self.power.theme_fg_input.read(cx).value());
        match (bg, surface, fg) {
            (Ok(bg), Ok(surface), Ok(fg)) => {
                self.state.update(cx, |s, cx| {
                    s.custom_background_hex = bg;
                    s.custom_surface_hex = surface;
                    s.custom_foreground_hex = fg;
                    s.active_theme_profile = None;
                    s.reapply_theme(cx);
                    s.persist_prefs();
                    s.push_toast("Custom theme tokens applied", ToastTone::Success, cx);
                    cx.notify();
                });
                self.sync_theme_inputs_from_state(window, cx);
            }
            (bg, surface, fg) => {
                let err = bg.err().or(surface.err()).or(fg.err()).unwrap_or_default();
                self.state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("Theme tokens not applied: {err}"),
                        ToastTone::Warning,
                        cx,
                    );
                });
            }
        }
    }

    pub(super) fn clear_theme_tokens(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<SettingsView>,
    ) {
        self.state
            .update(cx, |s, cx| s.clear_custom_theme_tokens(cx));
        self.sync_theme_inputs_from_state(window, cx);
    }

    pub(super) fn sync_theme_inputs_from_state(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<SettingsView>,
    ) {
        let st = self.state.read(cx);
        let (bg, surface, fg) = (
            st.custom_background_hex,
            st.custom_surface_hex,
            st.custom_foreground_hex,
        );
        let bg_text = bg.map(format_hex_color).unwrap_or_default();
        let surface_text = surface.map(format_hex_color).unwrap_or_default();
        let fg_text = fg.map(format_hex_color).unwrap_or_default();
        self.power
            .theme_bg_input
            .update(cx, |i, cx| i.set_value(bg_text, window, cx));
        self.power
            .theme_surface_input
            .update(cx, |i, cx| i.set_value(surface_text, window, cx));
        self.power
            .theme_fg_input
            .update(cx, |i, cx| i.set_value(fg_text, window, cx));
        for (picker, hex) in [
            (&self.power.theme_bg_picker, bg),
            (&self.power.theme_surface_picker, surface),
            (&self.power.theme_fg_picker, fg),
        ] {
            if let Some(hex) = hex {
                let color = crate::theme::swatch_hsla(hex);
                picker.update(cx, |picker, cx| picker.set_value(color, window, cx));
            }
        }
    }

    pub(super) fn save_theme_profile(&mut self, cx: &mut Context<SettingsView>) {
        let name = self
            .power
            .theme_name_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        if name.is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast("Enter a profile name first.", ToastTone::Warning, cx);
            });
            return;
        }
        self.state.update(cx, |s, cx| {
            s.save_theme_profile(&name, cx);
        });
    }

    pub(super) fn current_theme_profile(&self, cx: &gpui::App) -> ThemeProfile {
        let st = self.state.read(cx);
        ThemeProfile {
            name: self
                .power
                .theme_name_input
                .read(cx)
                .value()
                .trim()
                .to_owned(),
            base_preset: ThemeProfile::preset_id(st.theme_preset).to_owned(),
            accent_hex: st.accent_hex,
            background_hex: st.custom_background_hex,
            surface_hex: st.custom_surface_hex,
            foreground_hex: st.custom_foreground_hex,
            radius: st.corner_radius.as_str().to_owned(),
            high_contrast: st.high_contrast,
            compact_mode: st.compact_mode,
            ambient_background: st.ambient_background,
        }
        .normalized()
    }

    pub(super) fn write_theme_pack(
        &mut self,
        profile: &ThemeProfile,
        cx: &mut Context<SettingsView>,
    ) {
        let path = PathBuf::from(self.power.theme_export_input.read(cx).value().trim());
        if path.as_os_str().is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "Enter an export path for the theme pack.",
                    ToastTone::Warning,
                    cx,
                );
            });
            return;
        }
        let json = export_pack(profile);
        let result = (|| -> std::io::Result<()> {
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, json)
        })();
        self.state.update(cx, |s, cx| match result {
            Ok(()) => {
                s.log_event(format!(
                    "Exported theme pack `{}` to {}",
                    profile.name,
                    path.display()
                ));
                s.push_toast(
                    format!("Theme pack exported: {}", path.display()),
                    ToastTone::Success,
                    cx,
                );
            }
            Err(err) => s.push_toast(
                format!("Theme pack export failed: {err}"),
                ToastTone::Error,
                cx,
            ),
        });
    }

    pub(super) fn export_theme_pack(&mut self, cx: &mut Context<SettingsView>) {
        let profile = self.current_theme_profile(cx);
        self.write_theme_pack(&profile, cx);
    }

    pub(super) fn import_theme_pack(&mut self, cx: &mut Context<SettingsView>) {
        let path = PathBuf::from(self.power.theme_import_input.read(cx).value().trim());
        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(err) => {
                self.state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("Could not read theme pack: {err}"),
                        ToastTone::Error,
                        cx,
                    );
                });
                return;
            }
        };
        match import_pack(&raw) {
            Ok(profiles) => {
                let count = profiles.len();
                let names: Vec<String> = profiles.iter().map(|p| p.name.clone()).collect();
                self.state.update(cx, |s, cx| {
                    for profile in profiles {
                        upsert_profile(&mut s.theme_profiles, profile);
                    }
                    s.persist_prefs();
                    s.log_event(format!(
                        "Imported {count} theme profile(s): {}",
                        names.join(", ")
                    ));
                    s.push_toast(
                        format!("Imported {count} theme profile(s) — use Apply to activate one"),
                        ToastTone::Success,
                        cx,
                    );
                    cx.notify();
                });
            }
            Err(err) => {
                self.state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("Theme pack import failed: {err}"),
                        ToastTone::Error,
                        cx,
                    );
                });
            }
        }
    }
}
