//! What happens once a game is in the library: its store details, the saves Steam kept of
//! it, a first snapshot, and a sync when there is somewhere to sync to.

use lapis_engine::{EngineError, GameEntity, LaunchRequestDto};
use lapis_launcher_core::host_scan::{HostScanReport, scan_host};
use lapis_launcher_core::{Backend, GameDetails, steam_autocloud, steam_snapshot};
use uuid::Uuid;

use crate::state::State;

/// What was found, for the player to read.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub game: String,
    pub title: String,
    pub details: Option<GameDetails>,
    pub host: Option<HostScanReport>,
    pub dlc: usize,
    /// Save files copied back from Steam's own cache.
    pub recovered: usize,
    pub snapshot: bool,
    pub synced: bool,
    /// What did not work. The game is in the library all the same.
    pub problems: Vec<String>,
}

struct Local {
    recovered: usize,
    dlc: usize,
    host: HostScanReport,
}

/// Reads Steam's save rules once, and with them what this computer has.
async fn local(backend: &Backend, game: &GameEntity) -> Option<Local> {
    let id = game.canonical_id.to_string();
    let app = id.strip_prefix("steam:")?.to_string();
    let (data, folder) = (backend.data_dir(), game.install_dir.clone());
    let work = move || {
        let found = steam_snapshot::load_or_fetch(data.as_deref(), &app, false)?;
        let rules = &found.save_rules;
        Some(Local {
            recovered: steam_autocloud::recover_missing_saves(&app, rules, folder.as_deref()),
            dlc: found.dlc.len(),
            host: scan_host(rules, folder.as_deref()),
        })
    };
    tokio::task::spawn_blocking(work).await.ok().flatten()
}

pub async fn settle(backend: Backend, id: Uuid, refresh: bool) -> Result<Report, EngineError> {
    let mut report = Report {
        game: id.to_string(),
        ..Report::default()
    };
    if refresh && let Err(error) = backend.refresh_metadata(id, false).await {
        let what = format!("Store details could not be fetched: {}", error.message);
        report.problems.push(what);
    }
    let Some(game) = backend.get_game(id).await? else {
        return Ok(report);
    };
    report.title = game.title.clone();
    report.details = backend
        .game_details(game.canonical_id.to_string())
        .await
        .unwrap_or_default();
    if !game.state.has_files() && game.install_dir.is_none() {
        return Ok(report);
    }
    // The mock library's games are not on this computer.
    if !backend.is_mock()
        && let Some(found) = local(&backend, &game).await
    {
        report.recovered = found.recovered;
        report.dlc = found.dlc;
        report.host = Some(found.host);
    }
    let request = LaunchRequestDto {
        game_id: id,
        ..LaunchRequestDto::default()
    };
    match backend.snapshot_saves(request).await {
        Ok(taken) => report.snapshot = taken.fingerprint.is_some(),
        Err(error) => {
            let what = format!("Saves were not backed up yet: {}", error.message);
            report.problems.push(what);
        }
    }
    let remotes = backend.remotes().await.unwrap_or_default();
    if report.snapshot && !remotes.is_empty() {
        match backend.sync_now(None).await {
            Ok(_) => report.synced = true,
            Err(error) => {
                let what = format!("Saves were not synced yet: {}", error.message);
                report.problems.push(what);
            }
        }
    }
    Ok(report)
}

/// Settles a game that just joined the library, then hands over what was found.
pub fn import(
    s: &mut State,
    id: Uuid,
    refresh: bool,
    then: impl FnOnce(&mut State, Report) + Send + 'static,
) {
    s.ask(
        move |backend| settle(backend, id, refresh),
        |s, answer| {
            s.reload_library();
            match answer {
                Ok(report) => then(s, report),
                Err(error) => s.toast_bad("Its details could not be read", error),
            }
        },
    );
}
