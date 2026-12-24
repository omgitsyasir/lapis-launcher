//! Saves a game already had before it joined the library.

use lapis_engine::LaunchRequestDto;
use lapis_launcher_core::{Backend, steam_autocloud, steam_snapshot};
use uuid::Uuid;

use super::remotes::sync_now;
use crate::state::State;

/// Brings back saves Steam kept on this computer and the game's folder lacks.
async fn recover(backend: &Backend, app: String, install: Option<std::path::PathBuf>) {
    let folder = backend.data_dir();
    let work = move || {
        let found = steam_snapshot::load_or_fetch(folder.as_deref(), &app, false);
        if let Some(found) = found {
            let _ =
                steam_autocloud::recover_missing_saves(&app, &found.save_rules, install.as_deref());
        }
    };
    // Nothing is lost when this fails: the saves are where they were.
    let _ = tokio::task::spawn_blocking(work).await;
}

/// After a game was added or its details changed: keeps a first copy of the saves it already
/// has, and sends it to the remotes.
#[allow(dead_code)]
pub fn import_existing_saves(s: &mut State, game: Uuid, refresh_details: bool) {
    s.ask(
        move |backend| async move {
            if refresh_details {
                // Without new details the save rules known so far still do.
                let _ = backend.refresh_metadata(game, false).await;
            }
            let Some(found) = backend.get_game(game).await? else {
                return Ok(false);
            };
            if !found.state.has_files() && found.install_dir.is_none() {
                return Ok(false);
            }
            let id = found.canonical_id.to_string();
            if let Some(app) = id.strip_prefix("steam:").filter(|_| !backend.is_mock()) {
                recover(&backend, app.to_string(), found.install_dir.clone()).await;
            }
            let request = LaunchRequestDto {
                game_id: game,
                ..LaunchRequestDto::default()
            };
            Ok(backend.snapshot_saves(request).await?.fingerprint.is_some())
        },
        |s, answer| match answer {
            Ok(true) if !s.areas.sync.remotes().is_empty() => sync_now(s, None),
            Ok(_) => {}
            // Many games have no saves yet, so this is not worth a message.
            Err(why) => eprintln!("the saves of a new game were not copied: {why}"),
        },
    );
}
