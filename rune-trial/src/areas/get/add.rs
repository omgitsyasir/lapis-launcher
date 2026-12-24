//! Adding a game that is already on this computer: choose its folder, say which program
//! starts it, match it with the catalogue, then save it.

use std::path::{Path, PathBuf};

use lapis_engine::{
    EngineError, GameEntity, GameProbe, LaunchAction, LibraryCandidate, ProbeTarget,
};
use lapis_launcher_core::Backend;
use lapis_launcher_core::library_edit::AddGameInput;
use rune::{FileDialogOptions, Tx};

use super::add_probe::{self, Place, place};
use super::saves::{self, Report};
use crate::state::State;

pub const TITLE: &str = "get.add.title";
pub const MATCH: &str = "get.add.match";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Catalogue,
    Folder,
}

/// A store's game this folder holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matched {
    pub id: String,
    /// Unknown until the catalogue named it.
    pub title: Option<String>,
}

#[derive(Default)]
pub struct Adding {
    pub mode: Mode,
    /// Counts folders, so that a slow answer about an earlier one is dropped.
    asked: u64,
    pub folder: Option<PathBuf>,
    pub looking: bool,
    pub probe: Option<GameProbe>,
    pub program: Option<String>,
    pub error: Option<String>,
    pub found: Vec<LibraryCandidate>,
    pub matching: bool,
    pub matched: Option<Matched>,
    pub saving: bool,
    /// The game was added; its details are being fetched.
    pub settling: bool,
    pub report: Option<Report>,
}

/// Shows the part for games on this computer.
pub fn by_folder(s: &mut State) {
    s.areas.get.add.mode = Mode::Folder;
}

/// Forgets the folder, for the next game.
pub fn again(s: &mut State) {
    let add = &mut s.areas.get.add;
    *add = Adding {
        mode: Mode::Folder,
        asked: add.asked + 1,
        ..Adding::default()
    };
    s.form.forget("get.add.");
}

pub fn browse_folder(s: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Choose the game's folder".into(),
        directory: parent(s),
        ..Default::default()
    };
    tx.open_folder(options, picked);
}

pub fn browse_program(s: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Choose the program that starts the game".into(),
        directory: s.areas.get.add.folder.clone().or_else(|| parent(s)),
        ..Default::default()
    }
    .filter("Programs", &["exe", "bat", "cmd"]);
    tx.open_file(options, |s: &mut State, answer, tx| {
        // Another program of the folder being added keeps the rest as it is.
        let folder = s.areas.get.add.folder.clone();
        if let (Ok(Some(file)), Some(folder)) = (&answer, folder)
            && let Some(program) = add_probe::inside(&folder, file)
        {
            s.areas.get.add.program = Some(program);
            return;
        }
        picked(s, answer, tx);
    });
}

/// Where most games are is a good place to look for the next.
fn parent(s: &State) -> Option<PathBuf> {
    let mut folders = s.entities.values().filter_map(|g| g.install_dir.as_deref());
    folders.next()?.parent().map(Path::to_path_buf)
}

fn picked(s: &mut State, answer: rune::FileDialogResult, _: &mut Tx) {
    match answer {
        Ok(Some(path)) => look(s, path),
        Ok(None) => {}
        Err(error) => s.toast_bad("The list of files did not open", error.to_string()),
    }
}

/// Starts over with a folder or a program, chosen or dropped.
pub fn look(s: &mut State, path: PathBuf) {
    again(s);
    let add = &mut s.areas.get.add;
    add.looking = true;
    let asked = add.asked;
    s.aside(
        move || place(&path),
        move |s, place| {
            if s.areas.get.add.asked != asked {
                return;
            }
            match place {
                Ok(place) => probe(s, place),
                Err(error) => {
                    s.areas.get.add.looking = false;
                    s.areas.get.add.error = Some(error);
                }
            }
        },
    );
}

fn probe(s: &mut State, place: Place) {
    s.form.set(TITLE, add_probe::title(&place.folder));
    let add = &mut s.areas.get.add;
    add.folder = Some(place.folder.clone());
    add.program = place.program;
    let (asked, folder) = (add.asked, place.folder);
    s.ask(
        move |backend| async move { backend.probe_game_folder(ProbeTarget::Path(folder)).await },
        move |s, answer| {
            let add = &mut s.areas.get.add;
            if add.asked != asked {
                return;
            }
            add.looking = false;
            match answer {
                Ok(probe) => probed(s, probe),
                // It can still be added by hand.
                Err(error) => add.error = Some(format!("The folder could not be read. {error}")),
            }
        },
    );
}

fn probed(s: &mut State, probe: GameProbe) {
    let add = &mut s.areas.get.add;
    if add.program.is_none() {
        add.program = probe.exe_candidates.first().map(|c| c.path.clone());
    }
    add.matched = probe.detected_app_id.as_ref().map(|app| Matched {
        id: format!("steam:{app}"),
        title: None,
    });
    add.probe = Some(probe);
    let words = s.form.get(TITLE).to_string();
    s.form.set(MATCH, words);
    search(s);
}

/// Looks the game up in the catalogue.
pub fn search(s: &mut State) {
    let Some(words) = s.form.filled(MATCH).or_else(|| s.form.filled(TITLE)) else {
        return;
    };
    let add = &mut s.areas.get.add;
    add.matching = true;
    let asked = add.asked;
    s.ask(
        move |backend| async move { backend.search_games(words, 8, None).await },
        move |s, answer| {
            let add = &mut s.areas.get.add;
            if add.asked != asked {
                return;
            }
            add.matching = false;
            // Without a catalogue the game is added by its title alone.
            add.found = answer.map(|found| found.candidates).unwrap_or_default();
            let named = add.matched.as_ref().and_then(|m| {
                let mut found = add.found.iter();
                found.find(|c| c.candidate.canonical_id.to_string() == m.id)
            });
            if let Some(found) = named.cloned() {
                pick(s, &found);
            }
        },
    );
}

pub fn pick(s: &mut State, found: &LibraryCandidate) {
    let title = found.candidate.title.clone();
    s.form.set(TITLE, title.clone());
    s.areas.get.add.matched = Some(Matched {
        id: found.candidate.canonical_id.to_string(),
        title: Some(title),
    });
}

pub fn unmatch(s: &mut State) {
    s.areas.get.add.matched = None;
}

/// The library's game with the matched store id: it is given the folder instead of adding
/// a second one.
pub fn known(s: &State) -> Option<&GameEntity> {
    let id = &s.areas.get.add.matched.as_ref()?.id;
    let mut games = s.entities.values();
    games.find(|g| g.canonical_id.to_string() == *id)
}

/// Why the game cannot be added as it stands.
pub fn blocked(s: &State) -> Option<String> {
    let folder = s.areas.get.add.folder.as_deref()?;
    if let Some(game) = add_probe::owner(s.entities.values(), folder) {
        return Some(format!("{} already uses this folder.", game.title));
    }
    let known = known(s)?;
    let at = known.install_dir.as_ref()?;
    Some(format!(
        "{} is already installed in {}. Choose another match, or none.",
        known.title,
        at.display()
    ))
}

pub(super) async fn put(
    backend: Backend,
    input: AddGameInput,
    known: Option<GameEntity>,
) -> Result<GameEntity, EngineError> {
    let Some(known) = known else {
        return backend.add_local_game(input).await;
    };
    let game = backend
        .set_install_dir(known.id, Some(input.install_dir.into()))
        .await?;
    match input.executable {
        // Actions the player made are kept.
        Some(program) if game.actions.is_empty() => {
            let play = vec![LaunchAction::primary("Play", program)];
            backend.set_game_actions(known.id, play).await
        }
        _ => Ok(game),
    }
}

pub fn save(s: &mut State) {
    let title = s.form.filled(TITLE);
    let known = known(s).cloned();
    if blocked(s).is_some() {
        return;
    }
    let add = &mut s.areas.get.add;
    let (Some(title), Some(folder), false) = (title, add.folder.clone(), add.saving) else {
        return;
    };
    add.saving = true;
    add.error = None;
    let input = AddGameInput {
        title,
        install_dir: folder.to_string_lossy().into_owned(),
        canonical_id: add.matched.as_ref().map(|m| m.id.clone()),
        executable: add.program.clone(),
    };
    s.ask(
        move |backend| put(backend, input, known),
        |s, answer| {
            let add = &mut s.areas.get.add;
            add.saving = false;
            match answer {
                Ok(game) => added(s, game),
                Err(error) => add.error = Some(format!("It was not added. {error}")),
            }
        },
    );
}

fn added(s: &mut State, game: GameEntity) {
    let add = &mut s.areas.get.add;
    add.settling = true;
    add.report = Some(Report {
        game: game.id.to_string(),
        title: game.title.clone(),
        ..Report::default()
    });
    let asked = add.asked;
    let id = game.id;
    s.entities.insert(id.to_string(), game);
    saves::import(s, id, true, move |s, report| {
        let add = &mut s.areas.get.add;
        if add.asked == asked {
            add.settling = false;
            add.report = Some(report);
        }
    });
}
