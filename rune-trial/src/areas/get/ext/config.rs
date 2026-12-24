//! An extension's own settings, in a form made from the schema it declares.

use std::collections::BTreeSet;

use serde_json::Value;

use super::{config_view, dev, schema};
use crate::state::State;

pub struct Config {
    pub id: String,
    pub name: String,
    pub loading: bool,
    pub saving: bool,
    pub error: Option<String>,
    pub fields: Vec<schema::Field>,
    /// Titles of settings this form cannot show.
    pub others: Vec<String>,
    /// What was stored, for what the form leaves alone.
    was: Value,
    /// Secrets to take out of the keychain on saving.
    pub removed: BTreeSet<String>,
    pub keychain: bool,
}

pub fn field_key(key: &str) -> String {
    format!("get.cfg.{key}")
}

fn at(s: &mut State) -> Option<&mut Config> {
    s.areas.get.ext.config.as_mut()
}

pub fn open(s: &mut State, id: &str) {
    s.form.forget("get.cfg.");
    s.areas.get.ext.config = Some(Config {
        id: id.to_string(),
        name: s.areas.get.ext.name(id),
        loading: true,
        saving: false,
        error: None,
        fields: Vec::new(),
        others: Vec::new(),
        was: Value::Null,
        removed: BTreeSet::new(),
        keychain: true,
    });
    s.show(config_view::dialog);
    let (asked, id) = (id.to_string(), id.to_string());
    s.ask(
        move |backend| async move { backend.extension_config(asked).await },
        move |s, answer| {
            let Some(config) = at(s).filter(|c| c.id == id) else {
                return;
            };
            config.loading = false;
            let found = match answer {
                Ok(found) => found,
                Err(error) => {
                    config.error = Some(error);
                    return;
                }
            };
            config.keychain = found.secret_store_available;
            if let Some(rules) = &found.schema {
                (config.fields, config.others) =
                    schema::read(rules, &found.value, &found.secrets_set);
            }
            config.was = found.value;
            let texts = config.fields.iter();
            let texts: Vec<_> = texts.map(|f| (f.key.clone(), f.initial.clone())).collect();
            for (key, text) in texts {
                s.form.set(&field_key(&key), text);
            }
        },
    );
}

/// Marks a stored secret to be taken away, or keeps it after all.
pub fn remove_secret(s: &mut State, key: &str) {
    s.form.set(&field_key(key), "");
    if let Some(config) = at(s)
        && !config.removed.remove(key)
    {
        config.removed.insert(key.to_string());
    }
}

pub fn save(s: &mut State) {
    let Some(config) = &s.areas.get.ext.config else {
        return;
    };
    if config.saving || config.loading {
        return;
    }
    let typed = |key: &str| s.form.get(&field_key(key)).to_string();
    let written = schema::write(&config.fields, &config.was, typed, &config.removed);
    let (id, name) = (config.id.clone(), config.name.clone());
    let Some(config) = at(s) else { return };
    let value = match written {
        Ok(value) => value,
        Err(error) => {
            config.error = Some(error);
            return;
        }
    };
    config.saving = true;
    config.error = None;
    let asked = id.clone();
    s.ask(
        move |backend| async move { backend.set_extension_config(asked, value).await },
        move |s, answer| {
            let open = s.dialog.is_some();
            let mine = at(s).filter(|c| c.id == id);
            match (answer, mine) {
                (Ok(_), mine) => {
                    if mine.is_some() && open {
                        close(s);
                    }
                    dev::log(s, format!("{id}: settings saved"));
                    s.toast("Settings saved", name);
                }
                (Err(error), Some(config)) if open => {
                    config.saving = false;
                    config.error = Some(error);
                }
                (Err(error), _) => s.toast_bad(format!("{name}: settings not saved"), error),
            }
        },
    );
}

/// Closes the form and forgets what was typed: it may hold secrets.
pub fn close(s: &mut State) {
    s.areas.get.ext.config = None;
    s.form.forget("get.cfg.");
    s.close_dialog();
}
