//! The texts being typed into the options.
//!
//! A choice is saved at once. A text is saved when the player says so, because friends would
//! otherwise watch it being typed.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::keep::{self, Refill};
use super::{Scope, links, preview};
use crate::logic::discord_options::OPTIONS;
use crate::logic::discord_values::{field_shows, read_text, text_of};
use crate::state::State;

/// Puts the settings into the fields, but for those the player changed since `was`.
pub fn fill(s: &mut State, scope: Scope, was: &Map<String, Value>, refill: Refill) {
    for opt in OPTIONS.iter().filter(|opt| scope.has(opt)) {
        let Some(text) = text_of(opt, &scope.layer(s).shown) else {
            continue;
        };
        let field = scope.field(opt.key);
        let untouched = text_of(opt, was).is_none_or(|was| was == s.form.get(&field));
        if (refill == Refill::All || untouched) && s.form.get(&field) != text {
            s.form.set(&field, text);
        }
    }
}

/// Puts the settings back into these fields.
pub fn undo(s: &mut State, scope: Scope, keys: &[&str]) {
    for opt in OPTIONS.iter().filter(|opt| keys.contains(&opt.key)) {
        if let Some(text) = text_of(opt, &scope.layer(s).shown) {
            s.form.set(&scope.field(opt.key), text);
        }
    }
    if keys.contains(&"buttons") {
        links::undo(s, scope);
    }
    preview::refresh(s, scope);
}

/// Reads every typed text. Those that would be refused are left out and explained in `wrong`.
pub fn read(s: &State, scope: Scope) -> (Map<String, Value>, BTreeMap<&'static str, String>) {
    let shown = &scope.layer(s).shown;
    let (mut typed, mut wrong) = (Map::new(), BTreeMap::new());
    for opt in OPTIONS.iter().filter(|o| scope.has(o)) {
        let Some(was) = text_of(opt, shown).filter(|_| field_shows(opt, shown)) else {
            continue;
        };
        let text = s.form.get(&scope.field(opt.key));
        if text == was {
            continue;
        }
        match read_text(opt, shown, text) {
            // “ 45” and “45” are the same.
            Ok(value) if shown.get(opt.key) == Some(&value) => {}
            Ok(value) => {
                typed.insert(opt.key.into(), value);
            }
            Err(reason) => {
                wrong.insert(opt.key, reason);
            }
        }
    }
    match links::read(s, scope) {
        Ok(Some(value)) => {
            typed.insert("buttons".into(), value);
        }
        Ok(None) => {}
        Err(reason) => {
            wrong.insert("buttons", reason);
        }
    }
    (typed, wrong)
}

/// Saves the text typed into one option. What is wrong with it already shows below it.
pub fn save(s: &mut State, scope: Scope, key: &'static str) {
    let (mut typed, wrong) = read(s, scope);
    if wrong.contains_key(key) {
        return;
    }
    if let Some(value) = typed.remove(key) {
        keep::set(s, scope, key, value);
    }
    undo(s, scope, &[key]);
}
