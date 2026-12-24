//! The launch options of a game: which there are, their order and the usual one.

use lapis_domain::{ActionKind, LaunchAction, Runtime, assign_action_ids};
use rune::{El, col, row};

use super::action_list::{Change, save};
use super::{action_edit, args, how, shared::*};
use crate::icons;
use crate::live::PlayAs;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, note, toggle};

pub fn kind_name(kind: ActionKind) -> &'static str {
    match kind {
        ActionKind::Game => "Game",
        ActionKind::Tool => "Tool",
        ActionKind::Config => "Settings",
        ActionKind::Server => "Server",
        ActionKind::Editor => "Editor",
        ActionKind::Other => "Other",
    }
}

pub fn runtime_name(runtime: Runtime) -> &'static str {
    match runtime {
        Runtime::Native => "Directly",
        Runtime::Wine => "Wine",
        Runtime::Proton => "Proton",
    }
}

fn detail(action: &LaunchAction) -> String {
    let line = format!("{} {}", action.executable, args::join(&action.arguments));
    let mut lines = vec![line.trim_end().to_string()];
    lines.extend(action.working_dir.as_ref().map(|d| format!("In {d}")));
    if !action.env.is_empty() {
        let env = args::join_env(&action.env).replace('\n', ", ");
        lines.push(format!("Sets {env}"));
    }
    lines.join("\n")
}

fn marks(action: &LaunchAction) -> Vec<El> {
    let mut marks = Vec::new();
    if action.is_primary {
        marks.push(badge("Usual", blue()));
    }
    if action.kind != ActionKind::Game {
        marks.push(badge(kind_name(action.kind), muted()));
    }
    if action.runtime != Runtime::Native {
        marks.push(badge(runtime_name(action.runtime), muted()));
    }
    if action.requires_dlc.is_some() {
        marks.push(badge("Needs a DLC", muted()));
    }
    if let Some(branch) = &action.branch {
        marks.push(badge(&format!("Branch {branch}"), muted()));
    }
    if action.pending {
        marks.push(badge("Not accepted yet", amber()));
    }
    marks
}

/// A small button that is only a picture.
fn small(
    key: String,
    glyph: &'static rune::Icon,
    label: &str,
    press: impl Fn(&mut State) + 'static,
) -> El {
    button(&key, glyph, "")
        .label(label.to_string())
        .on_press(move |s: &mut State| press(s))
}

fn line(s: &State, index: usize, place: usize, all: &[LaunchAction]) -> El {
    let action = &all[place];
    let id = action.id.clone();
    let named = if id.is_empty() {
        action.name.clone()
    } else {
        id.clone()
    };
    let key = format!("action-{place}");
    let idle = s.games.get(index).is_some_and(|g| s.run(g).is_none());
    let mut tools = row().gap(6.0);
    if idle && !action.pending {
        let play = PlayAs {
            action: Some(named),
            ..PlayAs::default()
        };
        tools = tools.child(small(
            format!("{key}-play"),
            &icons::PLAY,
            &format!("Play {}", action.name),
            move |s| s.play_as(index, play.clone()),
        ));
    }
    if place > 0 {
        let id = id.clone();
        tools = tools.child(small(
            format!("{key}-up"),
            &icons::UP,
            "Move up",
            move |s| {
                save(s, Change::Move(id.clone(), true), |_| {});
            },
        ));
    }
    if place + 1 < all.len() {
        let id = id.clone();
        tools = tools.child(small(
            format!("{key}-down"),
            &icons::DOWN,
            "Move down",
            move |s| save(s, Change::Move(id.clone(), false), |_| {}),
        ));
    }
    if !action.is_primary {
        let id = id.clone();
        tools = tools.child(small(
            format!("{key}-usual"),
            &icons::STAR,
            "Make this the usual one",
            move |s| save(s, Change::Usual(id.clone()), |_| {}),
        ));
    }
    let edited = action.clone();
    tools = tools.child(small(
        format!("{key}-edit"),
        &icons::EDIT,
        &format!("Edit {}", action.name),
        move |s| action_edit::open(s, &edited),
    ));
    if all.len() > 1 {
        let gone = action.clone();
        tools = tools.child(small(
            format!("{key}-gone"),
            &icons::TRASH,
            &format!("Remove {}", action.name),
            move |s| remove(s, &gone),
        ));
    }
    entry(
        key,
        heading(&action.name, marks(action)),
        detail(action),
        tools,
    )
}

fn remove(s: &mut State, action: &LaunchAction) {
    let id = action.id.clone();
    s.confirm(
        format!("Remove “{}”?", action.name),
        "Only this way to start the game goes away. The game itself stays.",
        "Remove",
        true,
        move |s| {
            save(s, Change::Remove(id), |s| {
                s.toast("Launch option removed", "The others are unchanged.");
            });
        },
    );
}

pub fn card(s: &State, index: usize) -> El {
    let Some(game) = s.entity(index) else {
        return col();
    };
    let end = if busy(s, "actions") {
        note("Saving…")
    } else {
        let first = game.actions.is_empty();
        button("action-add", &icons::ADD, "Add").on_press(move |s: &mut State| {
            action_edit::open(
                s,
                &LaunchAction {
                    is_primary: first,
                    ..LaunchAction::default()
                },
            );
        })
    };
    let mut card = super::shared::card(&icons::CONTROLLER, "How it starts", end);
    if game.actions.is_empty() {
        card = card.child(note(
            "Lapis picks the executable itself. Add an option to choose it, its arguments or \
             its folder.",
        ));
    }
    let mut all = game.actions.clone();
    assign_action_ids(&mut all);
    for place in 0..all.len() {
        card = card.child(line(s, index, place, &all));
    }
    let record = game.id.to_string();
    card.child(toggle(
        "launch-ask",
        "Ask how to start on every Play",
        "Off: Play starts the usual option at once. The ⋯ button beside Play always asks.",
        how::asks(s, &record),
        move |s| how::toggle_asks(s, &record),
    ))
}
