//! The dialog that writes one script or points at a file.

use lapis_domain::{MAX_TIMEOUT_SECONDS, MIN_TIMEOUT_SECONDS, Os, ScriptHook, ScriptShell};
use lapis_engine::Hook;
use rune::{El, FileDialogOptions, Tx, col, row};

use super::hooks::{self, Owner, shell_name};
use super::{args, shared::*};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const TEXT: &str = "launch.hook.text";
const PATH: &str = "launch.hook.path";
const ARGS: &str = "launch.hook.args";
const TIMEOUT: &str = "launch.hook.timeout";

pub struct Draft {
    owner: Owner,
    hook: Hook,
    file: bool,
    shell: ScriptShell,
    go_on: bool,
    run_global: bool,
    problem: Option<String>,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            owner: None,
            hook: Hook::PreLaunch,
            file: false,
            shell: ScriptShell::default_for(here()),
            go_on: false,
            run_global: true,
            problem: None,
        }
    }
}

fn here() -> Os {
    match std::env::consts::OS {
        "windows" => Os::Windows,
        "macos" => Os::Macos,
        _ => Os::Linux,
    }
}

pub fn open(s: &mut State, owner: Owner, hook: Hook, now: Option<&ScriptHook>) {
    let script = now.cloned().unwrap_or_default();
    let usual = Draft::default();
    s.areas.launch.hook = Draft {
        owner,
        hook,
        file: !script.path.trim().is_empty(),
        shell: script.shell.unwrap_or(usual.shell),
        go_on: script.continue_on_error,
        run_global: script.run_global,
        problem: None,
    };
    s.form.set(TEXT, script.script.unwrap_or_default());
    s.form.set(PATH, script.path);
    s.form.set(ARGS, args::join(&script.arguments));
    let timeout = script.timeout_seconds.map(|t| t.to_string());
    s.form.set(TIMEOUT, timeout.unwrap_or_default());
    s.show(dialog);
}

fn read(s: &State) -> Result<ScriptHook, String> {
    let draft = &s.areas.launch.hook;
    let (least, most) = (MIN_TIMEOUT_SECONDS, MAX_TIMEOUT_SECONDS);
    let timeout_seconds = match s.form.filled(TIMEOUT) {
        None => None,
        Some(typed) => {
            let seconds = typed.parse().ok().filter(|t| (least..=most).contains(t));
            Some(seconds.ok_or(format!("The time limit is {least} to {most} seconds."))?)
        }
    };
    let mut script = ScriptHook {
        arguments: args::split(s.form.get(ARGS))?,
        timeout_seconds,
        continue_on_error: draft.go_on,
        run_global: draft.run_global,
        ..ScriptHook::default()
    };
    if draft.file {
        script.path = s.form.filled(PATH).ok_or("Choose the script file.")?;
        if !std::path::Path::new(&script.path).is_absolute() {
            return Err("The script file needs a full path. Use Browse to pick it.".into());
        }
    } else {
        // As typed: leading spaces can matter to a shell.
        let words = s.form.get(TEXT);
        if words.trim().is_empty() {
            return Err("Write what the script does.".into());
        }
        script.script = Some(words.to_string());
        script.shell = Some(draft.shell);
    }
    script.check(here()).map_err(|e| e.to_string())?;
    Ok(script)
}

fn save(s: &mut State) {
    match read(s) {
        Ok(script) => {
            let (owner, hook) = (s.areas.launch.hook.owner, s.areas.launch.hook.hook);
            s.areas.launch.hook.problem = None;
            hooks::save(s, owner, hook, Some(script), |s| {
                s.close_dialog();
                let on = s.areas.launch.scripts.ready().is_some_and(|x| x.enabled);
                if on {
                    s.toast("Script saved", "It runs from the next start on.");
                } else {
                    s.toast("Script saved", "It runs once “Run scripts” is on.");
                }
            });
        }
        Err(why) => s.areas.launch.hook.problem = Some(why),
    }
}

fn browse(_: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Choose the script".into(),
        add_to_recent: false,
        ..FileDialogOptions::default()
    };
    tx.open_file(options, |s: &mut State, picked, _| {
        if let Ok(Some(path)) = picked {
            s.form.set(PATH, path.to_string_lossy());
        }
    });
}

fn words(s: &State, draft: &Draft) -> El {
    let mut shells = row().flex_wrap().gap(6.0);
    let all = [ScriptShell::Powershell, ScriptShell::Cmd, ScriptShell::Sh];
    for shell in all.into_iter().filter(|shell| shell.supported_on(here())) {
        let name = shell_name(shell);
        shells = shells.child(
            chip(&format!("hook-{name}"), name, draft.shell == shell)
                .on_press(move |s: &mut State| s.areas.launch.hook.shell = shell),
        );
    }
    col()
        .w_full()
        .gap(14.0)
        .child(area(s, TEXT, "One command on each line", 130.0))
        .child(labelled("Runs in", "", shells))
}

fn dialog(s: &State) -> El {
    let draft = &s.areas.launch.hook;
    let kind = choice(
        "hook-kind",
        &[("text", "Write it here"), ("file", "Use a file")],
        if draft.file { "file" } else { "text" },
        |s, picked| s.areas.launch.hook.file = picked == "file",
    );
    let what = if draft.file {
        row()
            .w_full()
            .gap(8.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .child(field(s, PATH, "C:\\Scripts\\before.ps1")),
            )
            .child(
                button("hook-browse", &icons::FOLDER, "Browse")
                    .h(38.0)
                    .on_press(browse),
            )
    } else {
        words(s, draft)
    };
    let small = row()
        .w_full()
        .gap(14.0)
        .items_start()
        .child(col().grow(1.0).shrink().child(labelled(
            "Arguments",
            "",
            field(s, ARGS, "Optional"),
        )))
        .child(
            col()
                .w(170.0)
                .child(labelled("Give up after, in s", "", field(s, TIMEOUT, "60"))),
        );
    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(kind)
        .child(what)
        .child(small)
        .child(toggle(
            "hook-go-on",
            "Go on when it fails",
            "Otherwise a failure before the game keeps it from starting.",
            draft.go_on,
            |s| s.areas.launch.hook.go_on ^= true,
        ));
    if draft.owner.is_some() {
        body = body.child(toggle(
            "hook-global",
            "Run the script for all games first",
            "",
            draft.run_global,
            |s| s.areas.launch.hook.run_global ^= true,
        ));
    }
    if let Some(why) = &draft.problem {
        body = body.child(warning(red(), why));
    }
    let label = if busy(s, "hooks") {
        "Saving…"
    } else {
        "Save"
    };
    let end = row()
        .gap(10.0)
        .child(
            button("hook-no", &icons::CLOSE, "Cancel")
                .h(38.0)
                .on_press(|s: &mut State| s.close_dialog()),
        )
        .child(primary("hook-yes", label).on_press(save));
    dialog_card(hooks::name(draft.hook), 600.0, body, end)
}
