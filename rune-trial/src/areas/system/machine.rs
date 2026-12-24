//! The System page: starting, closing, kiosk mode, the local API, backups and diagnostics.

use rune::{El, Tx, col};

use super::{api, transfer, wrap};
use crate::icons;
use crate::logic::diagnostics_export::{Report, export_bundle};
use crate::logic::{maintenance, startup};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

pub fn enter(s: &mut State) {
    api::fill_form(s);
    if s.prefs.frozen || crate::mode::mocked() {
        return;
    }
    let work = || std::env::current_exe().is_ok_and(|exe| startup::query_registered(&exe));
    s.aside(work, |s, starts| s.areas.system.starts = Some(starts));
}

/// Writes or removes the entry in Windows' list of programs to start.
fn start_with_windows(s: &mut State, on: bool) {
    s.ui.start_with_os = on;
    s.save_ui();
    if crate::mode::mocked() {
        s.toast(
            "Only a rehearsal",
            "The mock library does not change Windows",
        );
        return;
    }
    let work = move || {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        startup::set_registered(on, &exe)
    };
    s.aside(work, move |s, done| {
        s.areas.system.starts = done.as_ref().ok().copied();
        match done {
            Ok(starts) if starts == on => {
                let told = if on {
                    "Lapis starts with Windows"
                } else {
                    "Lapis no longer starts with Windows"
                };
                s.log(told);
            }
            Ok(_) => s.toast_bad(
                "Windows did not keep the change",
                "Try again, or see Task Manager's start-up list",
            ),
            Err(error) => s.toast_bad("Starting with Windows was not changed", error),
        }
    });
}

pub fn set_kiosk(s: &mut State, on: bool, tx: &mut Tx) {
    s.areas.system.kiosk = on;
    if on {
        s.toast(
            "Kiosk mode",
            "F11 brings the bars back, Ctrl K finds a game",
        );
    }
    tx.set_full_screen(on);
}

fn start_card(s: &State) -> El {
    let on = s.ui.start_with_os;
    let mut card = section("Starting and closing").child(toggle(
        "autostart",
        "Start with Windows",
        "Opens Lapis when you sign in.",
        on,
        |s| start_with_windows(s, !s.ui.start_with_os),
    ));
    let (label, tone) = startup::startup_status_label(s.areas.system.starts, on);
    if tone == "warn" && s.areas.system.starts.is_some() {
        card = card.child(setting(
            label,
            "Windows does not list this copy of Lapis, perhaps because it moved.",
            button("autostart-repair", &icons::REFRESH, "Repair")
                .on_press(|s: &mut State| start_with_windows(s, true)),
        ));
    }
    card.child(toggle(
        "tray",
        "Keep running in the tray",
        "Closing the window hides Lapis beside the clock instead of ending it.",
        s.prefs.to_tray,
        |s| {
            s.prefs.to_tray = !s.prefs.to_tray;
            s.prefs.tray_unset = false;
            s.prefs.save();
            // The older launcher's name for the same choice.
            s.ui.close_to_tray = s.prefs.to_tray;
            s.save_ui();
        },
    ))
    .child(
        toggle(
            "kiosk",
            "Kiosk mode",
            "Full screen without the top bar and the side rail, for a television or a handheld. F11 leaves it.",
            s.ui.kiosk_mode,
            |_| {},
        )
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.ui.kiosk_mode = !s.ui.kiosk_mode;
            s.save_ui();
            set_kiosk(s, s.ui.kiosk_mode, tx);
        }),
    )
    .child(toggle(
        "low-power",
        "Low-power drawing",
        "Draws on the processor. Try it if Lapis keeps a processor core busy while idle. Takes effect the next time Lapis starts.",
        s.prefs.low_power,
        |s| {
            s.prefs.low_power = !s.prefs.low_power;
            s.prefs.save();
        },
    ))
}

/// The facts a report starts with; no names, tokens or addresses.
fn facts(s: &State) -> Vec<String> {
    let installed = s.games.iter().filter(|g| g.installed).count();
    let on = s.extensions.iter().filter(|e| e.enabled).count();
    let updates = &s.areas.system.updates;
    vec![
        "Lapis Launcher diagnostic status".into(),
        format!("Version: {}", lapis_launcher_core::updates::CURRENT_VERSION),
        format!("Mode: {:?}", crate::mode::now()),
        format!("Data dir: {:?}", crate::extensions::data_dir()),
        format!(
            "Games: {} (installed {installed}, running {})",
            s.games.len(),
            s.live.runs.len()
        ),
        format!("Active transfers: {}", s.live.jobs.len()),
        format!("Extensions: {on} enabled / {} total", s.extensions.len()),
        format!("Engine: {:?}", s.live.closed.as_deref().unwrap_or("open")),
        format!("Update channel: {}", s.ui.update_channel),
        format!(
            "Available update: {:?}",
            updates.found.as_ref().map(|u| &u.version)
        ),
        format!(
            "Staged update: {:?}",
            updates.staged.as_ref().map(|u| &u.version)
        ),
        format!("Last update check: {:?}", s.ui.last_update_check),
        format!(
            "Local API enabled: {} (port {})",
            s.ui.api_enabled, s.ui.api_port
        ),
        format!(
            "Start with OS: {} (verified {:?})",
            s.ui.start_with_os, s.areas.system.starts
        ),
        format!("Kiosk: {}", s.areas.system.kiosk),
    ]
}

fn save_report(s: &mut State) {
    let report = Report {
        status: facts(s),
        log: s.areas.system.journal.log.iter().cloned().collect(),
        prefs: s.ui.clone(),
        data: crate::extensions::data_dir().filter(|_| !crate::mode::mocked()),
    };
    s.aside(
        move || export_bundle(&report),
        |s, done| match done {
            Ok(path) => {
                if let Some(folder) = path.parent().filter(|_| !s.prefs.frozen && !cfg!(test)) {
                    crate::system::open_folder(folder);
                }
                s.toast("Report saved", path.display().to_string());
            }
            Err(error) => s.toast_bad("The report was not saved", error.to_string()),
        },
    );
}

fn refresh(s: &mut State) {
    s.reload_library();
    s.ask(
        |backend| async move { backend.list_extensions().await },
        |s, read| {
            // The page reads them the way it does at the start.
            s.aside(crate::extensions::load, |s, list| s.extensions = list);
            match read {
                Ok(_) => s.toast(
                    "Refreshed",
                    "The library and the extensions were read again",
                ),
                Err(error) => s.toast_bad("The engine did not answer", error),
            }
        },
    );
}

fn help_card(s: &State) -> El {
    let engine = match &s.live.closed {
        Some(reason) => note(reason.clone()).color(red()),
        None if s.live.engine.is_none() => note("The engine is not running."),
        None => note("The engine is running.").color(green()),
    };
    let data =
        crate::extensions::data_dir().map_or("Not found".into(), |d| d.display().to_string());
    section("Data and diagnostics")
        .child(engine)
        .child(fact("Data folder", data))
        .child(note(
            "A report holds the activity log, crash reports and your settings, without secrets. Add it when you report a problem.",
        ))
        .child(
            wrap()
                .py(6.0)
                .child(button("open-data", &icons::FOLDER, "Open data folder").on_press(
                    |_: &mut State| {
                        if let Some(dir) = crate::extensions::data_dir() {
                            crate::system::open_folder(&dir);
                        }
                    },
                ))
                .child(button("open-crashes", &icons::FOLDER, "Open crash reports").on_press(
                    |s: &mut State| match crate::extensions::data_dir() {
                        Some(dir) if maintenance::crash_logs_dir(&dir).is_dir() => {
                            crate::system::open_folder(&maintenance::crash_logs_dir(&dir));
                        }
                        _ => s.toast("No crash reports", "Lapis has not crashed so far"),
                    },
                ))
                .child(button("save-report", &icons::SAVE, "Save a report").on_press(save_report))
                .child(button("refresh-all", &icons::REFRESH, "Read everything again").on_press(refresh))
                .child(
                    button("open-journal", &icons::CLOCK, "Activity log")
                        .on_press(super::journal::open_log),
                ),
        )
}

pub fn view(s: &State) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(start_card(s))
        .child(transfer::card(s))
        .child(help_card(s))
        .child(api::card(s))
}
