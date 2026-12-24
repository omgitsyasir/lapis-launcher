//! Finding games in the catalogues that metadata extensions bring: by words or by tag.

use lapis_engine::{EngineError, LibraryCandidate, SearchResult, TagGroup};
use lapis_launcher_core::GameDetails;
use uuid::Uuid;

use super::{pictures, saves, wizard};
use crate::state::State;

pub const QUERY: &str = "get.search";
const LIMIT: u32 = 24;

#[derive(Default)]
pub struct Search {
    /// Counts questions, so that a slow answer to an old one is dropped.
    asked: u64,
    /// The words the results are for; empty when a tag was browsed.
    pub words: String,
    pub results: Vec<LibraryCandidate>,
    pub busy: bool,
    pub error: Option<String>,
    /// No enabled extension can search.
    pub nobody: bool,
    /// The catalogues to choose from, and the chosen one.
    pub providers: Vec<String>,
    pub provider: Option<String>,
    pub groups: Vec<TagGroup>,
    pub tags_busy: bool,
    pub tag: Option<String>,
    /// The game its dialog is about.
    pub look: Option<LibraryCandidate>,
    pub details: Option<GameDetails>,
    pub adding: bool,
}

/// Asks for tags on the first visit, and again after a visit that failed.
pub fn enter(s: &mut State) {
    s.ask(
        |backend| async move { backend.extension_registry().await },
        |s, answer| {
            let Ok(registry) = answer else { return };
            let names = registry.metadata.iter();
            let names = names.filter_map(|c| c.key.strip_prefix("metadata:"));
            let search = &mut s.areas.get.search;
            search.providers = names.map(str::to_string).collect();
            search.providers.dedup();
            let gone = |p: &String| !search.providers.contains(p);
            if search.provider.as_ref().is_some_and(gone) {
                search.provider = None;
            }
        },
    );
    if s.areas.get.search.groups.is_empty() {
        tags(s);
    }
}

/// Takes what every question's answer has in common; the results when it is still wanted.
fn settle<T>(
    s: &mut State,
    asked: u64,
    answer: Result<Result<T, EngineError>, String>,
) -> Option<T> {
    let search = &mut s.areas.get.search;
    if search.asked != asked {
        return None;
    }
    (search.busy, search.tags_busy) = (false, false);
    match answer {
        Ok(Ok(found)) => Some(found),
        Ok(Err(error)) if error.code == "metadata.noProvider" => {
            search.nobody = true;
            None
        }
        Ok(Err(error)) => {
            search.error = Some(error.message);
            None
        }
        Err(error) => {
            search.error = Some(error);
            None
        }
    }
}

fn begin(s: &mut State) -> (u64, Option<String>) {
    let search = &mut s.areas.get.search;
    search.asked += 1;
    search.error = None;
    search.nobody = false;
    (search.asked, search.provider.clone())
}

pub fn tags(s: &mut State) {
    let (asked, provider) = begin(s);
    s.areas.get.search.tags_busy = true;
    s.ask(
        // The error stays whole: its code says whether anyone can search at all.
        |backend| async move { Ok(backend.discover_tags(provider).await) },
        move |s, answer| {
            let Some(catalog) = settle(s, asked, answer) else {
                return;
            };
            let search = &mut s.areas.get.search;
            search.groups = catalog.groups;
            let first = search.groups.iter().flat_map(|g| &g.tags).next();
            if let Some(first) = first.map(|t| t.id.clone())
                && search.results.is_empty()
            {
                browse(s, &first);
            }
        },
    );
}

fn take(s: &mut State, asked: u64, answer: Result<Result<SearchResult, EngineError>, String>) {
    let Some(found) = settle(s, asked, answer) else {
        return;
    };
    let urls: Vec<String> = found.candidates.iter().filter_map(picture_of).collect();
    s.areas.get.search.results = found.candidates;
    pictures::want(s, urls);
}

/// The widest picture a result has.
pub fn picture_of(found: &LibraryCandidate) -> Option<String> {
    let art = &found.candidate.artwork;
    [&art.header_url, &art.capsule_url, &art.cover_url]
        .into_iter()
        .flatten()
        .next()
        .cloned()
}

pub fn browse(s: &mut State, tag: &str) {
    let (asked, provider) = begin(s);
    let search = &mut s.areas.get.search;
    search.busy = true;
    search.words.clear();
    search.results.clear();
    search.tag = Some(tag.to_string());
    let tag = tag.to_string();
    s.ask(
        move |backend| async move { Ok(backend.list_by_tag(tag, LIMIT, provider).await) },
        move |s, answer| take(s, asked, answer),
    );
}

pub fn run(s: &mut State) {
    let Some(words) = s.form.filled(QUERY) else {
        return clear(s);
    };
    let (asked, provider) = begin(s);
    let search = &mut s.areas.get.search;
    search.busy = true;
    search.words = words.clone();
    search.results.clear();
    search.tag = None;
    s.ask(
        move |backend| async move { Ok(backend.search_games(words, LIMIT, provider).await) },
        move |s, answer| take(s, asked, answer),
    );
}

/// Back to browsing.
pub fn clear(s: &mut State) {
    s.form.set(QUERY, "");
    let search = &mut s.areas.get.search;
    search.words.clear();
    search.results.clear();
    let first = search.groups.iter().flat_map(|g| &g.tags).next();
    match first.map(|t| t.id.clone()) {
        Some(first) => browse(s, &first),
        None => tags(s),
    }
}

pub fn choose_provider(s: &mut State, name: &str) {
    s.areas.get.search.provider = Some(name.to_string());
    s.areas.get.search.groups.clear();
    if s.form.filled(QUERY).is_some() {
        run(s);
    } else {
        s.areas.get.search.results.clear();
        tags(s);
    }
}

/// Opens the dialog about one result and asks for what else is known.
pub fn look(s: &mut State, found: LibraryCandidate) {
    let id = found.candidate.canonical_id.to_string();
    s.areas.get.search.look = Some(found);
    s.areas.get.search.details = None;
    s.show(super::candidate::dialog);
    let asked = id.clone();
    s.ask(
        move |backend| async move { backend.game_details(asked).await },
        move |s, answer| {
            let search = &mut s.areas.get.search;
            let same = |f: &LibraryCandidate| f.candidate.canonical_id.to_string() == id;
            if search.look.as_ref().is_some_and(same) {
                // Without more details the dialog still says what the search found.
                search.details = answer.ok().flatten();
                let wanted = search.details.as_ref().map(super::preview::pictures);
                super::pictures::want(s, wanted.unwrap_or_default());
            }
        },
    );
}

/// Adds the game of the dialog to the library; `install` goes on to the install dialog.
pub fn add(s: &mut State, install: bool) {
    let search = &mut s.areas.get.search;
    let Some(found) = search.look.clone().filter(|_| !search.adding) else {
        return;
    };
    search.adding = true;
    let title = found.candidate.title.clone();
    let id = found.candidate.canonical_id.to_string();
    s.ask(
        move |backend| async move { backend.add_catalog_game(id, title).await },
        move |s, answer| {
            s.areas.get.search.adding = false;
            match answer {
                Ok(game) => added(s, &found, game.id, install),
                Err(error) => s.toast_bad("It was not added", error),
            }
        },
    );
}

fn added(s: &mut State, found: &LibraryCandidate, id: Uuid, install: bool) {
    let search = &mut s.areas.get.search;
    let same = |c: &LibraryCandidate| c.candidate.canonical_id == found.candidate.canonical_id;
    for result in search.results.iter_mut().filter(|c| same(c)) {
        result.in_library = Some(id);
    }
    if search.look.as_ref().is_some_and(same) {
        s.close_dialog();
    }
    s.toast(
        format!("Added {}", found.candidate.title),
        "Its details and artwork are on their way",
    );
    if install {
        wizard::open(s, &id.to_string());
    }
    saves::import(s, id, true, |s, report| {
        if let Some(problem) = report.problems.first() {
            s.toast_bad(format!("{} is in your library", report.title), problem);
        }
    });
}
