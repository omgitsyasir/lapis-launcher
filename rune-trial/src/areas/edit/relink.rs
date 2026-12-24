//! Linking a game to another store page, found by name or typed as an id.

use lapis_domain::{CanonicalId, GameEntity};
use rune::{El, col, icon, row, text};

use super::{change, keep, refresh};
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;
use crate::views::controls::*;

const QUERY: &str = "edit.relink";
const LIMIT: u32 = 8;

struct Found {
    id: String,
    title: String,
    /// The library already holds a game with this id.
    taken: bool,
}

#[derive(Default)]
pub struct Store {
    found: Option<Vec<Found>>,
    problem: Option<String>,
}

pub fn enter(s: &mut State, game: usize) {
    let title = s.entity(game).map(|e| e.title.clone());
    if s.form.field(QUERY).is_none() {
        s.form.set(QUERY, title.unwrap_or_default());
    }
}

/// `steam:504230`, or the id inside a Steam store address.
pub fn typed_id(text: &str) -> Option<String> {
    let text = text.trim();
    let app = text
        .split_once("store.steampowered.com/app/")
        .map(|(_, rest)| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            format!("steam:{digits}")
        });
    let id = app.unwrap_or_else(|| text.to_string());
    let shaped = id.split_once(':').is_some_and(|(space, key)| {
        !space.is_empty() && !key.is_empty() && !id.contains(char::is_whitespace)
    });
    CanonicalId::parse(&id)
        .ok()
        .filter(|_| shaped)
        .map(|id| id.to_string())
}

/// The store's page of an id, when the store is known.
pub fn page(id: &CanonicalId) -> Option<String> {
    let id = id.to_string();
    let app = id.strip_prefix("steam:")?;
    app.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| format!("https://store.steampowered.com/app/{app}/"))
}

fn search(s: &mut State, game: usize) {
    let Some(query) = s.form.filled(QUERY) else {
        return;
    };
    s.areas.edit.relink.problem = None;
    if let Some(id) = typed_id(&query) {
        ask(s, game, id, None);
        return;
    }
    change(
        s,
        game,
        "search",
        |b, _| async move { b.search_games(query, LIMIT, None).await },
        |s, open, answer| {
            if open.is_none() {
                return;
            }
            let store = &mut s.areas.edit.relink;
            match answer {
                Ok(result) => {
                    let found = result.candidates.into_iter().map(|c| Found {
                        id: c.candidate.canonical_id.to_string(),
                        title: c.candidate.title,
                        taken: c.in_library.is_some(),
                    });
                    store.found = Some(found.collect());
                }
                Err(why) => store.problem = Some(why),
            }
        },
    );
}

fn ask(s: &mut State, game: usize, id: String, title: Option<String>) {
    let Some(entity) = s.entity(game) else { return };
    let other = title.map_or_else(|| id.clone(), |title| format!("{title} ({id})"));
    let detail = format!(
        "{} is linked to {} now. Its saves, playtime and your own details stay. Afterwards you \
         can fetch the details of {other}.",
        entity.title, entity.canonical_id
    );
    s.confirm(
        format!("Link to {other}?"),
        detail,
        "Link",
        false,
        move |s| {
            link(s, game, id);
        },
    );
}

pub(super) fn link(s: &mut State, game: usize, id: String) {
    change(
        s,
        game,
        "relink",
        |b, record| async move { b.relink_game(record, id).await },
        |s, open, answer| match answer {
            Ok(saved) => {
                let to = saved.canonical_id.to_string();
                keep(s, saved);
                let Some(game) = open else { return };
                s.areas.edit.relink.found = None;
                s.confirm(
                    format!("Linked to {to}"),
                    "The details and pictures are still those of the old link. Replace them with \
                     the new store page's? What you wrote or chose yourself stays.",
                    "Fetch the new details",
                    false,
                    move |s| refresh::start(s, game, true),
                );
            }
            Err(why) => {
                s.toast_bad("The link was not changed", why.clone());
                s.areas.edit.relink.problem = open.map(|_| why);
            }
        },
    );
}

fn result(game: usize, found: &Found) -> El {
    let mut line = row()
        .key(format!("relink-{}", found.id))
        .w_full()
        .h(44.0)
        .px(12.0)
        .gap(12.0)
        .radius(9.0)
        .center_y()
        .fill(veil(0.025))
        .child(
            text(found.title.clone())
                .font(STRONG)
                .color(ink())
                .truncate()
                .grow(1.0)
                .shrink(),
        );
    if found.taken {
        return line.child(text("Already in your library").font(LABEL).color(muted()));
    }
    let (id, title) = (found.id.clone(), found.title.clone());
    line = line
        .role("button")
        .label(format!("Link to {}", found.title))
        .focusable(true)
        .hover(veil(0.05))
        .on_press(move |s: &mut State| ask(s, game, id.clone(), Some(title.clone())));
    line.child(text(found.id.clone()).font(LABEL).color(muted()))
        .child(icon(&icons::LINK, 14.0).color(blue()))
}

pub fn view(s: &State, game: usize, entity: &GameEntity, _: f32) -> El {
    let store = &s.areas.edit.relink;
    let record = &s.areas.edit.game;
    let searching = s.areas.edit.is_busy("search", record);
    let linking = s.areas.edit.is_busy("relink", record);
    let mut now = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text("Linked to").font(BODY).color(muted()))
        .child(
            text(entity.canonical_id.to_string())
                .font(STRONG)
                .color(ink()),
        );
    if let Some(url) = page(&entity.canonical_id) {
        now = now.child(
            button("relink-page", &icons::EXTERNAL, "Store page")
                .on_press(move |_: &mut State| system::open_url(&url)),
        );
    }
    let words = match (linking, searching) {
        (true, _) => "Linking…",
        (_, true) => "Searching…",
        _ => "Find",
    };
    let line = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            field_enter(
                s,
                QUERY,
                "A name, steam:504230 or a store address",
                move |s, _| {
                    search(s, game);
                },
            )
            .grow(1.0)
            .shrink(),
        )
        .child(
            button("relink-find", &icons::SEARCH, words)
                .h(38.0)
                .disabled(linking || searching)
                .on_press(move |s: &mut State| search(s, game)),
        );
    let mut card = section("Store link").gap(14.0).child(now).child(labelled(
        "Link to another game",
        "For when Lapis took it for the wrong one.",
        line,
    ));
    if let Some(problem) = &store.problem {
        card = card.child(text(problem.clone()).font(BODY).color(red()).wrap());
    }
    match store.found.as_deref() {
        Some([]) => card.child(note("The store has nothing by that name.")),
        Some(found) => {
            let mut list = col().w_full().gap(6.0);
            for item in found {
                list = list.child(result(game, item));
            }
            card.child(list)
        }
        None => card,
    }
}
