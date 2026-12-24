//! Two devices saved the same game apart: both sides next to each other, and a choice.

use lapis_engine::{ConflictChoice, ConflictSide, ConflictSideKind, SyncConflictDto};
use rune::{El, col, row, spacer, text};

use super::overview::resting;
use super::refresh;
use super::words::{played, size, when};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, fact, note, primary, section};

fn title(s: &State, conflict: &SyncConflictDto) -> String {
    let id = conflict.game_id.to_string();
    let game = s.games.iter().find(|g| g.record() == id);
    let named = game.map(|g| g.title.clone());
    let known = || s.entities.get(&id).map(|g| g.title.clone());
    named
        .or_else(known)
        .unwrap_or("A game that is not here".into())
}

/// Says in the corner that a game needs a choice.
pub fn warn(s: &mut State, game: &str) {
    let title = s.entities.get(game).map(|g| g.title.clone());
    let title = title.unwrap_or("A game".into());
    s.toast_bad(
        format!("{title} has two different saves"),
        "Choose which one to keep in Settings, under Sync & servers",
    );
}

/// The side a choice other than this device's would take: the newest.
fn taken(conflict: &SyncConflictDto) -> Option<&ConflictSide> {
    let others = conflict
        .sides
        .iter()
        .filter(|s| s.side == ConflictSideKind::Remote);
    others.max_by_key(|s| s.saved_at)
}

pub fn settle(s: &mut State, conflict: &SyncConflictDto, choice: ConflictChoice) {
    let title = title(s, conflict);
    let id = conflict.id.clone();
    if !s.areas.sync.busy.insert(id.clone()) {
        return;
    }
    let at = id.clone();
    s.ask(
        move |backend| async move { backend.resolve_conflict(id, choice).await },
        move |s, answer| {
            s.areas.sync.busy.remove(&at);
            match answer {
                Ok(_) => {
                    s.areas.sync.conflicts.retain(|c| c.id != at);
                    s.toast(
                        format!("{title} is settled"),
                        "The other save stays in its history",
                    );
                }
                Err(why) => s.toast_bad(format!("{title} is not settled yet"), why),
            }
            refresh(s);
        },
    );
}

fn ask_other(s: &mut State, conflict: &SyncConflictDto, device: &str) {
    let at = conflict.clone();
    s.confirm(
        format!("Use the save from {device}?"),
        format!(
            "The save files of {} on this computer are replaced. The ones here now stay in the game's save history.",
            title(s, conflict)
        ),
        "Use it",
        false,
        move |s| settle(s, &at, ConflictChoice::KeepRemote),
    );
}

fn side(conflict: &SyncConflictDto, side: &ConflictSide, busy: bool) -> El {
    let own = side.side == ConflictSideKind::Local;
    let device = side.device_name.clone().unwrap_or("Another device".into());
    let newest = conflict.sides.iter().all(|s| s.saved_at <= side.saved_at);
    let longest = side.playtime_seconds.is_some()
        && conflict
            .sides
            .iter()
            .all(|s| s.playtime_seconds <= side.playtime_seconds);
    let mut marks = row().gap(10.0).h(18.0);
    for (on, name) in [(newest, "Newest"), (longest, "Most played")] {
        if on {
            marks = marks.child(text(name).font(LABEL).color(green()));
        }
    }
    let mut card = col()
        .key(format!("side-{}", side.save_id))
        .grow(1.0)
        .shrink()
        .min_w(230.0)
        .padding(16.0)
        .gap(6.0)
        .radius(12.0)
        .fill(surface())
        .border(1.0, if own { blue().alpha(0.5) } else { edge() })
        .child(
            text(if own {
                "This computer"
            } else {
                "Another device"
            })
            .font(LABEL)
            .color(muted()),
        )
        .child(text(device.clone()).font(STRONG).color(ink()).truncate())
        .child(marks)
        .child(fact("Saved", when(side.saved_at)))
        .child(fact("Size", size(side.size_bytes)))
        .child(fact(
            "Played",
            side.playtime_seconds.map_or("Not known".into(), played),
        ));
    let at = conflict.clone();
    if own {
        card = card.child(
            resting(
                primary(&format!("mine-{}", conflict.id), "Keep this one"),
                busy,
            )
            .on_press(move |s: &mut State| settle(s, &at, ConflictChoice::KeepLocal)),
        );
    } else if taken(conflict).is_some_and(|t| t.save_id == side.save_id) {
        card = card.child(
            resting(
                primary(&format!("other-{}", conflict.id), "Use this one"),
                busy,
            )
            .on_press(move |s: &mut State| ask_other(s, &at, &device)),
        );
    } else {
        card = card.child(note("Older than another one; it stays in the history."));
    }
    card
}

pub fn view(s: &State, _: f32) -> El {
    let mut whole = section("Choose a save").gap(16.0).child(note(
        "These games were played on two devices without syncing in between. Nothing is lost: the save you do not pick stays in the game's history.",
    ));
    for conflict in &s.areas.sync.conflicts {
        let busy = s.areas.sync.busy.contains(&conflict.id);
        let mut sides = row().w_full().flex_wrap().gap(12.0);
        for one in &conflict.sides {
            sides = sides.child(side(conflict, one, busy));
        }
        let at = conflict.clone();
        whole = whole.child(
            col()
                .key(format!("conflict-{}", conflict.id))
                .w_full()
                .gap(10.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(text(title(s, conflict)).font(STRONG).color(ink()).truncate())
                        .child(spacer())
                        .child(
                            text(format!("Found {}", when(conflict.detected_at)))
                                .font(LABEL)
                                .color(muted()),
                        ),
                )
                .child(sides)
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .center_y()
                        .child(
                            resting(
                                button(&format!("both-{}", conflict.id), &icons::COPY, "Keep both"),
                                busy,
                            )
                            .on_press(move |s: &mut State| settle(s, &at, ConflictChoice::KeepBoth)),
                        )
                        .child(
                            note("Goes on with this computer's save and names the other in the history.")
                                .grow(1.0)
                                .shrink(),
                        ),
                ),
        );
    }
    whole
}
