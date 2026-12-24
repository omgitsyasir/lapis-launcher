//! Downloading, checking and running an installer: the newer Lapis, or the one before.
//!
//! The installer replaces files this program and its engine hold, so it is only left to start
//! once the engine has closed: see `State::leave_for`.

use std::path::{Path, PathBuf};

use lapis_domain::TransferState;
use lapis_launcher_core::checksum::sha256_hex;
use lapis_launcher_core::updates::{self, CURRENT_VERSION, UpdateChannel};

use super::updates::{Step, folder, read_shelf, wait};
use crate::engine::HELD;
use crate::logic::installers;
use crate::state::State;

/// Why an installer may not run now.
fn blocked(s: &State) -> Option<String> {
    if !s.live.runs.is_empty() {
        return Some("A game is running. Close it first, then update.".into());
    }
    let busy = |state| matches!(state, TransferState::Running | TransferState::Queued);
    if s.live.jobs.iter().any(|job| busy(job.state)) {
        return Some("A download is under way. Let it finish or pause it, then update.".into());
    }
    let held = s.live.closed.as_deref() == Some(HELD);
    held.then(|| "Another Lapis is open. Close it first, then update.".into())
}

fn refuse(s: &mut State, title: &str, reason: String) {
    s.areas.system.updates.step = None;
    s.areas.system.updates.problem = Some(reason.clone());
    s.toast_bad(title, reason);
}

/// One press: downloads and checks the installer unless that is done, then runs it.
pub fn update(s: &mut State) {
    if s.areas.system.updates.step.is_some() {
        return;
    }
    if let Some(reason) = blocked(s) {
        return refuse(s, "Not updating yet", reason);
    }
    let updates = &s.areas.system.updates;
    let ready = match (&updates.found, &updates.staged) {
        (Some(info), Some(staged)) => info.version == staged.version,
        (None, Some(_)) => true,
        _ => false,
    };
    if ready {
        install_staged(s)
    } else {
        download(s, true)
    }
}

/// Downloads the found update and compares its SHA-256 with the published one.
pub fn download(s: &mut State, then_install: bool) {
    let updates = &s.areas.system.updates;
    let Some(info) = updates.found.clone().filter(|_| updates.step.is_none()) else {
        return;
    };
    let channel = UpdateChannel::from_pref(&s.ui.update_channel);
    if let Err(error) = updates::validate_update_candidate(CURRENT_VERSION, &info, channel) {
        return refuse(s, "This update cannot be installed", error.message);
    }
    let Some(dir) = folder() else {
        let reason = "The launcher's data folder is not available.";
        return refuse(s, "The update was not downloaded", reason.into());
    };
    s.areas.system.updates.step = Some(Step::Downloading);
    s.areas.system.updates.problem = None;
    let work = move || {
        let staged = wait(updates::stage_update_installer(info, dir.clone()))?;
        // The updater copies every earlier installer; one is enough.
        installers::prune(&dir, CURRENT_VERSION);
        Ok((staged, read_shelf(&dir)))
    };
    s.aside(work, move |s, done: Result<_, String>| match done {
        Ok((staged, shelf)) => {
            s.areas.system.updates.step = None;
            s.log(format!(
                "Lapis {} is downloaded and checked",
                staged.version
            ));
            s.place(shelf);
            s.areas.system.updates.staged = Some(staged);
            if then_install {
                update(s);
            }
        }
        Err(error) => refuse(s, "The update was not downloaded", error),
    });
}

/// Checks the downloaded installer once more, then closes Lapis for it.
pub fn install_staged(s: &mut State) {
    let Some(staged) = s.areas.system.updates.staged.clone() else {
        return;
    };
    leave(s, move || {
        let gone = "The downloaded installer is gone. Download the update again.";
        let bytes = std::fs::read(&staged.path).map_err(|_| gone.to_string())?;
        if sha256_hex(&bytes) == staged.sha256 {
            Ok(staged.path)
        } else {
            Err("The installer changed since it was checked. Download it again.".into())
        }
    });
}

/// Runs the installer of the version before, after asking.
pub fn go_back(s: &mut State) {
    let Some(back) = s.areas.system.updates.back.clone() else {
        return;
    };
    let title = format!("Go back to Lapis {}?", back.version);
    let detail = "Lapis closes and the installer of that version opens. Your games, saves, \
                  settings and extensions stay as they are.";
    s.confirm(title, detail, "Go back", false, move |s| {
        // So that the older version does not at once offer this one again.
        s.ui.snoozed_update_version = Some(CURRENT_VERSION.into());
        s.save_ui();
        leave(s, move || match std::fs::read(&back.path) {
            Ok(bytes) if bytes.starts_with(b"MZ") => Ok(back.path),
            _ => Err("That installer cannot be read any more.".into()),
        });
    });
}

/// Makes sure nothing is going on, then hands the program over and quits.
fn leave(s: &mut State, program: impl FnOnce() -> Result<PathBuf, String> + Send + 'static) {
    const TITLE: &str = "The installer was not started";
    if s.areas.system.updates.step.is_some() {
        return;
    }
    if let Some(reason) = blocked(s) {
        return refuse(s, TITLE, reason);
    }
    s.areas.system.updates.step = Some(Step::Starting);
    s.areas.system.updates.problem = None;
    let run = |s: &mut State| {
        s.aside(program, |s, program| match program {
            // Something may have started while the installer was read.
            Ok(program) => match blocked(s) {
                None if cfg!(windows) => s.leave_for(Some(program)),
                None => refuse(s, TITLE, format!("Run it yourself: {}", program.display())),
                Some(reason) => refuse(s, TITLE, reason),
            },
            Err(error) => refuse(s, TITLE, error),
        });
    };
    // A library that did not open has nothing going on, and may be why the update is needed.
    if s.live.closed.is_some() || s.live.engine.is_none() {
        return run(s);
    }
    s.ask(
        |backend| async move {
            let games = backend.list_games().await?;
            let transfers = backend.list_transfers(200).await?;
            let busy = |s| matches!(s, TransferState::Running | TransferState::Queued);
            Ok(games.iter().any(|g| g.state.is_running())
                || transfers.iter().any(|t| busy(t.state)))
        },
        move |s, busy| match busy {
            Ok(false) => run(s),
            Ok(true) => {
                let reason = "A game or a download is still running. Let it finish first.";
                refuse(s, TITLE, reason.into());
            }
            Err(error) => refuse(s, TITLE, error),
        },
    );
}

/// Deletes the downloaded installer; the update can be downloaded again.
pub fn discard(s: &mut State) {
    let Some(staged) = s.areas.system.updates.staged.take() else {
        return;
    };
    let own = |path: &Path| {
        let name = path.file_name().and_then(|n| n.to_str());
        name.and_then(installers::version_in).is_some()
            && folder().is_some_and(|dir| path.starts_with(dir))
    };
    if own(&staged.path) {
        let work = move || std::fs::remove_file(staged.path).is_ok();
        s.aside(work, |s, gone| match gone {
            true => s.toast("Installer deleted", "The update can be downloaded again"),
            false => s.toast_bad(
                "The installer was not deleted",
                "Another program has it open",
            ),
        });
    }
}

impl State {
    /// Quits, and leaves `program` to start once the engine has closed.
    pub fn leave_for(&mut self, program: Option<PathBuf>) {
        self.areas.system.after = program;
        self.areas.system.quit = true;
    }
}

#[cfg(test)]
#[path = "installing_tests.rs"]
mod tests;
