//! The dialog about one game of the catalogue, and adding it from there.

use rune::{El, col, el, row, text};

use super::search::{self, picture_of};
use super::wizard::steam_app;
use super::{act, open_record};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;
use crate::views::widgets::picture;

const WIDTH: f32 = 560.0;

pub fn dialog(s: &State) -> El {
    let search = &s.areas.get.search;
    let Some(found) = &search.look else {
        return el();
    };
    let game = &found.candidate;
    let id = game.canonical_id.to_string();
    let mut body = col().w_full().gap(14.0);
    let art = picture_of(found);
    if let Some(pixels) = s.areas.get.pictures.of(art.as_ref()) {
        let width = WIDTH - 48.0;
        body = body.child(
            picture(pixels)
                .size(width, width * 215.0 / 460.0)
                .radius(12.0),
        );
    }
    let details = search.details.as_ref();
    let words = details.and_then(|d| d.short_description.clone());
    if let Some(words) = words.or_else(|| game.short_description.clone()) {
        body = body.child(text(words).font(BODY.lh(21.0)).color(ink()).wrap());
    }
    let mut facts = col().w_full().child(fact("Store id", id.clone()));
    if let Some(year) = game.release_year {
        facts = facts.child(fact("Released", year.to_string()));
    }
    if let Some(details) = details {
        for (name, values) in [
            ("Developer", &details.developers),
            ("Publisher", &details.publishers),
        ] {
            if !values.is_empty() {
                facts = facts.child(fact(name, values.join(", ")));
            }
        }
    }
    if !game.tags.is_empty() {
        let tags: Vec<String> = game.tags.iter().take(5).cloned().collect();
        facts = facts.child(fact("Tags", tags.join(", ")));
    }
    body = body.child(facts);
    if let Some(details) = details {
        body = super::preview::all(s, details, WIDTH - 48.0)
            .into_iter()
            .fold(body, El::child);
    }
    let known = found.in_library;
    if known.is_none() {
        body = body.child(note(
            "Adding keeps it in your library with its artwork and details; nothing is \
             downloaded. Installing goes through your Lapis servers or Steam.",
        ));
    }
    let mut buttons = row().gap(10.0);
    if let Some(app) = steam_app(&id) {
        buttons = buttons.child(
            button("look-store", &icons::EXTERNAL, "Store page")
                .h(38.0)
                .on_press(move |_: &mut State| {
                    let page = format!("https://store.steampowered.com/app/{app}");
                    crate::system::open_url(&page);
                }),
        );
    }
    buttons = match known {
        Some(id) => buttons.child(primary("look-open", "Open").on_press(move |s: &mut State| {
            s.close_dialog();
            open_record(s, &id.to_string());
        })),
        None => {
            let free = !search.adding;
            buttons
                .child(act(
                    button("look-install", &icons::DOWNLOAD, "Add and install").h(38.0),
                    free,
                    |s| search::add(s, true),
                ))
                .child(act(
                    primary("look-add", if free { "Add" } else { "Adding…" }),
                    free,
                    |s| search::add(s, false),
                ))
        }
    };
    // What the store says can be long; the buttons stay in sight.
    let tall = s.areas.system.window.map_or(660.0, |(_, height)| height);
    let body = el()
        .key("look-body")
        .w_full()
        .max_h((tall - 210.0).clamp(300.0, 760.0))
        .scroll(rune::ScrollSpec::default())
        .child(body);
    dialog_card(&game.title, WIDTH, body, buttons)
}
