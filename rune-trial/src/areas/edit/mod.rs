//! Editing a game: details, artwork, media, DLC, version, folder and removal.
//!
//! The Edit tab shows one part at a time. Every change is written over the engine's newest
//! record of the game, so a page left open never brings back old values.

mod artwork;
mod details;
mod dlc;
mod draft;
pub mod lightbox;
mod lists;
mod media;
mod picker;
mod pictures;
mod place;
mod refresh;
mod relink;
mod removal;
mod removal_plan;
mod removal_view;
mod update;
mod version;

use std::collections::HashSet;

use lapis_engine::{EngineError, EngineEvent, GameEntity};
use lapis_launcher_core::Backend;
use rune::{El, col, row};
use uuid::Uuid;

use crate::state::{Page, State, Tab};
use crate::views::controls::{chip, note, section};

pub use details::status_name;
pub use pictures::fetch_missing;
pub use refresh::button as refresh_button;
pub use version::{installed as installed_version, newer as newer_version};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Part {
    #[default]
    Details,
    Artwork,
    Media,
    Dlc,
    Version,
    Place,
    Removal,
}

impl Part {
    const ALL: [(Part, &'static str); 7] = [
        (Part::Details, "Details"),
        (Part::Artwork, "Artwork"),
        (Part::Media, "Screenshots & trailers"),
        (Part::Dlc, "DLC"),
        (Part::Version, "Version & updates"),
        (Part::Place, "Folder & store link"),
        (Part::Removal, "Uninstall"),
    ];
}

#[derive(Default)]
pub struct Store {
    pub part: Part,
    /// The record the forms below were filled from.
    game: String,
    /// What is under way, as `what:record`.
    busy: HashSet<String>,
    details: details::Store,
    pictures: pictures::Store,
    picker: picker::Store,
    media: media::Store,
    light: lightbox::Store,
    relink: relink::Store,
    update: update::Store,
    removal: removal::Store,
}

impl Store {
    fn is_busy(&self, what: &str, record: &str) -> bool {
        self.busy.contains(&format!("{what}:{record}"))
    }
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    if let EngineEvent::GameStateChanged { state: None, .. } = event {
        // The record is gone; the library must not keep showing it.
        s.reload_library();
    }
}

/// Called when a game's Edit tab opens.
pub fn enter_game(s: &mut State, game: usize) {
    let Some(record) = s.games.get(game).map(|g| g.record().to_string()) else {
        return;
    };
    if s.areas.edit.game != record {
        let store = &mut s.areas.edit;
        *store = Store {
            part: store.part,
            busy: std::mem::take(&mut store.busy),
            game: record,
            ..Store::default()
        };
        s.form.forget("edit.");
    }
    let part = s.areas.edit.part;
    open_part(s, game, part);
}

/// Fills the forms again from newer records, unless the player is in the middle of a change.
pub fn renew(s: &mut State) {
    if let Page::Game(game) = s.page
        && s.tab == Tab::Edit
    {
        enter_game(s, game);
    }
}

/// Shows one part of the Edit tab.
pub fn open_part(s: &mut State, game: usize, part: Part) {
    s.areas.edit.part = part;
    match part {
        Part::Details => details::enter(s, game),
        Part::Artwork => artwork::enter(s, game),
        Part::Media => media::enter(s, game),
        Part::Dlc => dlc::enter(s, game),
        Part::Version => version::enter(s, game),
        Part::Place => place::enter(s, game),
        Part::Removal => removal::enter(s, game),
    }
}

/// Goes straight to one part, from a button elsewhere on the game's page.
pub fn go(s: &mut State, game: usize, part: Part) {
    s.areas.edit.part = part;
    s.show_tab(game, Tab::Edit);
}

/// The part a headless render names: `artwork`, `media`, `dlc`, `version`, `place`, `removal`.
pub fn part_named(name: &str) -> Part {
    match name {
        "artwork" => Part::Artwork,
        "media" => Part::Media,
        "dlc" => Part::Dlc,
        "version" => Part::Version,
        "place" => Part::Place,
        "removal" => Part::Removal,
        _ => Part::Details,
    }
}

pub fn tab(s: &State, game: usize, room: f32) -> El {
    let now = s.areas.edit.part;
    let mut parts = row().w_full().flex_wrap().gap(8.0);
    for (part, name) in Part::ALL {
        parts = parts.child(
            chip(&format!("edit-part-{name}"), name, part == now)
                .role("tab")
                .on_press(move |s: &mut State| open_part(s, game, part)),
        );
    }
    let page = col().w_full().gap(20.0).child(parts);
    let Some(entity) = s.entity(game) else {
        return page.child(missing(s));
    };
    page.child(match now {
        Part::Details => details::view(s, game, entity, room),
        Part::Artwork => artwork::view(s, game, entity, room),
        Part::Media => media::view(s, game, entity, room),
        Part::Dlc => dlc::view(s, game, entity, room),
        Part::Version => version::view(s, game, entity, room),
        Part::Place => place::view(s, game, entity, room),
        Part::Removal => removal_view::view(s, game, entity, room),
    })
}

/// Why this game cannot be edited now.
fn missing(s: &State) -> El {
    let why = match (&s.live.closed, &s.live.engine) {
        (Some(reason), _) => {
            format!("The library is not open, so nothing can be changed. {reason}")
        }
        (None, None) => "The Lapis engine is not running, so nothing can be changed.".into(),
        (None, Some(_)) => "Waiting for the library. A demo game cannot be edited.".into(),
    };
    section("Nothing to edit yet").child(note(why))
}

/// Where the game whose forms are open is now; a reload may have moved it.
fn open_game(s: &State) -> Option<usize> {
    s.games.iter().position(|g| g.record() == s.areas.edit.game)
}

/// Runs one change of the game. The page shows `what` as busy until the answer is in, and a
/// second press while it runs does nothing. `then` learns where the game is now if its forms
/// are still the open ones.
fn change<T, F, W>(
    s: &mut State,
    game: usize,
    what: &'static str,
    work: W,
    then: impl FnOnce(&mut State, Option<usize>, Result<T, String>) + Send + 'static,
) where
    T: Send + 'static,
    F: Future<Output = Result<T, EngineError>> + Send,
    W: FnOnce(Backend, Uuid) -> F + Send + 'static,
{
    let Some(record) = s.games.get(game).map(|g| g.record().to_string()) else {
        return;
    };
    let Ok(id) = Uuid::parse_str(&record) else {
        s.toast_bad("Nothing was changed", "This is a made-up demo game.");
        return;
    };
    let key = format!("{what}:{record}");
    if !s.areas.edit.busy.insert(key.clone()) {
        return;
    }
    s.ask(
        move |b| work(b, id),
        move |s, answer| {
            s.areas.edit.busy.remove(&key);
            let open = open_game(s).filter(|_| s.areas.edit.game == record);
            then(s, open, answer);
        },
    );
}

/// The engine's newest record of the game.
async fn fresh(b: &Backend, id: Uuid) -> Result<GameEntity, EngineError> {
    b.get_game(id).await?.ok_or_else(|| {
        lapis_launcher_core::error::engine_error(
            "game.notFound",
            "This game is no longer in the library.",
        )
    })
}

/// Takes in an answer now, without waiting for the engine's own news of the change.
fn keep(s: &mut State, game: GameEntity) {
    s.entities.insert(game.id.to_string(), game);
}

/// Bytes as people read them.
fn size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["bytes", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit + 1 < UNITS.len() {
        value /= 1000.0;
        unit += 1;
    }
    match unit {
        0 => format!("{bytes} bytes"),
        _ => format!("{value:.1} {}", UNITS[unit]),
    }
}

/// A moment in the player's own time zone.
pub fn moment(at: chrono::DateTime<chrono::Utc>) -> String {
    at.with_timezone(&chrono::Local)
        .format("%-d %b %Y, %H:%M")
        .to_string()
}

#[cfg(test)]
mod tests;
