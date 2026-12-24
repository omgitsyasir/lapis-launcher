//! The dialog that adds or changes one launch option.

use lapis_domain::{ActionKind, LaunchAction, Runtime};
use rune::{El, FileDialogOptions, ScrollSpec, Tx, col, el, row};

use super::action_list::{self, Change};
use super::actions::{kind_name, runtime_name};
use super::{args, shared::*};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const NAME: &str = "launch.action.name";
const EXE: &str = "launch.action.exe";
const ARGS: &str = "launch.action.args";
const FOLDER: &str = "launch.action.folder";
const ENV: &str = "launch.action.env";

#[derive(Default)]
pub struct Draft {
    /// Carries what the form does not show: its id, DLC, branch and systems.
    action: LaunchAction,
    problem: Option<String>,
}

pub fn open(s: &mut State, action: &LaunchAction) {
    s.form.set(NAME, action.name.clone());
    s.form.set(EXE, action.executable.clone());
    s.form.set(ARGS, args::join(&action.arguments));
    let folder = action.working_dir.clone();
    s.form.set(FOLDER, folder.unwrap_or_default());
    s.form.set(ENV, args::join_env(&action.env));
    s.areas.launch.action = Draft {
        action: action.clone(),
        problem: None,
    };
    s.show(dialog);
}

fn read(s: &State) -> Result<LaunchAction, String> {
    Ok(LaunchAction {
        name: s.form.filled(NAME).ok_or("Give the option a name.")?,
        executable: s.form.filled(EXE).ok_or("Choose what it runs.")?,
        arguments: args::split(s.form.get(ARGS))?,
        working_dir: s.form.filled(FOLDER),
        env: args::split_env(s.form.get(ENV))?,
        ..s.areas.launch.action.action.clone()
    })
}

fn save(s: &mut State) {
    match read(s) {
        Ok(action) => {
            s.areas.launch.action.problem = None;
            action_list::save(s, Change::Put(Box::new(action)), |s| {
                s.close_dialog();
                s.toast("Launch option saved", "It is ready for the next Play.");
            });
        }
        Err(why) => s.areas.launch.action.problem = Some(why),
    }
}

fn install_dir(s: &State) -> Option<std::path::PathBuf> {
    let id = s.areas.launch.game.id?.to_string();
    s.entities.get(&id)?.install_dir.clone()
}

/// Lets the player pick; inside the game's folder the path stays relative, so it still works
/// when the game moves.
fn browse(s: &mut State, tx: &mut Tx, key: &'static str) {
    let install = install_dir(s);
    let options = FileDialogOptions {
        title: "Choose what to run or where".into(),
        directory: install.clone(),
        add_to_recent: false,
        ..FileDialogOptions::default()
    };
    let take = move |s: &mut State, picked: rune::FileDialogResult, _: &mut Tx| {
        if let Ok(Some(path)) = picked {
            let inside = install.as_deref().and_then(|d| path.strip_prefix(d).ok());
            let shown = inside.unwrap_or(&path).to_string_lossy().into_owned();
            s.form.set(key, shown);
        }
    };
    if key == EXE {
        tx.open_file(options, take);
    } else {
        tx.open_folder(options, take);
    }
}

fn picked(s: &State, key: &'static str, hint: &str) -> El {
    row()
        .w_full()
        .gap(8.0)
        .child(col().grow(1.0).shrink().child(field(s, key, hint)))
        .child(
            button(&format!("{key}.browse"), &icons::FOLDER, "Browse")
                .h(38.0)
                .on_press(move |s: &mut State, tx: &mut Tx| browse(s, tx, key)),
        )
}

fn chips<T: Copy + PartialEq + 'static>(
    key: &str,
    all: &[(T, &'static str)],
    now: T,
    pick: fn(&mut LaunchAction, T),
) -> El {
    let mut line = row().flex_wrap().gap(6.0);
    for (value, name) in all.iter().copied() {
        line = line.child(
            chip(&format!("{key}-{name}"), name, value == now)
                .on_press(move |s: &mut State| pick(&mut s.areas.launch.action.action, value)),
        );
    }
    line
}

fn dialog(s: &State) -> El {
    let draft = &s.areas.launch.action;
    let kinds = [
        ActionKind::Game,
        ActionKind::Tool,
        ActionKind::Config,
        ActionKind::Server,
        ActionKind::Editor,
        ActionKind::Other,
    ]
    .map(|kind| (kind, kind_name(kind)));
    let runtimes = [Runtime::Native, Runtime::Wine, Runtime::Proton].map(|r| (r, runtime_name(r)));
    let mut form = col()
        .w_full()
        .gap(14.0)
        .child(labelled("Name", "", field(s, NAME, "Play")))
        .child(labelled(
            "Runs",
            "Inside the game's folder, or a full path.",
            picked(s, EXE, "bin/game.exe"),
        ))
        .child(labelled(
            "Arguments",
            "Put quotes around values with spaces.",
            field(s, ARGS, "-windowed --profile \"My name\""),
        ))
        .child(labelled(
            "Starts in",
            "Leave empty for the game's folder.",
            picked(s, FOLDER, "The game's folder"),
        ))
        .child(labelled(
            "Environment variables",
            "One NAME=value on each line.",
            area(s, ENV, "DXVK_HUD=fps", 76.0),
        ))
        .child(labelled(
            "Is a",
            "",
            chips("kind", &kinds, draft.action.kind, |a, kind| a.kind = kind),
        ))
        .child(labelled(
            "Runs with",
            "Wine and Proton are for Windows games on Linux.",
            chips("runtime", &runtimes, draft.action.runtime, |a, r| {
                a.runtime = r
            }),
        ));
    if !draft.action.is_primary {
        form = form.child(note("The star in the list makes an option the usual one."));
    }
    let mut body = col().w_full().gap(12.0).child(
        el().w_full()
            .h(400.0)
            .scroll(ScrollSpec::default())
            .child(form),
    );
    if let Some(why) = &draft.problem {
        body = body.child(warning(red(), why));
    }
    let saving = busy(s, "actions");
    let end = row()
        .gap(10.0)
        .child(
            button("action-no", &icons::CLOSE, "Cancel")
                .h(38.0)
                .on_press(|s: &mut State| s.close_dialog()),
        )
        .child(primary("action-yes", if saving { "Saving…" } else { "Save" }).on_press(save));
    let title = if draft.action.id.is_empty() {
        "Add a launch option"
    } else {
        "Edit launch option"
    };
    dialog_card(title, 600.0, body, end)
}
