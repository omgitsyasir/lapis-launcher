//! Installing or updating a game from a Lapis server: which server, which folder, which
//! version, then a last look before anything is fetched.

use std::path::{Path, PathBuf};

use lapis_domain::GameSource;
use lapis_engine::GameEntity;
use rune::Tx;
use uuid::Uuid;

use super::space::{self, Space};
use super::wizard_view;
use crate::engine::source::{self, Offer};
use crate::state::State;

pub const FOLDER: &str = "get.wizard.folder";
pub const BUILD: &str = "get.wizard.build";
pub const BRANCH: &str = "get.wizard.branch";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Source,
    Folder,
    Options,
    Confirm,
}

impl Step {
    pub const ALL: [(Step, &'static str); 4] = [
        (Step::Source, "Source"),
        (Step::Folder, "Folder"),
        (Step::Options, "Version"),
        (Step::Confirm, "Confirm"),
    ];

    pub fn place(self) -> usize {
        Step::ALL.iter().position(|(s, _)| *s == self).unwrap_or(0)
    }
}

pub struct Wizard {
    pub game: GameEntity,
    pub servers: Vec<GameSource>,
    pub chosen: usize,
    pub step: Step,
    /// What was last found about the folder.
    pub space: Option<Space>,
    pub checking: bool,
    pub starting: bool,
    pub error: Option<String>,
}

impl Wizard {
    fn new(offer: Offer) -> Wizard {
        Wizard {
            game: offer.game,
            servers: offer.servers,
            chosen: 0,
            step: Step::Source,
            space: None,
            checking: false,
            starting: false,
            error: None,
        }
    }

    /// A game that has a folder keeps it: its files are replaced there.
    pub fn updates(&self) -> bool {
        self.game.install_dir.is_some()
    }

    pub fn app(&self) -> Option<u32> {
        steam_app(&self.game.canonical_id.to_string())
    }

    /// Why the folder that was looked at cannot be used, if it cannot.
    pub fn blocked(&self) -> Option<String> {
        let space = self.space.as_ref()?;
        if let Some(refused) = &space.refused {
            return Some(refused.clone());
        }
        if space.occupied && !self.updates() {
            return Some(
                "This folder already holds something, so nothing will be installed into it. \
                 Choose an empty or a new folder."
                    .into(),
            );
        }
        let needed = self.game.install_size_bytes;
        (!space.fits(needed)).then(|| {
            format!(
                "There is not enough room: the game takes {} and {} are free.",
                super::bytes(needed.unwrap_or_default()),
                super::bytes(space.free.unwrap_or_default()),
            )
        })
    }
}

pub fn steam_app(canonical: &str) -> Option<u32> {
    canonical.strip_prefix("steam:")?.parse().ok()
}

/// Opens the dialog for a game of the library, to install it or to bring it up to date.
pub fn open(s: &mut State, record: &str) {
    let Ok(id) = Uuid::parse_str(record) else {
        s.toast_bad("Nothing to install", "This is a made-up demo game.");
        return;
    };
    s.ask(
        move |backend| source::offer(backend, id),
        |s, answer| match answer {
            Ok(offer) => begin(s, offer),
            Err(error) => s.toast_bad("Could not look for sources", error),
        },
    );
}

fn begin(s: &mut State, offer: Offer) {
    s.form.forget("get.wizard.");
    s.form.set(FOLDER, offer.folder.display().to_string());
    let game = &offer.game;
    let check = game.version_check.as_ref();
    let newer = game.available_version.as_ref();
    let have = game.version.as_ref();
    let build = check
        .map(|c| c.latest_build_id.clone())
        .or_else(|| newer.and_then(|v| v.build_id.clone()));
    let branch = check
        .and_then(|c| c.branch.clone())
        .or_else(|| have.and_then(|v| v.branch.clone()));
    s.form.set(BUILD, build.unwrap_or_default());
    s.form.set(BRANCH, branch.unwrap_or_default());
    s.areas.get.wizard = Some(Wizard::new(offer));
    s.show(wizard_view::dialog);
}

/// The dialog's data, or nothing once it was closed.
fn at(s: &mut State) -> Option<&mut Wizard> {
    s.areas.get.wizard.as_mut()
}

pub fn choose(s: &mut State, source: usize) {
    if let Some(wizard) = at(s) {
        wizard.chosen = source;
    }
}

pub fn back(s: &mut State) {
    if let Some(wizard) = at(s) {
        wizard.error = None;
        wizard.step = match wizard.step {
            Step::Source | Step::Folder => Step::Source,
            Step::Options => Step::Folder,
            Step::Confirm => Step::Options,
        };
    }
}

pub fn next(s: &mut State) {
    let Some(wizard) = at(s) else { return };
    match wizard.step {
        Step::Source => {
            wizard.step = Step::Folder;
            check(s, None);
        }
        // The folder may have been typed since it was last looked at.
        Step::Folder => check(s, Some(Step::Options)),
        Step::Options => wizard.step = Step::Confirm,
        Step::Confirm => start(s),
    }
}

/// Looks at the folder in the field, then moves on to `then` if it can be used.
pub fn check(s: &mut State, then: Option<Step>) {
    let folder = PathBuf::from(s.form.get(FOLDER).trim());
    let Some(wizard) = at(s) else { return };
    if wizard.checking {
        return;
    }
    wizard.checking = true;
    s.aside(
        move || space::look(folder),
        move |s, space| {
            let Some(wizard) = at(s) else { return };
            wizard.checking = false;
            wizard.space = Some(space);
            if let Some(step) = then
                && wizard.blocked().is_none()
            {
                wizard.step = step;
            }
        },
    );
}

pub fn browse(s: &mut State, tx: &mut Tx) {
    let now = PathBuf::from(s.form.get(FOLDER).trim());
    let options = rune::FileDialogOptions {
        title: "Choose where to install".into(),
        directory: now
            .ancestors()
            .skip(1)
            .find(|p| p.is_dir())
            .map(Path::to_path_buf),
        ..Default::default()
    };
    tx.open_folder(options, |s: &mut State, answer, _| match answer {
        Ok(Some(folder)) => {
            s.form.set(FOLDER, folder.display().to_string());
            check(s, None);
        }
        Ok(None) => {}
        Err(error) => s.toast_bad("The folder list did not open", error.to_string()),
    });
}

/// Puts the game into a new folder of its own inside the chosen one.
pub fn subfolder(s: &mut State) {
    let Some(wizard) = at(s) else { return };
    let name = source::folder_name(&wizard.game.title);
    let folder = Path::new(s.form.get(FOLDER).trim()).join(name);
    s.form.set(FOLDER, folder.display().to_string());
    check(s, None);
}

fn start(s: &mut State) {
    let folder = PathBuf::from(s.form.get(FOLDER).trim());
    let (build, branch) = (s.form.filled(BUILD), s.form.filled(BRANCH));
    let Some(wizard) = at(s) else { return };
    let Some(server) = wizard.servers.get(wizard.chosen) else {
        return;
    };
    if wizard.starting || wizard.blocked().is_some() {
        return;
    }
    wizard.starting = true;
    wizard.error = None;
    let (id, updates) = (wizard.game.id, wizard.updates());
    let request = source::request(&wizard.game, server, folder, build, branch);
    s.ask(
        move |backend| async move {
            // Without a copy of the saves nothing is replaced.
            let saved = if updates {
                let taken = backend.snapshot_before_update(id, "preUpdate".into());
                taken.await?.save_id
            } else {
                None
            };
            Ok((
                saved,
                backend.enqueue_transfer(request).await?.already_active,
            ))
        },
        move |s, answer| started(s, id, answer),
    );
}

fn started(s: &mut State, id: Uuid, answer: Result<(Option<String>, bool), String>) {
    let mine = at(s).is_some_and(|w| w.game.id == id && w.starting);
    match answer {
        Ok((saved, already)) => {
            if mine {
                close(s);
            }
            let title = if already {
                "Already downloading"
            } else {
                "Download queued"
            };
            let detail = match saved {
                Some(_) => "Your saves were backed up first. Follow it in Downloads.",
                None => "Follow it in Downloads.",
            };
            s.toast(title, detail);
        }
        // The dialog may have been closed meanwhile; then the corner says it.
        Err(error) if mine && s.dialog.is_some() => {
            if let Some(wizard) = at(s) {
                wizard.starting = false;
                wizard.error = Some(error);
            }
        }
        Err(error) => s.toast_bad("The download did not start", error),
    }
}

pub fn close(s: &mut State) {
    s.areas.get.wizard = None;
    s.close_dialog();
}

/// The dialog with an invented server, for a headless render.
pub fn sample(s: &mut State) {
    let Some(mut game) = s.entity(s.focus).cloned() else {
        return;
    };
    game.install_dir = None;
    game.install_size_bytes = Some(14_100_000_000);
    let mut server = GameSource::new(
        lapis_domain::GameSourceKind::Server,
        "lapis-remote-server",
        "1",
    );
    server.label = Some("Living room server".into());
    let folder = PathBuf::from("E:\\Games").join(source::folder_name(&game.title));
    begin(
        s,
        Offer {
            game,
            servers: vec![server],
            folder: folder.clone(),
        },
    );
    if let Some(wizard) = at(s) {
        wizard.space = Some(Space {
            folder,
            free: Some(412_000_000_000),
            ..Space::default()
        });
        wizard.step = match std::env::var("LAPIS_TRIAL_TAB").as_deref() {
            Ok("folder") => Step::Folder,
            Ok("version") => Step::Options,
            Ok("confirm") => Step::Confirm,
            _ => Step::Source,
        };
    }
}
