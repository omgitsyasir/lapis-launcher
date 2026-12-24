//! The player's own colours, saved themes and theme files.

use rune::{Color, El, Tx, col, el, row, spacer, text};

use super::transfer::json_dialog;
use super::wrap;
use crate::icons;
use crate::logic::theme_profile::{
    ThemeProfile, export_pack, format_hex_color, import_pack, parse_hex_color, remove_profile,
    upsert_profile,
};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const BG: &str = "system.theme.bg";
const SURFACE: &str = "system.theme.surface";
const INK: &str = "system.theme.ink";
const ACCENT: &str = "system.theme.accent";
const NAME: &str = "system.theme.name";

/// The typed colour; an empty field is the theme's own, `Err` is not a colour.
fn typed(s: &State, key: &str) -> Result<Option<u32>, String> {
    match s.form.filled(key) {
        None => Ok(None),
        Some(raw) => match parse_hex_color(&raw) {
            Some(value) => Ok(Some(value)),
            None => Err(format!(
                "\u{201c}{raw}\u{201d} is not a colour; write it like #1b2740"
            )),
        },
    }
}

fn apply(s: &mut State) {
    let read = || {
        Ok::<_, String>([
            typed(s, BG)?,
            typed(s, SURFACE)?,
            typed(s, INK)?,
            typed(s, ACCENT)?,
        ])
    };
    match read() {
        Ok([bg, surface, ink, accent]) => {
            s.ui.custom_background_hex = bg;
            s.ui.custom_surface_hex = surface;
            s.ui.custom_foreground_hex = ink;
            // An empty accent keeps the one chosen above.
            s.ui.accent_hex = accent.or(s.ui.accent_hex);
            s.save_ui();
        }
        Err(error) => s.toast_bad("The colours were not changed", error),
    }
}

fn clear(s: &mut State) {
    s.ui.custom_background_hex = None;
    s.ui.custom_surface_hex = None;
    s.ui.custom_foreground_hex = None;
    s.ui.active_theme_profile = None;
    s.form.forget("system.theme.");
    s.save_ui();
}

/// What Lapis wears now, as a theme to save.
fn worn(s: &State, name: String) -> ThemeProfile {
    ThemeProfile {
        name,
        base_preset: ThemeProfile::preset_id(s.ui.preset()).into(),
        accent_hex: s.ui.accent_hex,
        background_hex: s.ui.custom_background_hex,
        surface_hex: s.ui.custom_surface_hex,
        foreground_hex: s.ui.custom_foreground_hex,
        radius: s.ui.corner_radius.clone(),
        high_contrast: s.ui.high_contrast,
        compact_mode: s.ui.compact_mode,
        ambient_background: s.ui.ambient_background,
    }
}

fn save(s: &mut State) {
    let Some(name) = s.form.filled(NAME) else {
        s.toast_bad("The theme needs a name", "Type one beside the button");
        return;
    };
    let theme = worn(s, name);
    let stored = upsert_profile(&mut s.ui.theme_profiles, theme);
    s.toast("Theme saved", stored.name.clone());
    s.ui.active_theme_profile = Some(stored.name);
    s.form.set(NAME, "");
    s.save_ui();
}

pub fn put_on(s: &mut State, name: &str) {
    let Some(theme) = s.ui.theme_profiles.iter().find(|p| p.name == name).cloned() else {
        return;
    };
    s.ui.set_preset(theme.preset());
    s.ui.accent_hex = theme.accent_hex;
    s.ui.custom_background_hex = theme.background_hex;
    s.ui.custom_surface_hex = theme.surface_hex;
    s.ui.custom_foreground_hex = theme.foreground_hex;
    s.ui.corner_radius = theme.radius;
    s.ui.high_contrast = theme.high_contrast;
    s.ui.compact_mode = theme.compact_mode;
    s.ui.ambient_background = theme.ambient_background;
    s.ui.active_theme_profile = Some(theme.name);
    for (key, value) in [
        (BG, theme.background_hex),
        (SURFACE, theme.surface_hex),
        (INK, theme.foreground_hex),
        (ACCENT, theme.accent_hex),
    ] {
        s.form
            .set(key, value.map(format_hex_color).unwrap_or_default());
    }
    s.save_ui();
}

fn export(name: &str, s: &mut State, tx: &mut Tx) {
    let theme = s.ui.theme_profiles.iter().find(|p| p.name == name);
    let Some(theme) = theme else { return };
    let pack = export_pack(theme);
    let safe: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    let options = json_dialog("Save the theme", Some(format!("lapis-theme-{safe}.json")));
    tx.save_file(options, move |s: &mut State, picked, _| match picked {
        Ok(Some(path)) => {
            let work = move || std::fs::write(&path, pack).map(|()| path);
            s.aside(work, |s, done| match done {
                Ok(path) => s.toast("Theme saved to a file", path.display().to_string()),
                Err(error) => s.toast_bad("The theme was not saved", error.to_string()),
            });
        }
        Ok(None) => {}
        Err(error) => s.toast_bad("The file dialog did not open", error.to_string()),
    });
}

fn import(_: &mut State, tx: &mut Tx) {
    let options = json_dialog("Choose a theme file", None);
    tx.open_file(options, |s: &mut State, picked, _| match picked {
        Ok(Some(path)) => s.aside(
            move || {
                let raw = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                import_pack(&raw)
            },
            take,
        ),
        Ok(None) => {}
        Err(error) => s.toast_bad("The file dialog did not open", error.to_string()),
    });
}

/// Adds the themes of a file and wears the first. One of the same name gets a number
/// instead of replacing what the player saved.
fn take(s: &mut State, read: Result<Vec<ThemeProfile>, String>) {
    let themes = match read {
        Ok(themes) => themes,
        Err(error) => return s.toast_bad("That is not a theme file", error),
    };
    let mut first = None;
    let count = themes.len();
    for mut theme in themes {
        let list = &s.ui.theme_profiles;
        if !list.contains(&theme) {
            let plain: String = theme.name.chars().take(42).collect();
            let mut number = 2;
            while list.iter().any(|p| p.name == theme.name) {
                theme.name = format!("{plain} ({number})");
                number += 1;
            }
        }
        let stored = upsert_profile(&mut s.ui.theme_profiles, theme);
        first.get_or_insert(stored.name);
    }
    if let Some(name) = first {
        put_on(s, &name);
    }
    let told = if count == 1 {
        "1 theme added".into()
    } else {
        format!("{count} themes added")
    };
    s.toast("Theme file loaded", told);
}

fn delete(s: &mut State, name: String) {
    let title = format!("Delete the theme \u{201c}{name}\u{201d}?");
    let detail = "Lapis keeps the colours it wears now. Save the theme to a file first if you may want it again.";
    s.confirm(title, detail, "Delete", true, move |s| {
        remove_profile(&mut s.ui.theme_profiles, &name);
        if s.ui.active_theme_profile.as_ref() == Some(&name) {
            s.ui.active_theme_profile = None;
        }
        s.save_ui();
    });
}

fn colour(s: &State, key: &'static str, name: &str, now: Color) -> El {
    let shown = parse_hex_color(s.form.get(key)).map_or(now, hex);
    let control = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            el().size(26.0, 26.0)
                .radius(round(7.0))
                .fill(shown)
                .border(1.0, edge()),
        )
        .child(
            field_enter(s, key, "#rrggbb", |s, _| apply(s))
                .grow(1.0)
                .shrink(),
        );
    labelled(name, "", control).w(190.0)
}

pub fn view(s: &State) -> El {
    let fields = wrap()
        .gap(16.0)
        .child(colour(s, BG, "Background", bg()))
        .child(colour(s, SURFACE, "Cards", surface()))
        .child(colour(s, INK, "Text", ink()))
        .child(colour(s, ACCENT, "Accent", blue()));
    let mut themes = col().w_full().gap(4.0);
    for (at, theme) in s.ui.theme_profiles.iter().enumerate() {
        themes = themes.child(saved(s, at, theme));
    }
    if s.ui.theme_profiles.is_empty() {
        themes = themes.child(note("No saved themes yet."));
    }
    col()
        .w_full()
        .gap(16.0)
        .child(note(
            "These colours go over the chosen theme. An empty field keeps the theme's own.",
        ))
        .child(fields)
        .child(
            wrap()
                .child(button("theme-apply", &icons::CHECK, "Use these colours").on_press(apply))
                .child(button("theme-clear", &icons::CLOSE, "Back to the theme").on_press(clear)),
        )
        .child(
            wrap()
                .center_y()
                .child(field_enter(s, NAME, "Name of the theme", |s, _| save(s)).w(220.0))
                .child(button("theme-save", &icons::SAVE, "Save as it is now").on_press(save))
                .child(
                    button("theme-import", &icons::FOLDER, "Load a theme file").on_press(import),
                ),
        )
        .child(themes)
}

fn saved(s: &State, at: usize, theme: &ThemeProfile) -> El {
    let on = s.ui.active_theme_profile.as_ref() == Some(&theme.name);
    let named = |run: fn(&mut State, String)| {
        let name = theme.name.clone();
        move |s: &mut State| run(s, name.clone())
    };
    let to_file = theme.name.clone();
    row()
        .key(format!("theme-row-{at}"))
        .w_full()
        .py(5.0)
        .gap(8.0)
        .center_y()
        .child(
            text(theme.name.clone())
                .font(STRONG)
                .color(if on { blue() } else { ink() })
                .truncate()
                .shrink(),
        )
        .child(spacer())
        .child(
            button(&format!("theme-use-{at}"), &icons::CHECK, "Use")
                .on_press(named(|s, name| put_on(s, &name))),
        )
        .child(
            button(&format!("theme-file-{at}"), &icons::SAVE, "To a file")
                .on_press(move |s: &mut State, tx: &mut Tx| export(&to_file, s, tx)),
        )
        .child(
            button(&format!("theme-delete-{at}"), &icons::TRASH, "Delete").on_press(named(delete)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_is_saved_worn_and_imported_beside_its_namesake() {
        let mut s = State::default();
        s.form.set(BG, "#102030");
        apply(&mut s);
        assert_eq!(s.ui.custom_background_hex, Some(0x102030));
        s.form.set(NAME, "Night");
        save(&mut s);
        clear(&mut s);
        assert_eq!(s.ui.custom_background_hex, None);
        put_on(&mut s, "Night");
        assert_eq!(s.ui.custom_background_hex, Some(0x102030));

        let other = ThemeProfile {
            name: "Night".into(),
            background_hex: Some(0xffffff),
            ..ThemeProfile::default()
        };
        take(&mut s, import_pack(&export_pack(&other)));
        let names: Vec<_> =
            s.ui.theme_profiles
                .iter()
                .map(|p| p.name.as_str())
                .collect();
        assert_eq!(names, ["Night", "Night (2)"]);
        assert_eq!(s.ui.theme_profiles[0].background_hex, Some(0x102030));
    }

    #[test]
    fn a_bad_colour_changes_nothing() {
        let mut s = State::default();
        s.form.set(BG, "#102030");
        s.form.set(INK, "white");
        apply(&mut s);
        assert_eq!(s.ui.custom_background_hex, None);
        assert!(s.live.notice.is_some_and(|n| n.bad));
    }
}
