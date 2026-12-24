//! Updating a game: its saves are recorded first, then a Lapis server sends the new files.
//!
//! Only Lapis servers. The depot driver takes games without checking who owns them, so an
//! update never comes from it.

use lapis_domain::{GameEntity, GameSource, GameSourceKind};
use lapis_engine::{EngineError, TransferRequestDto};
use lapis_launcher_core::Backend;
use lapis_launcher_core::automation::install_request_for_game;
use lapis_launcher_core::error::engine_error;
use rune::{El, col, icon, row, text};
use uuid::Uuid;

use super::{change, fresh};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

#[derive(Default)]
pub struct Store {
    /// What the last try did, step by step; the last line is red when it failed.
    steps: Vec<String>,
    failed: bool,
}

pub fn server(entity: &GameEntity) -> Option<&GameSource> {
    entity
        .sources
        .iter()
        .find(|s| s.kind == GameSourceKind::Server)
}

/// The transfer that brings the newest build into the folder the game is in.
pub fn request(entity: &GameEntity) -> Result<TransferRequestDto, EngineError> {
    let Some(folder) = entity.install_dir.clone() else {
        return Err(engine_error(
            "update.notInstalled",
            "The game is not installed here.",
        ));
    };
    if entity.state.is_running() {
        return Err(engine_error(
            "game.running",
            "Close the game first, then update it.",
        ));
    }
    let mut from = entity.clone();
    from.sources.retain(|s| s.kind == GameSourceKind::Server);
    let mut request = install_request_for_game(&from, &folder)?;
    request.destination = folder;
    request.driver_state = Some(
        serde_json::json!({
            "wizard": "update",
            "installedBuild": entity.version.as_ref().and_then(|v| v.build_id.clone()),
            "targetBuild": entity.version_check.as_ref().map(|c| c.latest_build_id.clone()),
            "branch": entity.version.as_ref().and_then(|v| v.branch.clone()),
            "source": {
                "kind": "Server",
                "driverKey": request.source.driver_key,
                "scope": request.source.scope,
                "externalKey": request.source.external_key,
            },
        })
        .to_string(),
    );
    Ok(request)
}

/// The save recorded first, or `None` if the game has none. Nothing is queued if that fails.
async fn update(b: Backend, id: Uuid) -> Result<Option<String>, EngineError> {
    let request = request(&fresh(&b, id).await?)?;
    let snapshot = b.snapshot_before_update(id, "preUpdate".into()).await?;
    b.enqueue_transfer(request).await?;
    Ok(snapshot.save_id)
}

pub(super) fn start(s: &mut State, game: usize) {
    s.areas.edit.update = Store {
        steps: vec!["Recording your saves…".into()],
        failed: false,
    };
    change(s, game, "update", update, |s, open, answer| {
        let (steps, failed) = match answer {
            Ok(save) => {
                s.toast("The update is on its way", "Follow it under Downloads.");
                let saved = match save {
                    Some(id) => format!("Your saves were recorded as {id}."),
                    None => "There were no saves to record.".into(),
                };
                let after = "The update is downloading. If a save stops working with it, put the \
                             recorded one back from the Saves tab. The old build itself is not \
                             kept.";
                (vec![saved, after.into()], false)
            }
            Err(why) => {
                s.toast_bad("The update did not start", why.clone());
                let kept = "Nothing was replaced and your saves are as they were.";
                (
                    vec![format!("The update did not start: {why}"), kept.into()],
                    true,
                )
            }
        };
        if open.is_some() {
            s.areas.edit.update = Store { steps, failed };
        }
    });
}

fn snapshot(s: &mut State, game: usize) {
    change(
        s,
        game,
        "snapshot",
        |b, id| async move { b.snapshot_before_update(id, "preUpdate".into()).await },
        |s, _, answer| match answer {
            Ok(done) => match done.save_id {
                Some(_) => s.toast("Saves recorded", "They are at the top of the Saves tab."),
                None => s.toast("Nothing to record", "This game has no saves here yet."),
            },
            Err(why) => s.toast_bad("The saves were not recorded", why),
        },
    );
}

pub fn view(s: &State, game: usize, entity: &GameEntity) -> El {
    let record = &s.areas.edit.game;
    let running = entity.state.is_running();
    let moving = entity.state.is_transferring() || s.job(&s.games[game]).is_some();
    let busy = s.areas.edit.is_busy("update", record);
    let mut card = section("Update").gap(12.0);
    let mut buttons = row().w_full().gap(10.0).flex_wrap().center_y();
    let words = match server(entity) {
        _ if entity.install_dir.is_none() => "The game is not installed here.".into(),
        _ if running => "Close the game first, then update it.".into(),
        _ if moving => "A download of this game is under way.".into(),
        None => "No Lapis server of yours has this game, so Lapis cannot update it. A game from \
                 Steam updates itself there."
            .into(),
        Some(source) => {
            let from = source.label.clone().unwrap_or(source.driver_key.clone());
            let into = entity.install_dir.as_ref().map(|d| d.display().to_string());
            let detail = format!(
                "Your saves are recorded first. Then {from} sends the files that changed into {}. \
                 The old build is replaced and Lapis keeps no copy of it.",
                into.unwrap_or_default()
            );
            let title = format!("Update {}?", entity.title);
            let label = if busy { "Starting…" } else { "Update now" };
            buttons = buttons.child(primary("update-now", label).disabled(busy).on_press(
                move |s: &mut State| {
                    s.confirm(title.clone(), detail.clone(), "Update", true, move |s| {
                        start(s, game);
                    });
                },
            ));
            format!("{from} can send the newest files it has.")
        }
    };
    let recording = s.areas.edit.is_busy("snapshot", record);
    buttons = buttons.child(
        button(
            "update-snapshot",
            &icons::SAVE,
            if recording {
                "Recording…"
            } else {
                "Record the saves now"
            },
        )
        .h(38.0)
        .disabled(recording || running)
        .on_press(move |s: &mut State| snapshot(s, game)),
    );
    card = card.child(note(words)).child(buttons);
    let store = &s.areas.edit.update;
    if store.steps.is_empty() {
        return card;
    }
    let tint = if store.failed { red() } else { green() };
    let mut log = col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(10.0)
        .fill(veil(0.025));
    for (i, step) in store.steps.iter().enumerate() {
        let glyph = match (store.failed, busy) {
            (true, _) => &icons::WARNING,
            (_, true) => &icons::CLOCK,
            _ => &icons::CHECK,
        };
        log = log.child(
            row()
                .key(format!("update-step-{i}"))
                .w_full()
                .gap(10.0)
                .child(icon(glyph, 14.0).color(tint))
                .child(
                    text(step.clone())
                        .font(BODY.lh(20.0))
                        .color(ink())
                        .wrap()
                        .shrink(),
                ),
        );
    }
    card.child(log)
}
