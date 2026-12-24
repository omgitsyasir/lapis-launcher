//! Changes to the player's own details of one or many games, with everything else kept.

use lapis_domain::EffectiveDetails;
use lapis_engine::{GameEntity, UserDetailsInput};
use uuid::Uuid;

use crate::logic::user_details::user_details_input;
use crate::state::State;

#[derive(Clone, Debug)]
pub enum Change {
    Favourite(bool),
    Hidden(bool),
    Tag(String),
}

impl Change {
    fn done(&self) -> String {
        match self {
            Change::Favourite(true) => "Added to favourites".into(),
            Change::Favourite(false) => "Removed from favourites".into(),
            Change::Hidden(true) => "Hidden from the library".into(),
            Change::Hidden(false) => "Shown in the library again".into(),
            Change::Tag(tag) => format!("Tagged “{tag}”"),
        }
    }

    pub(super) fn input(&self, game: &GameEntity) -> UserDetailsInput {
        let mut input = user_details_input(game);
        match self {
            Change::Favourite(on) => input.favorite = *on,
            Change::Hidden(on) => input.hidden = *on,
            Change::Tag(tag) => {
                let tags = input
                    .tags
                    .get_or_insert_with(|| EffectiveDetails::of(game).tags);
                if !tags.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
                    tags.push(tag.clone());
                }
            }
        }
        input
    }
}

/// How a change to many games went.
#[derive(Default)]
struct Outcome {
    changed: Vec<GameEntity>,
    failed: Vec<String>,
}

pub fn games(count: usize) -> String {
    if count == 1 {
        "1 game".into()
    } else {
        format!("{count} games")
    }
}

/// Makes one change to each record. `say` tells the player when it worked; a failure is
/// always told.
pub fn change(s: &mut State, records: Vec<String>, change: Change, say: bool) {
    let (known, demo): (Vec<String>, Vec<String>) = records
        .into_iter()
        .partition(|record| s.entities.contains_key(record));
    if let Change::Favourite(on) = change {
        // This app's own list keeps the games the engine has no record of, and must not
        // bring back a favourite that was just taken away.
        let own = if on {
            &demo
        } else {
            &[demo.clone(), known.clone()].concat()
        };
        keep_own(s, own, on);
    } else if known.is_empty() && !demo.is_empty() {
        s.toast_bad(
            "Nothing changed",
            "The Lapis engine has no record of this game",
        );
    }
    let ids: Vec<Uuid> = known.iter().filter_map(|r| r.parse().ok()).collect();
    if ids.is_empty() {
        return;
    }
    let done = change.done();
    s.ask(
        move |backend| async move {
            let mut outcome = Outcome::default();
            for id in ids {
                // Read just before it is written, so a change made elsewhere is not undone.
                let answer = match backend.get_game(id).await {
                    Ok(Some(game)) => backend.set_user_details(id, change.input(&game)).await,
                    Ok(None) => continue,
                    Err(error) => Err(error),
                };
                match answer {
                    Ok(game) => outcome.changed.push(game),
                    Err(error) => outcome.failed.push(error.message),
                }
            }
            Ok(outcome)
        },
        move |s, outcome| match outcome {
            Ok(outcome) => {
                let count = outcome.changed.len();
                for game in outcome.changed {
                    s.entities.insert(game.id.to_string(), game);
                }
                s.areas.library.memo.forget();
                if let Some(why) = outcome.failed.first() {
                    let failed = games(outcome.failed.len());
                    s.toast_bad(format!("{failed} did not change"), why.clone());
                } else if say {
                    s.toast(done, games(count));
                }
            }
            Err(why) => s.toast_bad("Nothing changed", why),
        },
    );
}

/// Adds or removes records in this app's own list of favourites.
fn keep_own(s: &mut State, records: &[String], on: bool) {
    if records.is_empty() {
        return;
    }
    let mut changed = false;
    if on {
        for game in s
            .games
            .iter()
            .filter(|g| records.iter().any(|r| r == g.record()))
        {
            changed |= s.prefs.favourites.insert(game.id.clone());
        }
    } else {
        let before = s.prefs.favourites.len();
        s.prefs
            .favourites
            .retain(|id| !records.iter().any(|r| r == record_of(id)));
        changed = s.prefs.favourites.len() != before;
    }
    if changed {
        s.prefs.save();
    }
}

fn record_of(id: &str) -> &str {
    id.rsplit_once('-').map_or(id, |(record, _)| record)
}

/// Hands the favourites this app kept for itself to the engine. An entry leaves the old list
/// only once the engine has it, so a failure loses nothing and the next start tries again.
pub fn move_favourites(s: &mut State) {
    // A headless render only looks.
    if s.prefs.frozen || s.live.engine.is_none() {
        return;
    }
    let old: std::collections::BTreeSet<String> = s
        .prefs
        .favourites
        .iter()
        .map(|id| record_of(id).to_string())
        .filter(|record| s.entities.contains_key(record))
        .collect();
    let ids: Vec<Uuid> = old.iter().filter_map(|r| r.parse().ok()).collect();
    if ids.is_empty() {
        return;
    }
    s.ask(
        move |backend| async move {
            let mut moved = Vec::new();
            for id in ids {
                let Ok(Some(mut game)) = backend.get_game(id).await else {
                    continue;
                };
                if !game.user.favorite {
                    let input = Change::Favourite(true).input(&game);
                    match backend.set_user_details(id, input).await {
                        Ok(changed) => game = changed,
                        Err(_) => continue,
                    }
                }
                moved.push(game);
            }
            Ok(moved)
        },
        |s, moved| {
            let moved = moved.unwrap_or_default();
            let records: Vec<String> = moved.iter().map(|g| g.id.to_string()).collect();
            for game in moved {
                s.entities.insert(game.id.to_string(), game);
            }
            keep_own(s, &records, false);
            s.areas.library.memo.forget();
        },
    );
}
