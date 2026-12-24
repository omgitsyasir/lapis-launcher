//! The Steam emulator a game runs with, and where its saves then are.

use lapis_engine::EmulatorSaves;
use lapis_launcher_core::EmulatorStatus;
use lapis_launcher_core::emulator_binding::EmulatorCandidate;
use rune::{El, col, row};

use super::{emulator_bind, load, shared::*, tree};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, choice, fact, note, section};

/// Why the emulator would harm this game, when files of another one are there.
pub fn conflict(status: &EmulatorStatus) -> Option<String> {
    if status.conflicts.is_empty() {
        return None;
    }
    let files = status.conflicts.join(", ");
    Some(format!(
        "The game folder holds another Steam emulator ({files}). Replacing it can crash the \
         game, so none can be added while those files are there."
    ))
}

pub fn state_badge(candidate: &EmulatorCandidate) -> El {
    if candidate.usable {
        badge("Ready", green())
    } else if !candidate.enabled {
        badge("Off", amber())
    } else {
        badge("Not usable", red())
    }
}

fn packages(status: &EmulatorStatus) -> El {
    let mut list = col().w_full().gap(8.0);
    let bound = status.binding.as_ref().map(|b| b.extension_id.as_str());
    for candidate in &status.candidates {
        let mut badges = vec![state_badge(candidate)];
        if bound.is_some_and(|id| id.eq_ignore_ascii_case(&candidate.id)) {
            badges.push(badge("Used here", blue()));
        }
        let mut detail = candidate.id.clone();
        if !candidate.replaces.is_empty() {
            detail += &format!("\nReplaces {}", candidate.replaces.join(", "));
        }
        if let Some(problem) = &candidate.problem {
            detail += &format!("\n{problem}");
        }
        let name = format!("{} {}", candidate.display_name, candidate.version);
        let key = format!("emulator-{}", candidate.id);
        list = list.child(entry(key, heading(&name, badges), detail, col()));
    }
    list
}

fn remarks(status: &EmulatorStatus) -> Vec<El> {
    let info = &status.info;
    let mut list = Vec::new();
    if let Some(why) = conflict(status) {
        list.push(warning(amber(), &why));
    }
    if !info.overlay_blocked.is_empty() {
        let why = info.overlay_blocked.join(", ");
        list.push(warning(
            red(),
            &format!("The game is protected ({why}), so nothing is added to it."),
        ));
    }
    if info.overlay_ask_first {
        list.push(note(
            "Protection is recorded for this game. Lapis asks before it adds the emulator.",
        ));
    }
    list.extend(info.protection_notice.clone().map(note));
    if info.install_origin == lapis_engine::InstallOrigin::Adopted {
        list.push(note(
            "The game folder was here before Lapis, so Lapis did not install these files.",
        ));
    }
    list.extend(status.scan_error.as_ref().map(|e| note(e.message.clone())));
    list
}

/// The emulator the game was given, by name.
fn bound_name(status: &EmulatorStatus) -> Option<String> {
    let binding = status.binding.as_ref()?;
    let package = status.candidates.iter();
    let mut package = package.filter(|c| c.id.eq_ignore_ascii_case(&binding.extension_id));
    Some(package.next().map_or_else(
        || format!("{} (no longer installed)", binding.extension_id),
        |c| format!("{} {}", c.display_name, c.version),
    ))
}

/// The same in a few words, for the game's first page. `None` until it is known.
pub fn in_short(s: &State) -> Option<String> {
    let status = s.areas.launch.game.emulator.ready()?;
    Some(bound_name(status).unwrap_or_else(|| "None added".into()))
}

fn bound(status: &EmulatorStatus) -> El {
    let (Some(binding), Some(name)) = (&status.binding, bound_name(status)) else {
        return note("No emulator is added. The game talks to the Steam client itself.");
    };
    let app = binding.app_id.clone().unwrap_or_else(|| "Unknown".into());
    let agreed = if binding.confirmed { "Yes" } else { "Not yet" };
    let mut list = col()
        .w_full()
        .gap(2.0)
        .child(fact("Emulator", name))
        .child(fact("Steam app ID", app))
        .child(fact("Confirmed", agreed));
    for remark in &binding.notes {
        list = list.child(note(remark.clone()));
    }
    list
}

pub fn card(s: &State, _: usize) -> El {
    let status = &s.areas.launch.game.emulator;
    let end = match status.ready() {
        Some(status) => {
            let label = if status.binding.is_some() {
                "Change…"
            } else {
                "Add…"
            };
            let mut end = row().gap(8.0).child(
                button("emulator-bind", &icons::EMULATOR, label)
                    .on_press(|s: &mut State| emulator_bind::open(s)),
            );
            if status.binding.is_some() {
                let clear = |s: &mut State| emulator_bind::ask_clear(s);
                end = end.child(work_button(
                    s,
                    "emulator-clear",
                    &icons::TRASH,
                    "Remove",
                    clear,
                ));
            }
            end
        }
        None => col(),
    };
    let body = status.view("Looking at the game's Steam files…", |status| {
        let mut body = col().w_full().gap(10.0).child(bound(status));
        body = remarks(status).into_iter().fold(body, El::child);
        if let Some(targets) = status.targets.as_ref().filter(|t| !t.is_empty()) {
            let folders = targets
                .iter()
                .map(|t| if t.is_empty() { "the game's folder" } else { t });
            let folders: Vec<_> = folders.collect();
            body = body.child(fact("Would replace files in", folders.join(", ")));
        }
        if status.candidates.is_empty() {
            return body.child(note(
                "No emulator is installed. Emulators are extensions; add one there first.",
            ));
        }
        let title = format!("Installed emulators ({})", status.candidates.len());
        body.child(details(s, "launch.emulators", &title, || packages(status)))
    });
    super::shared::card(&icons::EMULATOR, "Steam emulator", end).child(body)
}

fn set_mode(s: &mut State, shared: bool) {
    let mode = if shared {
        EmulatorSaves::Shared
    } else {
        EmulatorSaves::PerGame
    };
    act(
        s,
        "emulator-mode",
        "The save folder was not changed",
        move |b| async move { b.set_emulator_saves_mode(mode).await },
        move |s, ()| {
            s.areas.launch.shared_saves = Loaded::Ready(mode);
            s.toast(
                "Save folder changed",
                "It counts for every game from its next start. Files already there stay where \
                 they are.",
            );
            load::saves(s);
        },
    );
}

fn mode_choice(mode: EmulatorSaves) -> El {
    let now = if mode == EmulatorSaves::Shared {
        "shared"
    } else {
        "own"
    };
    let modes = [
        ("own", "One folder for each game"),
        ("shared", "The emulator's shared folder"),
    ];
    choice("emulator-mode", &modes, now, |s, picked| {
        set_mode(s, picked == "shared");
    })
}

/// The same choice in the settings, for every game.
pub fn mode_card(s: &State) -> El {
    let mode = &s.areas.launch.shared_saves;
    section("Saves of emulated games")
        .child(note(
            "Where Steam emulators write saves. The history keeps them either way.",
        ))
        .child(mode.view("Reading the setting…", |mode| mode_choice(*mode)))
}

pub fn saves_card(s: &State, _: usize) -> El {
    let body = s
        .areas
        .launch
        .game
        .save_dir
        .view("Looking for the folder…", |dir| {
            let folder = if dir.exists {
                let path = dir.path.clone();
                button("emulator-open", &icons::EXTERNAL, "Open")
                    .on_press(move |_: &mut State| tree::open(&path))
            } else {
                note("Made at the first start")
            };
            col()
                .w_full()
                .gap(10.0)
                .child(entry(
                    "emulator-folder".into(),
                    heading("Folder", []),
                    dir.path.display().to_string(),
                    folder,
                ))
                .child(mode_choice(dir.mode))
                .child(note(
                    "For all games. The saves are kept in the history either way.",
                ))
        });
    super::shared::card(&icons::EMULATOR, "Emulator saves", col()).child(body)
}
