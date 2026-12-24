//! Scripts that run around a game: its own and those for every game.

use lapis_domain::{GameScripts, ScriptHook, ScriptShell, ScriptsSettings};
use lapis_engine::{EngineError, GameEntity, Hook, ScriptReport};
use lapis_launcher_core::{Backend, engine_error};
use rune::{El, col, row, text};
use uuid::Uuid;

use super::{args, hook_edit, load, shared::*};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, note, toggle};

pub const ALL: [Hook; 3] = [Hook::PreLaunch, Hook::PostLaunch, Hook::PostExit];

/// Whose script it is; `None` for every game's.
pub type Owner = Option<Uuid>;

pub fn name(hook: Hook) -> &'static str {
    match hook {
        Hook::PreLaunch => "Before the game starts",
        Hook::PostLaunch => "Once the game runs",
        Hook::PostExit => "After the game closes",
    }
}

fn when(hook: Hook) -> &'static str {
    match hook {
        Hook::PreLaunch => "Runs after the saves are checked. The game waits for it.",
        Hook::PostLaunch => "Runs right after the game was started.",
        Hook::PostExit => "Runs after the saves were kept.",
    }
}

pub fn shell_name(shell: ScriptShell) -> &'static str {
    match shell {
        ScriptShell::Powershell => "PowerShell",
        ScriptShell::Cmd => "Command prompt",
        ScriptShell::Sh => "Shell (sh)",
    }
}

pub fn slot(scripts: &mut GameScripts, hook: Hook) -> &mut Option<ScriptHook> {
    match hook {
        Hook::PreLaunch => &mut scripts.pre_launch,
        Hook::PostLaunch => &mut scripts.post_launch,
        Hook::PostExit => &mut scripts.post_exit,
    }
}

fn detail(script: &ScriptHook, own: bool) -> String {
    let mut parts = Vec::new();
    match script.script.as_deref().filter(|_| script.is_inline()) {
        Some(words) => {
            let shell = script.shell.map_or("Script", shell_name);
            parts.push(format!("{shell}: {}", short(words, 90)));
        }
        None => parts.push(script.path.clone()),
    }
    if !script.arguments.is_empty() {
        parts.push(format!("with {}", args::join(&script.arguments)));
    }
    let limit = script.timeout_seconds;
    let limit = limit.unwrap_or(lapis_domain::DEFAULT_TIMEOUT_SECONDS);
    parts.push(format!("at most {limit} s"));
    if script.continue_on_error {
        parts.push("goes on after a failure".into());
    }
    if own && script.run_global {
        parts.push("after the script for all games".into());
    }
    parts.join("  ·  ")
}

/// What the engine holds after a change.
enum Now {
    Game(Box<GameEntity>),
    All(Box<ScriptsSettings>),
}

/// Puts one script in place, or takes it out, in what the engine holds now. The other hooks
/// and the main switch are never written from memory.
async fn put(
    backend: Backend,
    owner: Owner,
    hook: Hook,
    script: Option<ScriptHook>,
) -> Result<Now, EngineError> {
    match owner {
        Some(id) => {
            let mut scripts = load::game(&backend, id).await?.scripts;
            *slot(&mut scripts, hook) = script;
            let game = backend.set_game_scripts(id, scripts).await?;
            Ok(Now::Game(Box::new(game)))
        }
        None => {
            let mut settings = backend.scripts_settings().await?;
            *slot(&mut settings.global, hook) = script;
            backend.set_scripts_settings(settings).await?;
            Ok(Now::All(Box::new(backend.scripts_settings().await?)))
        }
    }
}

pub fn save(
    s: &mut State,
    owner: Owner,
    hook: Hook,
    script: Option<ScriptHook>,
    then: impl FnOnce(&mut State) + Send + 'static,
) {
    act(
        s,
        "hooks",
        "The script was not changed",
        move |b| put(b, owner, hook, script),
        move |s, now| {
            s.areas.launch.hook_tests.remove(&key(owner, hook));
            match now {
                Now::Game(game) => keep(s, *game),
                Now::All(settings) => s.areas.launch.scripts = Loaded::Ready(*settings),
            }
            then(s);
        },
    );
}

fn switch(s: &mut State) {
    act(
        s,
        "hooks",
        "Scripts were not switched",
        |b| async move {
            let mut settings = b.scripts_settings().await?;
            settings.enabled ^= true;
            b.set_scripts_settings(settings).await?;
            b.scripts_settings().await
        },
        |s, settings| s.areas.launch.scripts = Loaded::Ready(settings),
    );
}

fn key(owner: Owner, hook: Hook) -> String {
    let owner = owner.map_or("all".into(), |id| id.to_string());
    format!("hook-{owner}-{}", hook.env_name())
}

/// Runs a script now, as the player asked, and keeps what it said for the page.
pub fn test(s: &mut State, owner: Owner, hook: Hook, script: ScriptHook) {
    let at = key(owner, hook);
    s.areas.launch.hook_tests.remove(&at);
    let busy = format!("{at}-test");
    // A failed test is an answer too, so it is not told as a failed action.
    act(
        s,
        busy,
        "The script was not tested",
        move |b| async move {
            if script.is_empty() {
                return Err(engine_error("script.empty", "There is no script to test."));
            }
            Ok(b.test_script(owner, hook, script).await)
        },
        move |s, report| {
            let report = report.map_err(|e| e.message);
            s.areas.launch.hook_tests.insert(at, report);
        },
    );
}

fn output(name: &str, words: &str) -> Option<El> {
    let words = words.trim();
    if words.is_empty() {
        return None;
    }
    let block = col()
        .w_full()
        .gap(4.0)
        .child(text(name.to_string()).font(LABEL).color(muted()))
        .child(
            text(words.to_string())
                .font(LABEL.lh(18.0))
                .color(ink())
                .wrap(),
        );
    Some(block)
}

fn report(report: &Result<ScriptReport, String>) -> El {
    let report = match report {
        Ok(report) => report,
        Err(why) => return warning(red(), why),
    };
    let time = format!("{:.1} s", report.duration_ms as f64 / 1000.0);
    let (words, tint) = match (report.timed_out, report.exit_code) {
        (true, _) => (format!("Stopped after {time}, it ran too long"), red()),
        (_, Some(0)) => (format!("Worked, in {time}"), green()),
        (_, Some(code)) => (format!("Failed with code {code} after {time}"), red()),
        (_, None) => (format!("Ended without a code after {time}"), amber()),
    };
    let block = col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(10.0)
        .fill(veil(0.03))
        .child(text(words).font(STRONG).color(tint));
    let said = [
        output("It said", &report.stdout_tail),
        output("Errors", &report.stderr_tail),
    ];
    said.into_iter().flatten().fold(block, El::child)
}

fn ask_clear(s: &mut State, owner: Owner, hook: Hook) {
    let all = if owner.is_none() {
        " for all games"
    } else {
        ""
    };
    s.confirm(
        "Remove this script?",
        format!(
            "“{}”{all} no longer runs anything. A script file stays on this PC; text typed \
             into Lapis is gone.",
            name(hook)
        ),
        "Remove",
        true,
        move |s| {
            save(s, owner, hook, None, |s| {
                s.toast("Script removed", "Nothing runs there any more.");
            });
        },
    );
}

fn line(s: &State, owner: Owner, hook: Hook, script: Option<&ScriptHook>) -> El {
    let key = key(owner, hook);
    let script = script.filter(|h| !h.is_empty());
    let edited = script.cloned();
    let label = if script.is_some() { "Edit" } else { "Add" };
    let glyph = if script.is_some() {
        &icons::EDIT
    } else {
        &icons::ADD
    };
    let mut tools = row().gap(6.0);
    if let Some(script) = script.cloned() {
        tools = tools.child(work_button(
            s,
            &format!("{key}-test"),
            &icons::PLAY,
            "Test",
            move |s| test(s, owner, hook, script.clone()),
        ));
    }
    tools = tools.child(
        button(&format!("{key}-edit"), glyph, label)
            .label(format!("{label} script: {}", name(hook)))
            .on_press(move |s: &mut State| hook_edit::open(s, owner, hook, edited.as_ref())),
    );
    if script.is_some() {
        tools = tools.child(
            button(&format!("{key}-gone"), &icons::TRASH, "")
                .label(format!("Remove script: {}", name(hook)))
                .on_press(move |s: &mut State| ask_clear(s, owner, hook)),
        );
    }
    let words = script.map_or_else(|| when(hook).into(), |h| detail(h, owner.is_some()));
    let line = entry(key.clone(), heading(name(hook), []), words, tools);
    match s.areas.launch.hook_tests.get(&key) {
        Some(tested) => col().w_full().gap(8.0).child(line).child(report(tested)),
        None => line,
    }
}

fn lines(s: &State, owner: Owner, scripts: &GameScripts) -> El {
    let list = col().w_full().gap(8.0);
    ALL.iter().fold(list, |list, hook| {
        let script = scripts.hook((*hook).into());
        list.child(line(s, owner, *hook, script))
    })
}

fn main_switch(s: &State) -> El {
    let scripts = &s.areas.launch.scripts;
    scripts.view("Reading the scripts…", |settings| {
        toggle(
            "scripts-on",
            "Run scripts",
            "For all games. While this is off, no script runs except when you press Test.",
            settings.enabled,
            switch,
        )
    })
}

pub fn game_card(s: &State, index: usize) -> El {
    let Some(game) = s.entity(index) else {
        return col();
    };
    super::shared::card(&icons::TERMINAL, "Scripts", col())
        .child(main_switch(s))
        .child(lines(s, Some(game.id), &game.scripts))
        .child(note(
            "A script for all games is set under Settings, Launching. Scripts can read \
             LAPIS_GAME_ID, LAPIS_HOOK, LAPIS_INSTALL_DIR and LAPIS_PHASE.",
        ))
}

pub fn global_card(s: &State) -> El {
    let scripts = &s.areas.launch.scripts;
    let mut card =
        super::shared::card(&icons::TERMINAL, "Scripts for all games", col()).child(main_switch(s));
    if let Some(settings) = scripts.ready() {
        card = card.child(lines(s, None, &settings.global));
    }
    card.child(note(
        "They run around every game, before the game's own script unless that one says \
         otherwise. Scripts run with your own rights, so only add ones you trust.",
    ))
}
