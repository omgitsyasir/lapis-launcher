//! Connecting storage and changing its settings: what the dialog does. `setup_view` draws it.

use lapis_domain::Dataset;
use lapis_engine::RemoteDto;
use rune::{FileDialogOptions, Tx};
use serde_json::Value;

use super::offers::{Offers, reload};
use super::schema::{Held, Kind, Place, config};
use super::{light, refresh, remotes, setup_view};
use crate::state::State;

/// Everything typed in this dialog; `close_dialog` forgets it, secrets included.
pub const FORM: &str = "dialog.sync.";
pub const NAME: &str = "dialog.sync.name";
const MAX_NAME: usize = 128;

#[derive(Default)]
pub enum Step {
    #[default]
    Pick,
    /// Filling in a place; with a remote's id when it is being changed.
    Form(Place, Option<String>),
    /// What is left after a remote was made: its sign-in or its passphrase.
    Finish(String),
}

#[derive(Default)]
pub struct Setup {
    pub offers: Offers,
    pub loaded: bool,
    pub step: Step,
    pub busy: bool,
    pub trouble: Option<String>,
}

pub fn carries(s: &State, extension: &str, dataset: Dataset) -> bool {
    let sets = s.areas.sync.setup.offers.datasets.get(extension);
    sets.is_none_or(|sets| sets.contains(&dataset))
}

/// Whether the extension of a place takes no more remotes.
pub fn full(s: &State, place: &Place) -> bool {
    let store = &s.areas.sync;
    let of = store.remotes().iter();
    let used = of.filter(|r| r.extension_id == place.extension).count();
    let limit = store.setup.offers.limits.get(&place.extension);
    limit.is_some_and(|most| used >= *most as usize)
}

fn open(s: &mut State, step: Step) {
    s.close_dialog();
    let setup = &mut s.areas.sync.setup;
    (setup.step, setup.trouble, setup.busy) = (step, None, false);
    s.show(setup_view::dialog);
}

pub fn add(s: &mut State) {
    open(s, Step::Pick);
    reload(s);
}

pub fn key(field: &str) -> String {
    format!("{FORM}field.{field}")
}

/// Shows the form of a place, filled with its defaults.
pub fn choose(s: &mut State, place: Place) {
    s.form.forget(FORM);
    for field in &place.fields {
        s.form.set(&key(&field.name), field.default.clone());
    }
    s.form.set(NAME, place.name.clone());
    let setup = &mut s.areas.sync.setup;
    (setup.step, setup.trouble) = (Step::Form(place, None), None);
}

pub fn back(s: &mut State) {
    s.form.forget(FORM);
    let setup = &mut s.areas.sync.setup;
    (setup.step, setup.trouble) = (Step::Pick, None);
}

/// Opens a remote's own settings, filled with what it has. Secrets stay out: the engine never
/// gives them back.
pub fn edit(s: &mut State, id: &str) {
    let Some(remote) = s.areas.sync.remote(id).cloned() else {
        return;
    };
    let named = Some(light::backend(&remote)).filter(|b| !b.is_empty());
    let own = |p: &&Place| {
        p.extension == remote.extension_id && (p.backend.is_none() || p.backend.as_deref() == named)
    };
    let known = s.areas.sync.setup.offers.places.iter().find(own).cloned();
    // With its extension off there is no form, but a name can always change.
    let place = known.unwrap_or(Place {
        extension: remote.extension_id.clone(),
        backend: None,
        name: remote.name.clone(),
        fields: Vec::new(),
        signs_in: false,
        built_in: true,
    });
    open(s, Step::Form(place.clone(), Some(id.into())));
    s.form.set(NAME, remote.name.clone());
    for field in &place.fields {
        let text = match remote.config.get(&field.name) {
            Some(Value::String(text)) => text.clone(),
            None | Some(Value::Null) => String::new(),
            Some(other) => other.to_string(),
        };
        if field.kind != Kind::Secret {
            s.form.set(&key(&field.name), text);
        }
    }
}

/// Goes on with what a remote still waits for.
pub fn carry_on(s: &mut State, id: &str) {
    open(s, Step::Finish(id.into()));
}

pub fn turn_on(s: &mut State, extension: String) {
    s.areas.sync.setup.busy = true;
    s.ask(
        |backend| async move { backend.set_extension_enabled(extension, true).await },
        |s, answer| {
            s.areas.sync.setup.busy = false;
            if let Err(why) = answer {
                s.toast_bad("The extension did not turn on", why);
            }
            reload(s);
            refresh(s);
        },
    );
}

pub fn browse(s: &mut State, field: String, tx: &mut Tx) {
    let now = s.form.filled(&field).map(std::path::PathBuf::from);
    let options = FileDialogOptions {
        title: "Choose a folder to sync with".into(),
        directory: now,
        ..FileDialogOptions::default()
    };
    tx.open_folder(
        options,
        move |s: &mut State, picked, _: &mut Tx| match picked {
            Ok(Some(folder)) => s.form.set(&field, folder.to_string_lossy()),
            Ok(None) => {}
            Err(_) => s.toast_bad(
                "The folder list did not open",
                "Type the folder's path instead",
            ),
        },
    );
}

/// Makes the remote, or changes it.
pub fn submit(s: &mut State) {
    if s.areas.sync.setup.busy {
        return;
    }
    let Step::Form(place, editing) = &s.areas.sync.setup.step else {
        return;
    };
    let (place, editing) = (place.clone(), editing.clone());
    let before = editing
        .as_ref()
        .and_then(|id| s.areas.sync.remote(id))
        .cloned();
    if editing.is_some() && before.is_none() {
        s.areas.sync.setup.trouble = Some("This remote is not there any more.".into());
        return;
    }
    let held = before.as_ref().map(|r| Held {
        config: &r.config,
        secrets: &r.secrets_set,
    });
    let made = config(&place, |name| s.form.get(&key(name)).to_string(), held);
    let name = s.form.filled(NAME).unwrap_or(place.name.clone());
    let setup = &mut s.areas.sync.setup;
    let made = match made {
        _ if name.len() > MAX_NAME => Err("The name is too long.".to_string()),
        other => other,
    };
    let made = match made {
        Ok(made) => made,
        Err(why) => {
            setup.trouble = Some(why);
            return;
        }
    };
    (setup.busy, setup.trouble) = (true, None);
    match before {
        Some(before) => change(s, before, made, name),
        None => create(s, place, made, name),
    }
}

fn create(s: &mut State, place: Place, config: Value, name: String) {
    let extension = place.extension.clone();
    s.ask(
        |backend| async move { backend.add_remote(extension, config, Some(name)).await },
        move |s, answer| {
            let setup = &mut s.areas.sync.setup;
            setup.busy = false;
            match answer {
                Ok(remote) => {
                    setup.step = Step::Finish(remote.remote_id.clone());
                    s.form.forget(FORM);
                    // Its card and its next step show before the engine is asked again.
                    let status = s.areas.sync.status.as_mut();
                    if let Some(status) = status
                        && status
                            .remotes
                            .iter()
                            .all(|r| r.remote_id != remote.remote_id)
                    {
                        status.remotes.push(remote.clone());
                    }
                    if place.signs_in {
                        remotes::authorize(s, &remote);
                    }
                    refresh(s);
                }
                Err(why) => setup.trouble = Some(why),
            }
        },
    );
}

fn change(s: &mut State, before: RemoteDto, config: Value, name: String) {
    let id = before.remote_id.clone();
    s.ask(
        |backend| async move {
            // A new config starts the remote again, so only when there is one.
            if config != before.config {
                backend.update_remote(id.clone(), config).await?;
            }
            if name != before.name {
                backend.rename_remote(id, name).await?;
            }
            Ok(())
        },
        |s, answer| {
            s.areas.sync.setup.busy = false;
            match answer {
                Ok(()) => {
                    s.close_dialog();
                    s.toast("Saved", "The remote uses its new settings");
                }
                Err(why) => s.areas.sync.setup.trouble = Some(why),
            }
            refresh(s);
        },
    );
}
