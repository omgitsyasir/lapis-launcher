//! The Appearance page.

use rune::{El, col, el, row, text};

use super::{rail, themes, ui_toggle, wrap};
use crate::logic::i18n::{self, Lang};
use crate::logic::prefs::{UI_SCALE_DEFAULT, UI_SCALE_MAX, UI_SCALE_MIN};
use crate::logic::theme::{CornerRadiusPreset, LapisThemePreset};
use crate::logic::theme_profile::ThemeProfile;
use crate::prefs::Prefs;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

/// Five per cent of the size everything is drawn for.
const STEP: f32 = UI_SCALE_DEFAULT * 0.05;

/// Larger, smaller or, with 0, the usual size.
pub fn scale(s: &mut State, steps: i32) {
    s.ui.ui_scale = match steps {
        0 => UI_SCALE_DEFAULT,
        n => (s.ui.ui_scale + n as f32 * STEP).clamp(UI_SCALE_MIN, UI_SCALE_MAX),
    };
    s.ui.ui_scale_defaulted = true;
    s.save_ui();
}

fn percent(s: &State) -> i32 {
    (s.ui.ui_scale / UI_SCALE_DEFAULT * 100.0).round() as i32
}

fn own_toggle(
    key: &'static str,
    title: &'static str,
    note: &'static str,
    on: bool,
    flip: fn(&mut Prefs),
) -> El {
    toggle(key, title, note, on, move |s| {
        flip(&mut s.prefs);
        s.prefs.save();
    })
}

/// A small window in the preset's colours.
fn preview(s: &State, preset: LapisThemePreset) -> El {
    let look = Look::preset(preset);
    let on = s.ui.preset() == preset;
    let line = |width: f32, color| el().w(width).h(5.0).radius(2.5).fill(color);
    let picture = col()
        .w_full()
        .h(66.0)
        .padding(10.0)
        .gap(7.0)
        .radius(round(8.0))
        .fill(look.bg)
        .border(1.0, look.edge)
        .child(line(46.0, look.ink))
        .child(line(70.0, look.muted))
        .child(
            row()
                .gap(6.0)
                .child(line(22.0, look.blue).h(12.0))
                .child(line(38.0, look.elevated).h(12.0)),
        );
    col()
        .key(format!("theme-{}", ThemeProfile::preset_id(preset)))
        .role("button")
        .label(preset.label())
        .focusable(true)
        .w(128.0)
        .padding(8.0)
        .gap(9.0)
        .radius(round(12.0))
        .fill(if on { blue().alpha(0.12) } else { veil(0.02) })
        .border(1.0, if on { blue() } else { edge() })
        .hover(veil(0.05))
        .on_press(move |s: &mut State| {
            s.ui.set_preset(preset);
            s.ui.active_theme_profile = None;
            s.save_ui();
        })
        .child(picture)
        .child(text(preset.label()).font(LABEL).color(ink()))
}

fn accents(s: &State) -> El {
    let mut line = row().flex_wrap().gap(9.0);
    for (name, value) in ACCENTS {
        let on = s.ui.accent_hex == Some(value);
        line = line.child(
            el().key(format!("accent-{value:06x}"))
                .role("button")
                .label(name)
                .help(name)
                .focusable(true)
                .size(30.0, 30.0)
                .radius(15.0)
                .center()
                .border(2.0, if on { ink() } else { edge().alpha(0.0) })
                .on_press(move |s: &mut State| {
                    s.ui.accent_hex = Some(value);
                    s.save_ui();
                })
                .child(el().size(22.0, 22.0).radius(11.0).fill(hex(value))),
        );
    }
    line.child(
        chip("accent-own", "The theme's own", s.ui.accent_hex.is_none()).on_press(
            |s: &mut State| {
                s.ui.accent_hex = None;
                s.save_ui();
            },
        ),
    )
}

fn colours(s: &State) -> El {
    let mut presets = wrap();
    for preset in LapisThemePreset::ALL {
        presets = presets.child(preview(s, *preset));
    }
    section(i18n::or("Theme", "appearance.theme_title"))
        .child(presets.py(6.0))
        .child(labelled(
            i18n::or("Accent colour", "appearance.accent_title"),
            "",
            accents(s),
        ))
        .child(ui_toggle(
            "adapt",
            "Take each game's colour from its artwork",
            "Off, every game uses the accent colour above.",
            s.ui.adapt_artwork,
            |ui| ui.adapt_artwork = !ui.adapt_artwork,
        ))
        .child(ui_toggle(
            "contrast",
            i18n::or("High contrast", "appearance.high_contrast"),
            i18n::or(
                "Stronger lines and brighter quiet text, with any theme.",
                "appearance.high_contrast_desc",
            ),
            s.ui.high_contrast,
            |ui| ui.high_contrast = !ui.high_contrast,
        ))
}

fn sizes(s: &State) -> El {
    let step = |key: &str, label: &str, steps: i32| {
        chip(key, label, false).on_press(move |s: &mut State| scale(s, steps))
    };
    let size = row()
        .gap(8.0)
        .center_y()
        .child(step("scale-down", "−", -1).label("Smaller"))
        .child(
            row()
                .w(52.0)
                .center()
                .child(text(format!("{} %", percent(s))).font(STRONG).color(ink())),
        )
        .child(step("scale-up", "+", 1).label("Larger"))
        .child(step("scale-reset", i18n::or("Reset", "common.reset"), 0));
    let corners: Vec<(&str, &str)> = CornerRadiusPreset::ALL
        .iter()
        .map(|c| (c.as_str(), c.label()))
        .collect();
    let languages: Vec<(&str, &str)> = Lang::ALL.iter().map(|l| (l.as_str(), l.label())).collect();
    section("Size, shape and language")
        .child(setting(
            i18n::or("Size of everything", "appearance.ui_scale"),
            "Ctrl + and Ctrl − change it anywhere, Ctrl 0 resets it. A small window limits it.",
            size,
        ))
        .child(ui_toggle(
            "compact",
            i18n::or("Compact mode", "appearance.compact"),
            i18n::or(
                "Draws everything a little smaller, so more fits.",
                "appearance.compact_desc",
            ),
            s.ui.compact_mode,
            |ui| ui.compact_mode = !ui.compact_mode,
        ))
        .child(setting(
            i18n::or("Corners", "appearance.radius"),
            "",
            choice(
                "corners",
                &corners,
                s.ui.radius_preset().as_str(),
                |s, to| {
                    s.ui.corner_radius = to.into();
                    s.save_ui();
                },
            ),
        ))
        .child(setting(
            i18n::or("Language", "appearance.language"),
            i18n::or(
                "Spanish covers the navigation and the main settings; the rest stays English.",
                "appearance.language_desc",
            ),
            choice(
                "language",
                &languages,
                Lang::from_pref(&s.ui.language).as_str(),
                |s, to| {
                    s.ui.language = to.into();
                    s.save_ui();
                },
            ),
        ))
}

fn movement(s: &State) -> El {
    let now = match (s.ui.reduce_motion, s.prefs.motion) {
        (true, _) => "less",
        (_, true) => "on",
        _ => "windows",
    };
    let motion = choice(
        "motion",
        &[("on", "On"), ("windows", "As Windows"), ("less", "Reduced")],
        now,
        |s, to| {
            s.ui.reduce_motion = to == "less";
            s.prefs.motion = to != "windows";
            s.prefs.save();
            s.save_ui();
        },
    );
    section("Movement and light")
        .child(setting(
            "Animations",
            "\u{201c}As Windows\u{201d} follows its setting for animation effects.",
            motion,
        ))
        .child(own_toggle(
            "carousel",
            "Turn the featured card by itself",
            "Moves to the next game every six seconds and waits while the pointer is over it.",
            s.prefs.carousel,
            |p| p.carousel = !p.carousel,
        ))
        .child(own_toggle(
            "glow",
            "Artwork glow",
            "Lets the game's colours light the window behind it.",
            s.prefs.glow,
            |p| p.glow = !p.glow,
        ))
        .child(ui_toggle(
            "ambient",
            i18n::or("Ambient background", "appearance.ambient"),
            "A faint light in the accent colour behind every page.",
            s.ui.ambient_background,
            |ui| ui.ambient_background = !ui.ambient_background,
        ))
}

fn overlay(s: &State) -> El {
    let words = if s.engine_hud() {
        "The HUD extension is on and shows instead. Turn it off under Extensions to use this one."
    } else if crate::hud::present() {
        "Clock, session time, CPU, GPU and memory in a corner. Ctrl+Alt+H hides it."
    } else {
        "The HUD program is missing beside Lapis. Install Lapis again to get it back."
    };
    section("In-game HUD").child(own_toggle(
        "hud",
        "Show the HUD while a game runs",
        words,
        s.prefs.hud,
        |p| p.hud = !p.hud,
    ))
}

pub fn view(s: &State) -> El {
    let own = "Your own colours and theme files";
    col()
        .w_full()
        .gap(16.0)
        .child(colours(s))
        .child(folding(s, "system.themes", own, || themes::view(s)))
        .child(sizes(s))
        .child(movement(s))
        .child(folding(
            s,
            "system.rail",
            i18n::or("Side rail", "appearance.sidebar"),
            || rail::editor(s),
        ))
        .child(overlay(s))
        .child(folding(
            s,
            "system.shortcuts",
            i18n::or("Keyboard shortcuts", "appearance.shortcuts"),
            super::keys::shortcuts,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_steps_by_five_and_stays_within_limits() {
        let mut s = State::default();
        scale(&mut s, 1);
        assert_eq!(percent(&s), 105);
        for _ in 0..40 {
            scale(&mut s, 1);
        }
        assert_eq!(percent(&s), 150);
        scale(&mut s, 0);
        assert_eq!(percent(&s), 100);
    }
}
