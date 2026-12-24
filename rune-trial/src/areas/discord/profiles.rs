//! Ready-made looks, and the player's own settings kept under names.

use rune::{El, Tx, col, el, row, spacer, text};
use serde_json::Value;

use super::options::word_button;
use super::{Scope, keep, typed};
use crate::icons;
use crate::logic::discord_config::{DiscordForm, load};
use crate::logic::discord_profiles::{
    BUILTIN_PROFILES, MAX_PRESENCE_PROFILES, PresenceProfile, builtin_form, find_profile,
    remove_profile, upsert_profile,
};
use crate::logic::discord_templates::{TEMPLATES, apply_template};
use crate::logic::discord_values::KEYS;
use crate::logic::discord_write::apply;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const NAME: &str = "discord.profile";
const MAX_NAME: usize = 64;

fn form(s: &State) -> DiscordForm {
    load(&Value::Object(s.areas.discord.all.shown.clone())).form
}

fn wear(s: &mut State, form: &DiscordForm) {
    keep::change(s, Scope::All, |map| *map = apply(form, map));
    typed::undo(s, Scope::All, KEYS);
}

pub(super) fn wear_template(s: &mut State, id: &str) {
    let mut form = form(s);
    if apply_template(&mut form, id) {
        wear(s, &form);
    }
}

/// Wears a built-in profile and keeps it among the player's own, as before.
pub(super) fn wear_builtin(s: &mut State, id: &str) {
    if let Some((name, form)) = builtin_form(id, &form(s)) {
        wear(s, &form);
        s.ui.active_presence_profile = Some(name);
        s.save_ui();
    }
}

pub(super) fn wear_profile(s: &mut State, name: &str) {
    let Some(profile) = find_profile(&s.ui.discord_presence_profiles, name).cloned() else {
        return;
    };
    wear(s, &profile.form);
    s.ui.active_presence_profile = Some(profile.name);
    s.save_ui();
}

fn keep_as(s: &mut State) {
    let name = s.form.get(NAME).trim().to_owned();
    let store = &mut s.areas.discord;
    store.profile_wrong = None;
    if name.is_empty() {
        store.profile_wrong = Some("Give the profile a name first.".into());
        return;
    }
    if name.chars().count() > MAX_NAME {
        store.profile_wrong = Some(format!("A name has at most {MAX_NAME} characters."));
        return;
    }
    match find_profile(&s.ui.discord_presence_profiles, &name) {
        Some(old) if !old.matches_form(&form(s)) => {
            let title = format!("Replace “{}”?", old.name);
            let detail = "It takes the settings on this page instead of those it holds.";
            s.confirm(title, detail, "Replace", true, move |s| {
                keep_named(s, &name);
            });
        }
        _ => keep_named(s, &name),
    }
}

pub(super) fn keep_named(s: &mut State, name: &str) {
    let profile = PresenceProfile::new(name, form(s));
    if upsert_profile(&mut s.ui.discord_presence_profiles, profile) {
        s.ui.active_presence_profile = Some(name.to_owned());
        s.form.set(NAME, "");
        s.save_ui();
    } else {
        s.areas.discord.profile_wrong = Some(format!(
            "There are already {MAX_PRESENCE_PROFILES} profiles. Delete one first."
        ));
    }
}

fn delete(s: &mut State, name: String) {
    let title = format!("Delete the profile “{name}”?");
    let detail = "The settings now in use stay as they are.";
    s.confirm(title, detail, "Delete", true, move |s| {
        remove_profile(&mut s.ui.discord_presence_profiles, &name);
        let active = s.ui.active_presence_profile.as_deref();
        if active.is_some_and(|active| active.eq_ignore_ascii_case(&name)) {
            s.ui.active_presence_profile = None;
        }
        s.save_ui();
    });
}

fn tile(key: String, name: &str, words: &str, press: impl Fn(&mut State) + 'static) -> El {
    col()
        .key(key)
        .role("button")
        .label(format!("Use {name}"))
        .focusable(true)
        .padding(14.0)
        .gap(6.0)
        .radius(11.0)
        .fill(surface())
        .border(1.0, edge())
        .hover(veil(0.05))
        .press_scale(0.98)
        .on_press(move |s: &mut State| press(s))
        .child(text(name.to_string()).font(STRONG).color(ink()))
        .child(note(words))
}

pub fn looks(s: &State, width: f32) -> El {
    let across = if width >= 760.0 { 3 } else { 2 };
    let tile_width = (width - 40.0 - 10.0 * (across - 1) as f32) / across as f32;
    let mut tiles = row().w_full().flex_wrap().gap(10.0);
    for look in TEMPLATES {
        let key = format!("discord-look-{}", look.id);
        tiles = tiles.child(
            tile(key, look.name, look.description, |s| {
                wear_template(s, look.id);
            })
            // Whole points, so that rounding never pushes the last one to the next line.
            .w(tile_width.floor()),
        );
    }
    section("Ready-made looks")
        .child(note(
            "Each sets the words, pictures and hiding on this page at once. Your links and privacy rules stay.",
        ))
        .child(tiles)
        .child(el().h(6.0))
        .child(mine(s))
}

fn mine(s: &State) -> El {
    let now = form(s);
    let active = s.ui.active_presence_profile.as_deref();
    let mut list = col()
        .w_full()
        .gap(8.0)
        .child(text("Profiles").font(STRONG).color(ink()))
        .child(note(
            "Keep these settings under a name and change between them, for example while streaming. A profile also holds your links and rules.",
        ));
    let mut ready = row().w_full().flex_wrap().gap(8.0);
    for profile in BUILTIN_PROFILES {
        ready = ready.child(
            chip(
                &format!("discord-ready-{}", profile.id),
                profile.name,
                active == Some(profile.name)
                    && builtin_form(profile.id, &now).is_some_and(|(_, form)| form == now),
            )
            .on_press(|s: &mut State| wear_builtin(s, profile.id)),
        );
    }
    list = list.child(ready);
    for (at, profile) in s.ui.discord_presence_profiles.iter().enumerate() {
        let is_active = active.is_some_and(|name| name.eq_ignore_ascii_case(&profile.name));
        let state = match (is_active, profile.matches_form(&now)) {
            (true, true) => "In use",
            (true, false) => "In use, changed since",
            _ => "",
        };
        let (use_it, drop_it) = (profile.name.clone(), profile.name.clone());
        list = list.child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(
                    text(profile.name.clone())
                        .font(BODY)
                        .color(ink())
                        .truncate(),
                )
                .child(text(state).font(LABEL).color(green()))
                .child(spacer())
                .child(word_button(&format!("discord-use-{at}"), "Use", move |s| {
                    wear_profile(s, &use_it)
                }))
                .child(word_button(
                    &format!("discord-drop-{at}"),
                    "Delete",
                    move |s| delete(s, drop_it.clone()),
                )),
        );
    }
    let name = field_enter(s, NAME, "Name, like “Streaming”", |s, _: &mut Tx| {
        keep_as(s);
    });
    list = list.child(
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(el().w(260.0).child(name))
            .child(button("discord-keep", &icons::SAVE, "Save as a profile").on_press(keep_as)),
    );
    match &s.areas.discord.profile_wrong {
        Some(wrong) => list.child(text(wrong.clone()).font(LABEL).color(amber()).wrap()),
        None => list,
    }
}
