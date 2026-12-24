//! Launch options that another device added or changed, which wait for a yes here.

use lapis_engine::{PendingActionDto, PendingActionReason};
use rune::{El, col};
use uuid::Uuid;

use super::{args, load, shared::*};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, note};

/// Takes in or refuses options, then reads what still waits.
pub fn answer(s: &mut State, id: Uuid, actions: Vec<String>, yes: bool) {
    act(
        s,
        format!("pending-{id}"),
        "The launch options were not changed",
        move |b| async move {
            if yes {
                b.accept_actions(id, actions).await?;
            } else {
                b.reject_actions(id, actions).await?;
            }
            load::game(&b, id).await
        },
        move |s, game| {
            keep(s, game);
            let done = if yes { "Accepted" } else { "Refused" };
            s.toast(done, "The game's launch options are up to date.");
            load::pending(s);
            if s.page == crate::state::Page::Saves {
                load::enter_saves(s);
            }
        },
    );
}

fn line(s: &State, id: Uuid, item: &PendingActionDto) -> El {
    let action = &item.action;
    let from = item.from_device_name.as_deref().unwrap_or("another device");
    let what = match item.reason {
        PendingActionReason::New => "New",
        PendingActionReason::Changed => "Changed",
    };
    let mut detail = format!(
        "From {from}\nRuns {} {}",
        action.executable,
        args::join(&action.arguments)
    );
    if !action.env.is_empty() {
        let env = args::join_env(&action.env).replace('\n', ", ");
        detail += &format!("\nSets {env}");
    }
    let end = if busy(s, &format!("pending-{id}")) {
        note("Working…")
    } else {
        let (yes, no) = (item.action_id.clone(), item.action_id.clone());
        rune::row()
            .gap(8.0)
            .child(
                button(&format!("accept-{id}-{yes}"), &icons::CHECK, "Accept")
                    .on_press(move |s: &mut State| answer(s, id, vec![yes.clone()], true)),
            )
            .child(
                button(&format!("refuse-{id}-{no}"), &icons::CLOSE, "Refuse")
                    .on_press(move |s: &mut State| answer(s, id, vec![no.clone()], false)),
            )
    };
    let title = heading(&action.name, [badge(what, amber())]);
    entry(format!("pending-{}", item.action_id), title, detail, end)
}

pub fn list(s: &State, id: Uuid, items: &[PendingActionDto]) -> El {
    let list = col().w_full().gap(8.0);
    items
        .iter()
        .fold(list, |list, i| list.child(line(s, id, i)))
}

/// Nothing at all when nothing waits.
pub fn card(s: &State, index: usize) -> Option<El> {
    let waiting = s.areas.launch.game.pending.ready();
    let items = waiting.filter(|w| !w.is_empty())?;
    let id = id_of(s, index)?;
    let card = super::shared::card(&icons::DEVICE, "From another device", col())
        .child(note(
            "These start programs on this PC, so they wait until you accept them.",
        ))
        .child(list(s, id, items));
    Some(card)
}
