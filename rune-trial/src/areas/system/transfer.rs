//! The settings as a file: for a backup, or to take to another computer.

use std::path::{Path, PathBuf};

use chrono::Utc;
use lapis_launcher_core::Identity;
use rune::{El, FileDialogOptions, Tx};

use super::wrap;
use crate::icons;
use crate::logic::prefs::{self, UiPrefs};
use crate::logic::profile_transfer::{
    default_profile_file_name, export_profile_json, read_profile_file, write_profile_file,
};
use crate::state::State;
use crate::views::controls::*;

const IDENTITY: &str = "system.with-identity";

pub fn json_dialog(title: &str, file: Option<String>) -> FileDialogOptions {
    FileDialogOptions {
        title: title.into(),
        file_name: file,
        filters: vec![("JSON".into(), vec!["json".into()])],
        ..FileDialogOptions::default()
    }
}

fn export(s: &mut State, tx: &mut Tx) {
    let options = json_dialog(
        "Save your settings",
        Some(default_profile_file_name(Utc::now())),
    );
    let with_identity = s.form.unfolded.contains(IDENTITY);
    tx.save_file(options, move |s: &mut State, picked, _| match picked {
        Ok(Some(path)) if with_identity => s.ask(
            |backend| async move { backend.get_identity().await },
            move |s, identity| match identity {
                Ok(identity) => write(s, path, Some(identity)),
                Err(error) => s.toast_bad("The settings were not saved", error),
            },
        ),
        Ok(Some(path)) => write(s, path, None),
        Ok(None) => {}
        Err(error) => s.toast_bad("The file dialog did not open", error.to_string()),
    });
}

fn write(s: &mut State, path: PathBuf, identity: Option<Identity>) {
    let ui = s.ui.clone();
    let work = move || {
        let json = export_profile_json(&ui, identity.as_ref(), identity.is_some(), Utc::now());
        write_profile_file(&path, &json).map(|()| path)
    };
    s.aside(work, |s, done| match done {
        Ok(path) => s.toast("Settings saved", path.display().to_string()),
        Err(error) => s.toast_bad("The settings were not saved", error.to_string()),
    });
}

fn import(_: &mut State, tx: &mut Tx) {
    let options = json_dialog("Choose a settings file", None);
    tx.open_file(options, |s: &mut State, picked, _| match picked {
        Ok(Some(path)) => s.aside(move || read_profile_file(&path), offer),
        Ok(None) => {}
        Err(error) => s.toast_bad("The file dialog did not open", error.to_string()),
    });
}

fn offer(s: &mut State, read: Result<(UiPrefs, Option<Identity>), String>) {
    let (ui, identity) = match read {
        Ok(read) => read,
        Err(error) => return s.toast_bad("That is not a settings file", error),
    };
    let mut detail = String::from(
        "Your present settings are replaced; a copy of them is kept in the data folder. Your \
         games, saves and the local API stay as they are.",
    );
    if let Some(identity) = &identity {
        let name = &identity.account_name;
        detail += &format!(" The file also sets the Steam identity to \u{201c}{name}\u{201d}.");
    }
    s.confirm("Use these settings?", detail, "Use them", false, move |s| {
        let mocked = crate::mode::mocked() || s.prefs.frozen;
        let path = prefs::prefs_path().filter(|_| !mocked);
        s.aside(
            move || path.is_none_or(|path| set_aside(&path)),
            move |s, kept| {
                if kept {
                    take(s, ui, identity);
                } else {
                    let why = "Your present settings could not be copied first";
                    s.toast_bad("The settings were not changed", why);
                }
            },
        );
    });
}

/// Copies the settings file, if there is one yet, before others replace it.
fn set_aside(path: &Path) -> bool {
    !path.exists() || std::fs::copy(path, path.with_extension("before-import.json")).is_ok()
}

/// Wears the imported settings, but keeps what belongs to this computer.
fn take(s: &mut State, mut ui: UiPrefs, identity: Option<Identity>) {
    ui.api_enabled = s.ui.api_enabled;
    ui.api_port = s.ui.api_port;
    ui.api_token = s.ui.api_token.take();
    ui.start_with_os = s.ui.start_with_os;
    ui.snoozed_update_version = s.ui.snoozed_update_version.take();
    ui.last_update_check = s.ui.last_update_check.take();
    ui.onboarding_complete |= s.ui.onboarding_complete;
    s.ui = ui;
    s.save_ui();
    (s.prefs.to_tray, s.prefs.tray_unset) = (s.ui.close_to_tray, false);
    s.prefs.save();
    s.toast(
        "Settings taken over",
        "Kiosk mode follows the next time Lapis starts",
    );
    let Some(identity) = identity else { return };
    s.ask(
        move |backend| async move { backend.set_identity(identity).await },
        |s, set| match set {
            Ok(_) => s.log("The Steam identity came from the settings file"),
            Err(error) => s.toast_bad("The Steam identity was not changed", error),
        },
    );
}

pub fn card(s: &State) -> El {
    section("Backup of your settings")
        .child(note(
            "Looks, filters, limits and the other choices as one file. Passwords and access tokens are never in it.",
        ))
        .child(toggle(
            "with-identity",
            "Include the Steam identity",
            "The account name and Steam ID that games are given.",
            s.form.unfolded.contains(IDENTITY),
            |s| s.form.fold(IDENTITY),
        ))
        .child(
            wrap()
                .py(6.0)
                .child(button("profile-export", &icons::SAVE, "Save to a file").on_press(export))
                .child(button("profile-import", &icons::FOLDER, "Load from a file").on_press(import)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_import_keeps_what_belongs_to_this_computer() {
        let mut s = State::default();
        s.ui.api_enabled = true;
        s.ui.api_token = Some("0123456789abcdef".into());
        s.ui.start_with_os = true;
        let imported = UiPrefs {
            compact_mode: true,
            close_to_tray: true,
            ..UiPrefs::default()
        };
        take(&mut s, imported, None);
        assert!(s.prefs.to_tray);
        assert!(s.ui.compact_mode && s.ui.api_enabled && s.ui.start_with_os);
        assert_eq!(s.ui.api_token.as_deref(), Some("0123456789abcdef"));
    }

    #[test]
    fn the_present_settings_are_copied_first() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ui-prefs.json");
        assert!(set_aside(&path));
        std::fs::write(&path, "{\"mine\":1}").unwrap();
        assert!(set_aside(&path));
        let copy = dir.path().join("ui-prefs.before-import.json");
        assert_eq!(std::fs::read_to_string(copy).unwrap(), "{\"mine\":1}");
    }
}
