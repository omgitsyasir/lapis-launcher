//! Keeping saves now, bringing them from another device and putting old ones back.

use lapis_domain::SaveLineageEntry;
use lapis_engine::{EngineError, LaunchRequestDto, SaveChange};
use lapis_launcher_core::{Backend, engine_error, steam_autocloud, steam_snapshot};
use uuid::Uuid;

use super::{history::Save, load, shared::*};
use crate::state::State;

fn request(game_id: Uuid) -> LaunchRequestDto {
    LaunchRequestDto {
        game_id,
        ..LaunchRequestDto::default()
    }
}

struct Kept {
    change: SaveChange,
    /// Files that were only in Steam's own cloud cache until now.
    recovered: usize,
    /// Why the other devices do not have it yet.
    unsent: Option<String>,
}

/// Copies saves that Steam holds but the game's folder lacks, so that they are kept too.
async fn recover(backend: &Backend, id: Uuid) -> Result<usize, EngineError> {
    let game = load::game(backend, id).await?;
    let app = game.canonical_id.to_string();
    let Some(app) = app.strip_prefix("steam:").map(str::to_owned) else {
        return Ok(0);
    };
    if backend.is_mock() || game.state.is_running() {
        return Ok(0);
    }
    let data = backend.data_dir();
    load::off(move || {
        let facts = steam_snapshot::load_or_fetch(data.as_deref(), &app, false);
        let rules = facts.map(|f| f.save_rules).unwrap_or_default();
        steam_autocloud::recover_missing_saves(&app, &rules, game.install_dir.as_deref())
    })
    .await
}

async fn keep_now(backend: Backend, id: Uuid) -> Result<Kept, EngineError> {
    let recovered = recover(&backend, id).await?;
    let change = backend.snapshot_saves(request(id)).await?.change;
    let mut unsent = None;
    if change != SaveChange::NoSaves && !backend.remotes().await?.is_empty() {
        unsent = backend.sync_now(None).await.err().map(|e| e.message);
    }
    Ok(Kept {
        change,
        recovered,
        unsent,
    })
}

pub fn snapshot(s: &mut State) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    act(
        s,
        "save-now",
        "The saves were not kept",
        move |b| keep_now(b, id),
        |s, kept| {
            let mut detail = match kept.change {
                SaveChange::NoSaves => {
                    "Lapis found no save files. Check where they are under “Where saves are”."
                }
                SaveChange::Unchanged => "They are the same as the newest ones in the history.",
                SaveChange::FirstSeen | SaveChange::ChangedOutside => {
                    "They are in the save history now."
                }
            }
            .to_string();
            if kept.recovered > 0 {
                let files = count(kept.recovered, "file");
                detail += &format!(" {files} came from Steam's own copy.");
            }
            match (kept.change, kept.unsent) {
                (SaveChange::NoSaves, _) => s.toast_bad("Nothing to keep", detail),
                (_, Some(why)) => {
                    s.toast_bad("Kept here, but not sent", format!("{detail} Sync: {why}"));
                }
                _ => s.toast("Saves kept", detail),
            }
            load::saves(s);
        },
    );
}

pub fn fetch(s: &mut State, save: String) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    let wanted = save.clone();
    act(
        s,
        format!("fetch-{save}"),
        "The save did not arrive",
        move |b| async move { b.fetch_save(id, wanted).await },
        move |s, ()| {
            s.areas.launch.fetching.remove(&save);
            s.toast(
                "The save is on this PC now",
                "You can restore it from here.",
            );
            load::history(s);
        },
    );
}

/// Asks before the files of the game are replaced.
pub fn ask(s: &mut State, save: Save) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    let record = id.to_string();
    if s.live.runs.contains_key(&record) {
        s.toast_bad(
            "Close the game first",
            "Its saves cannot be replaced while it runs.",
        );
        return;
    }
    let game = s.entities.get(&record).map(|g| g.title.clone());
    let game = game.unwrap_or_else(|| "this game".into());
    let mut detail = format!(
        "The save files of {game} on this PC are replaced with “{}” from {}. What is there now \
         is kept in the save history first.",
        save.title,
        moment(save.at)
    );
    if save.remote {
        detail += " Its files are brought from the other device before anything changes.";
    }
    s.confirm(
        "Restore these saves?",
        detail,
        "Replace the saves",
        true,
        move |s| {
            restore(s, id, save.id);
        },
    );
}

fn newest(history: &[SaveLineageEntry]) -> Option<&str> {
    history.first().map(|e| e.save_id.as_str())
}

/// Nothing is replaced unless what is there now could be kept.
async fn replace(backend: Backend, id: Uuid, save: String) -> Result<Option<String>, EngineError> {
    if load::game(&backend, id).await?.state.is_running() {
        return Err(engine_error(
            "game.running",
            "Close the game first. Its saves cannot be replaced while it runs.",
        ));
    }
    let nodes = backend.save_nodes(id).await?;
    let away = nodes.iter().any(|n| n.save_id == save && !n.blobs_local);
    if away {
        backend.fetch_save(id, save.clone()).await?;
    }
    let before = backend.save_history(id, 1).await?;
    backend.snapshot_saves(request(id)).await?;
    let after = backend.save_history(id, 1).await?;
    let done = backend.restore_saves(request(id), save).await?;
    let fresh = newest(&after).filter(|now| Some(*now) != newest(&before));
    Ok(done.preserved.or(fresh.map(str::to_owned)))
}

pub fn restore(s: &mut State, id: Uuid, save: String) {
    act(
        s,
        format!("restore-{save}"),
        "The saves were not restored",
        move |b| replace(b, id, save),
        |s, preserved| {
            let detail = match preserved {
                Some(_) => "What was there before is in the save history.",
                None => "What was there before was already in the save history.",
            };
            s.toast("Saves restored", detail);
            load::saves(s);
        },
    );
}
