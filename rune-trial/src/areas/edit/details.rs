//! The Details part: what the game is called and what is said about it.

mod links;
mod save;

use std::collections::BTreeSet;

use lapis_domain::{CompletionStatus, GameEntity};
use rune::{El, Tx, col, icon, row, spacer, text};

use self::links::{link_rows, links, set_links};
use super::draft::{Draft, Field, Refused};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

#[derive(Default)]
pub struct Store {
    filled: bool,
    /// What the form was filled with.
    base: Draft,
    status: CompletionStatus,
    hidden: bool,
    links: usize,
    follow: BTreeSet<Field>,
    refused: Option<Refused>,
}

const STATUSES: [(CompletionStatus, &str, &str); 8] = [
    (CompletionStatus::NotPlayed, "not-played", "Not played"),
    (CompletionStatus::Planned, "planned", "Planned"),
    (CompletionStatus::Playing, "playing", "Playing"),
    (CompletionStatus::Played, "played", "Played"),
    (CompletionStatus::Beaten, "beaten", "Beaten"),
    (CompletionStatus::Completed, "completed", "Completed"),
    (CompletionStatus::OnHold, "on-hold", "On hold"),
    (CompletionStatus::Abandoned, "abandoned", "Abandoned"),
];

pub fn status_name(status: CompletionStatus) -> &'static str {
    let found = STATUSES.iter().find(|(s, _, _)| *s == status);
    found.map_or("Not played", |(_, _, name)| name)
}

/// Fills the form, unless it holds changes that are not saved yet.
pub fn enter(s: &mut State, game: usize) {
    if s.areas.edit.details.filled && dirty(s) {
        return;
    }
    if let Some(entity) = s.entity(game) {
        let draft = Draft::of(entity);
        fill(s, draft);
    }
}

fn fill(s: &mut State, draft: Draft) {
    for field in Field::ALL {
        // Setting an unchanged field would move the player's caret.
        if s.form.field(field.key()).is_none() || s.form.get(field.key()) != draft.text(field) {
            s.form.set(field.key(), draft.text(field));
        }
    }
    set_links(s, &draft.links);
    s.areas.edit.details = Store {
        filled: true,
        status: draft.status,
        hidden: draft.hidden,
        links: draft.links.len(),
        base: draft,
        ..Store::default()
    };
}

fn typed(s: &State) -> Draft {
    Draft {
        texts: Field::ALL.map(|field| s.form.get(field.key()).into()),
        links: links(s),
        status: s.areas.edit.details.status,
        hidden: s.areas.edit.details.hidden,
    }
}

pub fn dirty(s: &State) -> bool {
    let store = &s.areas.edit.details;
    let texts = || {
        let mut fields = Field::ALL.into_iter();
        fields.any(|f| s.form.get(f.key()) != store.base.text(f))
    };
    !store.follow.is_empty()
        || store.status != store.base.status
        || store.hidden != store.base.hidden
        || texts()
        || links(s) != store.base.links
}

fn problem(s: &State, field: Field) -> Option<&'static str> {
    match s.areas.edit.details.refused {
        Some(Refused::Field(at, why)) if at == field => Some(why),
        _ => None,
    }
}

/// A field with its name, and a way back to the store's value when it holds another.
fn entry(s: &State, field: Field, name: &str, help: &str, store: &Draft, control: El) -> El {
    let from_store = store.text(field);
    let own = s.form.get(field.key()) != from_store;
    let mut head = row()
        .w_full()
        .h(20.0)
        .gap(8.0)
        .center_y()
        .child(text(name.to_string()).font(STRONG).color(ink()));
    if own && field != Field::Title {
        let (value, words) = (from_store.to_string(), format!("Use the store's {name}"));
        head = head.child(spacer()).child(
            row()
                .key(format!("{}-reset", field.key()))
                .role("button")
                .label(words)
                .focusable(true)
                .gap(6.0)
                .center_y()
                .press_scale(0.96)
                .on_press(move |s: &mut State| {
                    s.form.set(field.key(), value.clone());
                    s.areas.edit.details.follow.insert(field);
                })
                .child(icon(&icons::REFRESH, 12.0).color(blue()))
                .child(text("Use the store's").font(LABEL).color(blue())),
        );
    }
    let mut item = col().w_full().gap(7.0).child(head).child(control);
    if let Some(why) = problem(s, field) {
        item = item.child(text(why).font(LABEL).color(red()).wrap());
    } else if !help.is_empty() {
        item = item.child(note(help));
    }
    item
}

fn line(s: &State, field: Field, name: &str, hint: &str, help: &str, store: &Draft) -> El {
    entry(s, field, name, help, store, self::field_of(s, field, hint))
}

fn field_of(s: &State, field: Field, hint: &str) -> El {
    crate::views::controls::field(s, field.key(), hint)
}

/// Fields side by side while there is room.
fn beside(room: f32, fields: Vec<El>) -> El {
    let columns = if room > 760.0 { fields.len() } else { 1 };
    let width = (room - 40.0 - 18.0 * (columns - 1) as f32) / columns as f32;
    let mut line = row().w_full().gap(18.0).flex_wrap();
    for field in fields {
        line = line.child(field.w(width.floor()));
    }
    line
}

pub fn view(s: &State, game: usize, entity: &GameEntity, room: f32) -> El {
    let store = Draft::store(entity);
    let names = "Separate names with semicolons.";
    let words = "Separate them with commas or semicolons.";
    let about = section("About the game")
        .gap(18.0)
        .child(line(s, Field::Title, "Title", "Title", "", &store))
        .child(entry(
            s,
            Field::Description,
            "Description",
            "",
            &store,
            area(s, Field::Description.key(), "What the game is about", 170.0),
        ))
        .child(beside(
            room,
            vec![
                line(
                    s,
                    Field::Developers,
                    "Developers",
                    "Developers",
                    names,
                    &store,
                ),
                line(
                    s,
                    Field::Publishers,
                    "Publishers",
                    "Publishers",
                    names,
                    &store,
                ),
            ],
        ))
        .child(beside(
            room,
            vec![
                line(s, Field::Genres, "Genres", "Action, RPG", words, &store),
                line(s, Field::Tags, "Tags", "Cosy, Co-op", words, &store),
            ],
        ))
        .child(beside(
            room,
            vec![
                line(s, Field::Released, "Release date", "2024-05-16", "", &store),
                line(
                    s,
                    Field::SortTitle,
                    "Sort as",
                    "Same as the title",
                    "Where it stands in lists sorted by title.",
                    &store,
                ),
            ],
        ));
    col()
        .w_full()
        .gap(20.0)
        .child(about)
        .child(yours(s, &store, room))
        .child(link_rows(s))
        .child(finish(s, game))
}

fn yours(s: &State, store: &Draft, room: f32) -> El {
    let details = &s.areas.edit.details;
    let shown = STATUSES.map(|(_, value, name)| (value, name));
    let now = STATUSES
        .iter()
        .find(|(status, _, _)| *status == details.status);
    let status = choice(
        "edit.status",
        &shown,
        now.map_or("", |(_, value, _)| value),
        |s, value| {
            if let Some((status, _, _)) = STATUSES.iter().find(|(_, v, _)| *v == value) {
                s.areas.edit.details.status = *status;
            }
        },
    );
    section("Your own record")
        .gap(18.0)
        .child(labelled("How far you are", "", status))
        .child(beside(
            room,
            vec![
                line(s, Field::Hours, "Hours played", "0", "", store),
                line(s, Field::Plays, "Times played", "0", "", store),
                line(
                    s,
                    Field::LastPlayed,
                    "Last played",
                    "2024-05-16 21:30",
                    "",
                    store,
                ),
            ],
        ))
        .child(note(
            "Lapis counts these by itself. A number typed here is shown instead of the count, \
             which carries on underneath.",
        ))
        .child(toggle(
            "edit.hidden",
            "Hide this game",
            "Keeps it out of the library's lists; searching still finds it. Nothing is deleted.",
            details.hidden,
            |s| s.areas.edit.details.hidden = !s.areas.edit.details.hidden,
        ))
}

fn finish(s: &State, game: usize) -> El {
    let saving = s.areas.edit.is_busy("details", &s.areas.edit.game);
    let dirty = dirty(s);
    let words = match (saving, dirty) {
        (true, _) => "Saving…",
        (_, true) => "You have changes that are not saved.",
        _ => "Everything is saved.",
    };
    let mut save = primary("edit-save", if saving { "Saving…" } else { "Save details" });
    save = if saving || !dirty {
        save.disabled(true).opacity(0.45)
    } else {
        save.on_press(move |s: &mut State, _: &mut Tx| save::save(s, game))
    };
    let mut line = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text(words).font(BODY).color(muted()))
        .child(spacer());
    if dirty && !saving {
        line = line.child(
            button("edit-discard", &icons::BACK, "Discard changes")
                .h(38.0)
                .on_press(move |s: &mut State| {
                    s.areas.edit.details.filled = false;
                    enter(s, game);
                }),
        );
    }
    line.child(save)
}

#[cfg(test)]
pub use save::save as save_for_tests;
