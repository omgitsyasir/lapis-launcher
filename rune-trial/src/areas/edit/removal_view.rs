//! What the Uninstall part shows: the choices, and the plan they make.

use lapis_domain::GameEntity;
use lapis_launcher_core::uninstall_options::UninstallChoice;
use rune::{El, col, row, spacer, text};

use super::removal::{
    adopted, ask, ask_plan, choose, everything, forbidden, keep_saves, record_only, running,
};
use super::removal_plan as plan;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

type Flag = fn(&mut UninstallChoice) -> &mut bool;

fn choices(s: &State, game: usize, entity: &GameEntity) -> El {
    let now = &s.areas.edit.removal.choice;
    let preset = |key: &str, name: &str, choice: UninstallChoice| {
        chip(key, name, *now == choice)
            .on_press(move |s: &mut State| choose(s, game, choice.clone()))
    };
    let mut presets = row().w_full().gap(8.0).flex_wrap();
    if entity.install_dir.is_some() {
        presets = presets.child(preset(
            "removal-keep",
            "Uninstall, keep saves",
            keep_saves(),
        ));
    }
    presets = presets
        .child(preset(
            "removal-all",
            "Remove everything",
            everything(entity),
        ))
        .child(preset(
            "removal-record",
            "Only from the library",
            record_only(),
        ));
    let mut rows: Vec<(&str, &str, &str, bool, Flag)> = Vec::new();
    if entity.install_dir.is_some() {
        rows.push((
            "files",
            "Game files",
            "The game's folder, with the settings profiles kept in it.",
            now.files,
            |c| &mut c.files,
        ));
    }
    if adopted(entity) {
        rows.push((
            "adopted",
            "Even though I added this folder myself",
            "Lapis did not install these files. Without this it leaves them alone.",
            now.allow_adopted,
            |c| &mut c.allow_adopted,
        ));
    }
    rows.extend([
        (
            "saves",
            "Saves on this computer",
            "They are recorded in the save history before they go.",
            now.saves,
            (|c| &mut c.saves) as Flag,
        ),
        (
            "snapshots",
            "Save history",
            "Every recorded save of this game. After this there is no way back to one.",
            now.snapshots,
            |c| &mut c.snapshots,
        ),
        (
            "media",
            "Pictures",
            "Cached screenshots and artwork, with those you added.",
            now.media,
            |c| &mut c.media,
        ),
        (
            "record",
            "The library entry",
            "The game leaves the library, with its playtime and your own details.",
            now.remove_record,
            |c| &mut c.remove_record,
        ),
    ]);
    let mut card = section("What goes").child(presets);
    for (key, title, help, on, flag) in rows {
        card = card.child(toggle(
            format!("removal-{key}"),
            title,
            help,
            on,
            move |s| {
                let mut choice = s.areas.edit.removal.choice.clone();
                let at = flag(&mut choice);
                *at = !*at;
                choose(s, game, choice);
            },
        ));
    }
    card
}

fn preview(s: &State, game: usize, entity: &GameEntity) -> El {
    let store = &s.areas.edit.removal;
    let busy = s.areas.edit.is_busy("uninstall", &s.areas.edit.game);
    let running = running(s, game);
    let mut card = section("What would happen").gap(14.0);
    let mut ready = false;
    card = match &store.plan {
        _ if busy => card.child(note("Uninstalling…")),
        None => card.child(note("Working out what would be deleted…")),
        _ if forbidden(entity, &store.choice) => card.child(
            text(
                "You added this folder yourself. To delete its files too, turn on “Even though I \
                 added this folder myself”, or choose “Only from the library”.",
            )
            .font(BODY.lh(21.0))
            .color(amber())
            .wrap(),
        ),
        Some(Err(why)) => card.child(text(why.clone()).font(BODY.lh(21.0)).color(amber()).wrap()),
        Some(Ok(now)) => {
            ready = plan::does_something(now);
            card.child(plan::view(now))
        }
    };
    if running {
        card = card.child(
            text("The game is running. Close it first, then uninstall it.")
                .font(BODY)
                .color(amber()),
        );
    }
    let label = if store.choice.files {
        "Uninstall…"
    } else {
        "Remove…"
    };
    let mut go = danger("removal-go", label);
    go = if ready && !busy && !running {
        go.on_press(move |s: &mut State| ask(s, game))
    } else {
        go.disabled(true).opacity(0.45)
    };
    card.child(
        row()
            .w_full()
            .gap(12.0)
            .center_y()
            .child(note("Nothing is deleted until you confirm."))
            .child(spacer())
            .child(
                button("removal-again", &icons::REFRESH, "Check again")
                    .h(38.0)
                    .on_press(move |s: &mut State| ask_plan(s, game)),
            )
            .child(go),
    )
}

pub fn view(s: &State, game: usize, entity: &GameEntity, room: f32) -> El {
    let (a, b) = (choices(s, game, entity), preview(s, game, entity));
    if room < 1100.0 {
        return col().w_full().gap(20.0).child(a).child(b);
    }
    let half = ((room - 20.0) / 2.0).floor();
    row().w_full().gap(20.0).child(a.w(half)).child(b.w(half))
}
