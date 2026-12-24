//! The two links under the card.

use rune::{El, Tx, col, row, text};
use serde_json::{Map, Value};

use super::keep::{self, Refill};
use super::{Scope, options, preview, typed};
use crate::logic::discord_checks::validate_button;
use crate::logic::discord_config::{DiscordButton, load};
use crate::logic::discord_write::buttons_value;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{choice, field_enter, labelled, note, section};

const KINDS: &[(&str, &str)] = &[
    ("none", "None"),
    ("store", "Store page"),
    ("website", "Website"),
    ("pcgamingwiki", "PCGamingWiki"),
    ("custom", "My own"),
];

type Slots = [DiscordButton; 2];

fn slots_of(map: &Map<String, Value>) -> Slots {
    let mut buttons = load(&Value::Object(map.clone())).form.buttons.into_iter();
    let mut next = || {
        buttons
            .next()
            .unwrap_or_else(|| DiscordButton::preset("none"))
    };
    [next(), next()]
}

fn label_field(scope: Scope, slot: usize) -> String {
    scope.field(&format!("link{slot}.label"))
}

fn url_field(scope: Scope, slot: usize) -> String {
    scope.field(&format!("link{slot}.url"))
}

/// The links as the page shows them now, saved or not.
fn draft(s: &State, scope: Scope) -> Slots {
    [0, 1].map(|slot| {
        let kind = scope.layer(s).links[slot].as_str();
        let mut button = DiscordButton::preset(if kind.is_empty() { "none" } else { kind });
        if kind == "custom" {
            button.label = s.form.get(&label_field(scope, slot)).into();
            button.url = s.form.get(&url_field(scope, slot)).into();
        }
        button
    })
}

fn put(s: &mut State, scope: Scope, slots: Slots) {
    for (slot, button) in slots.into_iter().enumerate() {
        if button.kind == "custom" {
            s.form.set(&label_field(scope, slot), button.label);
            s.form.set(&url_field(scope, slot), button.url);
        }
        scope.layer_mut(s).links[slot] = button.kind;
    }
}

pub fn fill(s: &mut State, scope: Scope, was: &Map<String, Value>, refill: Refill) {
    if refill == Refill::All || draft(s, scope) == slots_of(was) {
        undo(s, scope);
    }
}

pub fn undo(s: &mut State, scope: Scope) {
    let slots = slots_of(&scope.layer(s).shown);
    put(s, scope, slots);
}

/// The links to save, `None` when nothing changed, or what is wrong with them.
pub fn read(s: &State, scope: Scope) -> Result<Option<Value>, String> {
    let used = |slots: Slots| slots.into_iter().filter(|b| b.kind != "none");
    let shown = &scope.layer(s).shown;
    let mut links = Vec::new();
    for button in used(draft(s, scope)) {
        links.push(validate_button(&button.kind, &button.label, &button.url)?);
    }
    if links == used(slots_of(shown)).collect::<Vec<_>>() {
        return Ok(None);
    }
    Ok(Some(buttons_value(&links, shown)))
}

fn pick(s: &mut State, scope: Scope, slot: usize, kind: &str) {
    scope.layer_mut(s).links[slot] = kind.into();
    // A link of one's own waits until its label and address are there.
    match read(s, scope) {
        Ok(Some(links)) => keep::set(s, scope, "buttons", links),
        _ => preview::refresh(s, scope),
    }
}

fn slot(s: &State, scope: Scope, slot: usize) -> El {
    let kind = scope.layer(s).links[slot].as_str();
    let name = ["First link", "Second link"][slot];
    let kinds = choice(
        &scope.field(&format!("link{slot}")),
        KINDS,
        kind,
        move |s, kind| pick(s, scope, slot, kind),
    );
    let mut control = col().w_full().gap(10.0).child(kinds);
    if kind == "custom" {
        let input = |key: String, hint: &str| {
            field_enter(s, &key, hint, move |s: &mut State, _: &mut Tx| {
                typed::save(s, scope, "buttons");
            })
            .on_input_change(move |s: &mut State, _| preview::refresh(s, scope))
        };
        control = control
            .child(input(
                label_field(scope, slot),
                "Label, up to 32 characters",
            ))
            .child(input(url_field(scope, slot), "https://…"));
    }
    labelled(name, "", control)
}

pub fn card(s: &State, scope: Scope) -> El {
    let mut card = section("Links under the card").child(note(
        "Friends can press them; Discord does not show them to you. A link that a game has no address for is left out.",
    ));
    for at in [0, 1] {
        card = card.child(row().w_full().py(6.0).child(slot(s, scope, at)));
    }
    let layer = scope.layer(s);
    if let Some(wrong) = layer.wrong.get("buttons") {
        card = card.child(text(wrong.clone()).font(LABEL).color(amber()).wrap());
    }
    if let Some(bar) = options::save_bar(s, scope, "buttons") {
        card = card.child(bar);
    }
    match options::own_mark(s, scope, "buttons") {
        Some(mark) => card.child(mark),
        None => card,
    }
}
