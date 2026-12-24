//! Choosing how to start a game: its launch options, arguments for one run and private play.

use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};

use super::{args, shared::*};
use crate::icons;
use crate::live::{PlayAs, Run};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const ARGS: &str = "launch.how.args";

#[derive(Default)]
pub struct Draft {
    /// The library id of the game being started, which outlives a reloaded library.
    record: String,
    private: bool,
    problem: Option<String>,
}

/// One way to start a game.
#[derive(Debug, PartialEq)]
pub struct Choice {
    /// What the engine knows it by; `None` leaves the choice to it.
    pub action: Option<String>,
    pub name: String,
    pub detail: String,
    pub primary: bool,
    /// Came from another device and is not accepted here.
    pub pending: bool,
}

/// The primary one first, the others in their own order.
pub fn choices(actions: &[lapis_domain::LaunchAction]) -> Vec<Choice> {
    if actions.is_empty() {
        return vec![Choice {
            action: None,
            name: "Default launch".into(),
            detail: "Lapis picks the executable".into(),
            primary: true,
            pending: false,
        }];
    }
    let mut list: Vec<Choice> = actions
        .iter()
        .map(|a| Choice {
            action: Some(if a.id.is_empty() { &a.name } else { &a.id }.clone()),
            name: a.name.clone(),
            detail: format!("{} {}", a.executable, args::join(&a.arguments))
                .trim_end()
                .into(),
            primary: a.is_primary,
            pending: a.pending,
        })
        .collect();
    list.sort_by_key(|c| !c.primary);
    list
}

/// Opens the dialog for a game that is not running.
pub fn ask(s: &mut State, index: usize) {
    let Some(game) = s.games.get(index) else {
        return;
    };
    s.areas.launch.how = Draft {
        record: game.record().to_string(),
        ..Draft::default()
    };
    s.form.set(ARGS, "");
    s.show(dialog);
}

fn shown(s: &State) -> Option<usize> {
    let record = &s.areas.launch.how.record;
    s.games.iter().position(|g| g.record() == record)
}

pub fn start(s: &mut State, action: Option<String>) {
    let Some(index) = shown(s) else { return };
    match args::split(s.form.get(ARGS)) {
        Ok(extra_args) => {
            let private = s.areas.launch.how.private;
            s.close_dialog();
            s.play_as(
                index,
                PlayAs {
                    action,
                    extra_args,
                    private,
                },
            );
        }
        Err(why) => s.areas.launch.how.problem = Some(why),
    }
}

/// Whether the game asks how to start on every press of Play.
pub fn asks(s: &State, record: &str) -> bool {
    s.ui.ask_launch_games.iter().any(|r| r == record)
}

pub fn toggle_asks(s: &mut State, record: &str) {
    if asks(s, record) {
        s.ui.ask_launch_games.retain(|r| r != record);
    } else {
        s.ui.ask_launch_games.push(record.into());
    }
    s.save_ui();
}

fn line(place: usize, choice: Choice) -> El {
    let mut badges = Vec::new();
    if choice.primary {
        badges.push(badge("Usual", blue()));
    }
    if choice.pending {
        badges.push(badge("Not accepted yet", amber()));
    }
    let end = icon(&icons::PLAY, 16.0).color(if choice.pending { muted() } else { blue() });
    let line = entry(
        format!("how-{place}"),
        heading(&choice.name, badges),
        choice.detail,
        end,
    )
    .role("button")
    .label(format!("Play: {}", choice.name));
    if choice.pending {
        return line.disabled(true).opacity(0.6);
    }
    line.focusable(true)
        .hover(veil(0.05))
        .on_press(move |s: &mut State| start(s, choice.action.clone()))
}

fn dialog(s: &State) -> El {
    let draft = &s.areas.launch.how;
    let Some((index, game)) = shown(s).and_then(|i| Some((i, s.games.get(i)?))) else {
        return dialog_card("This game is gone", 460.0, col(), closer());
    };
    let list = choices(s.entity(index).map_or(&[], |g| &g.actions));
    let blocked = list.iter().all(|c| c.pending);
    let tall = (list.len() as f32 * 72.0).min(290.0);
    let mut options = col().w_full().gap(8.0);
    for (place, choice) in list.into_iter().enumerate() {
        options = options.child(line(place, choice));
    }
    let mut body = col().w_full().gap(14.0).child(
        el().w_full()
            .h(tall)
            .scroll(ScrollSpec::default())
            .child(options),
    );
    if blocked {
        body = body.child(warning(
            amber(),
            "Every option came from another device. Accept one in the game's Launch tab first.",
        ));
    }
    let record = draft.record.clone();
    body = body
        .child(labelled(
            "Extra arguments, this time only",
            "Added after the option's own. Put quotes around values with spaces.",
            field(s, ARGS, "-windowed -novid"),
        ))
        .child(toggle(
            "how-private",
            "Play privately",
            "Friends and Discord do not see this run.",
            draft.private,
            |s| s.areas.launch.how.private ^= true,
        ))
        .child(toggle(
            "how-asks",
            "Ask every time",
            "Opens this instead of starting straight away.",
            asks(s, &record),
            move |s| toggle_asks(s, &record),
        ));
    if let Some(why) = &draft.problem {
        body = body.child(warning(red(), why));
    }
    dialog_card(&format!("Start {}", game.title), 540.0, body, closer())
}

fn closer() -> El {
    button("how-close", &icons::CLOSE, "Not now")
        .h(38.0)
        .on_press(|s: &mut State| s.close_dialog())
}

/// Changes whether the current run is private.
fn flip_private(s: &mut State) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    let on = is_private(s);
    let change = [("private".to_string(), (!on).then(|| "true".to_string()))].into();
    act(
        s,
        "run-private",
        "Could not change this run",
        move |b| async move { b.set_run_attributes(id, change).await },
        move |s, now| {
            if s.areas.launch.game.id == Some(id) {
                s.areas.launch.game.attributes = now;
            }
        },
    );
}

fn is_private(s: &State) -> bool {
    let now = &s.areas.launch.game.attributes;
    now.get("private").is_some_and(|v| v == "true")
}

/// The small button beside Play: options before a run, controls during one.
pub fn menu(s: &State, index: usize) -> Option<El> {
    let game = s.games.get(index)?;
    match s.run(game) {
        None if game.installed && s.job(game).is_none() => Some(
            button("play-how", &icons::MORE, "")
                .h(42.0)
                .label("Choose how to start")
                .on_press(move |s: &mut State| ask(s, index)),
        ),
        Some(run @ (Run::Running | Run::Paused)) => {
            let paused = run == Run::Paused;
            let (glyph, label) = if paused {
                (&icons::PLAY, "Resume")
            } else {
                (&icons::PAUSE, "Pause")
            };
            let refused = s.entity(index);
            let refused = refused.and_then(|g| g.suspend_refusal(&Default::default()));
            let mut row = row().gap(8.0);
            // A protected game would be thrown out by its anti-cheat for standing still.
            if paused || refused.is_none() {
                row = row.child(
                    button("play-pause", glyph, label)
                        .h(42.0)
                        .on_press(move |s: &mut State| s.suspend_or_resume(index)),
                );
            }
            Some(
                row.child(
                    button("play-run", &icons::MORE, "")
                        .h(42.0)
                        .label("This run")
                        .on_press(move |s: &mut State, _: &mut Tx| open_run(s, index)),
                ),
            )
        }
        _ => None,
    }
}

fn open_run(s: &mut State, index: usize) {
    let Some(id) = id_of(s, index) else { return };
    if s.areas.launch.game.id != Some(id) {
        s.areas.launch.game = super::GamePage {
            id: Some(id),
            ..Default::default()
        };
    }
    s.areas.launch.how.record = id.to_string();
    read(
        s,
        |b, id| async move { b.run_attributes(id).await },
        |page, answer| {
            if let Loaded::Ready(now) = answer {
                page.attributes = now;
            }
        },
    );
    s.show(run_dialog);
}

fn run_dialog(s: &State) -> El {
    let title = shown(s).and_then(|i| s.games.get(i));
    let title = title.map_or("This run".into(), |g| format!("{} is running", g.title));
    let refused = shown(s).and_then(|i| s.entity(i)?.suspend_refusal(&Default::default()));
    let mut body = col().w_full().gap(10.0).child(toggle(
        "run-private",
        "Private",
        "Friends and Discord do not see this run.",
        is_private(s),
        flip_private,
    ));
    if let Some(why) = refused {
        body = body.child(note(format!("It cannot be paused: {why}")));
    }
    let others = &s.areas.launch.game.attributes;
    for (name, value) in others.iter().filter(|(name, _)| *name != "private") {
        body = body.child(fact(name, value.clone()));
    }
    if others.is_empty() {
        body = body.child(
            text("Extensions have added nothing to this run.")
                .font(LABEL)
                .color(muted()),
        );
    }
    dialog_card(&title, 460.0, body, closer())
}
