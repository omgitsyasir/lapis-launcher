//! Adding a Steam emulator to a game, after the player agrees to what it changes.

use lapis_launcher_core::EmulatorStatus;
use rune::{El, ScrollSpec, col, el, row};

use super::emulator::{conflict, state_badge};
use super::{load, shared::*};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const APP: &str = "launch.bind.app";

#[derive(Default)]
pub struct Draft {
    package: Option<String>,
    problem: Option<String>,
}

pub fn open(s: &mut State) {
    let Some(status) = s.areas.launch.game.emulator.ready() else {
        return;
    };
    let usable = status.candidates.iter().filter(|c| c.usable);
    let bound = status.binding.as_ref();
    let same = |id: &str| bound.is_some_and(|b| b.extension_id.eq_ignore_ascii_case(id));
    let mut usable: Vec<&str> = usable.map(|c| c.id.as_str()).collect();
    usable.sort_by_key(|id| !same(id));
    let package = usable.first().map(|id| id.to_string());
    let detected = s.areas.launch.game.id.map(|id| id.to_string());
    let detected =
        detected.and_then(|id| s.entities.get(&id)?.probe.as_ref()?.detected_app_id.clone());
    let app = bound.and_then(|b| b.app_id.clone());
    let app = app.or(status.suggested_app_id.clone()).or(detected);
    s.form.set(APP, app.unwrap_or_default());
    s.areas.launch.bind = Draft {
        package,
        problem: None,
    };
    s.show(dialog);
}

/// What the form asks for, or what is missing.
fn wanted(s: &State, status: &EmulatorStatus) -> Result<(String, String), String> {
    if let Some(why) = conflict(status) {
        return Err(why);
    }
    let package = s.areas.launch.bind.package.clone();
    let package = package.ok_or("Choose an emulator that is ready.")?;
    let app = s.form.filled(APP).ok_or("Enter the game's Steam app ID.")?;
    if !lapis_launcher_core::emulator_binding::valid_app_id(&app) {
        return Err("A Steam app ID is a number of up to 10 digits.".into());
    }
    Ok((package, app))
}

fn bind(s: &mut State) {
    let page = &s.areas.launch.game;
    let (Some(id), Some(status)) = (page.id, page.emulator.ready()) else {
        return;
    };
    let (package, app) = match wanted(s, status) {
        Ok(wanted) => wanted,
        Err(why) => {
            s.areas.launch.bind.problem = Some(why);
            return;
        }
    };
    act(
        s,
        "emulator-bind",
        "The emulator was not added",
        move |b| async move { b.bind_emulator(id, package, app, true, None).await },
        move |s, status| {
            take(s, id, status);
            s.close_dialog();
            s.toast("Emulator added", "The game uses it from its next start.");
        },
    );
}

fn take(s: &mut State, id: uuid::Uuid, status: EmulatorStatus) {
    if s.areas.launch.game.id == Some(id) {
        s.areas.launch.game.emulator = Loaded::Ready(status);
        load::save_dir(s);
    }
}

pub fn ask_clear(s: &mut State) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    s.confirm(
        "Remove the emulator from this game?",
        "The game talks to the Steam client again from its next start. Its emulator saves stay \
         on this PC, but the game may not find them without the emulator.",
        "Remove",
        true,
        move |s| {
            act(
                s,
                "emulator-clear",
                "The emulator was not removed",
                move |b| async move { b.clear_emulator(id).await },
                move |s, status| {
                    take(s, id, status);
                    s.toast("Emulator removed", "Its saves are still on this PC.");
                },
            );
        },
    );
}

fn dialog(s: &State) -> El {
    let draft = &s.areas.launch.bind;
    let Some(status) = s.areas.launch.game.emulator.ready() else {
        return dialog_card("Steam emulator", 520.0, note("Reading…"), closer());
    };
    let mut list = col().w_full().gap(8.0);
    for candidate in &status.candidates {
        let on = draft.package.as_deref() == Some(candidate.id.as_str());
        let mut badges = vec![state_badge(candidate)];
        if on {
            badges.push(badge("Chosen", blue()));
        }
        let name = format!("{} {}", candidate.display_name, candidate.version);
        let detail = candidate.problem.clone().unwrap_or_default();
        let key = format!("bind-{}", candidate.id);
        let mut line = entry(key, heading(&name, badges), detail, col());
        if candidate.usable {
            let id = candidate.id.clone();
            line = line
                .role("radio")
                .label(name)
                .focusable(true)
                .hover(veil(0.05))
                .on_press(move |s: &mut State| s.areas.launch.bind.package = Some(id.clone()));
        }
        list = list.child(line);
    }
    let tall = (status.candidates.len() as f32 * 74.0).clamp(20.0, 230.0);
    let mut body = col().w_full().gap(14.0);
    if status.candidates.is_empty() {
        body = body.child(note(
            "No emulator is installed. Emulators are extensions; add one there first.",
        ));
    } else {
        body = body.child(
            el().w_full()
                .h(tall)
                .scroll(ScrollSpec::default())
                .child(list),
        );
    }
    let targets = status.targets.as_ref().map(|t| t.len()).unwrap_or_default();
    body = body
        .child(labelled(
            "Steam app ID",
            "The number in the game's address on the Steam store.",
            field(s, APP, "504230"),
        ))
        .child(note(match targets {
            0 => "While the game runs, the emulator stands in for its Steam library. The \
                  original files come back when the game closes."
                .to_string(),
            n => format!(
                "While the game runs, the emulator stands in for its Steam library in {}. The \
                 original files come back when the game closes.",
                count(n, "folder")
            ),
        }));
    if let Some(why) = conflict(status) {
        body = body.child(warning(amber(), &why));
    } else if let Some(why) = &draft.problem {
        body = body.child(warning(red(), why));
    }
    let mut end = row().gap(10.0).child(closer());
    if status.conflicts.is_empty() && status.candidates.iter().any(|c| c.usable) {
        let label = if busy(s, "emulator-bind") {
            "Saving…"
        } else {
            "Use this emulator"
        };
        end = end.child(primary("bind-yes", label).on_press(bind));
    }
    dialog_card("Steam emulator", 560.0, body, end)
}

fn closer() -> El {
    button("bind-no", &icons::CLOSE, "Cancel")
        .h(38.0)
        .on_press(|s: &mut State| s.close_dialog())
}
