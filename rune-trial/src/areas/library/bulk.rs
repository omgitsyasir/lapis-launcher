//! Choosing several games, and what can be done to all of them at once.

use lapis_domain::InstallOrigin;
use lapis_launcher_core::uninstall_options::UninstallChoice;
use uuid::Uuid;

use super::details::{self, Change, games};
use super::{choose, memo};
use crate::engine::source;
use crate::state::State;

pub const TAG_FIELD: &str = "library.tag";

pub fn toggle(s: &mut State, index: usize) {
    let Some(game) = s.games.get(index) else {
        return;
    };
    let (id, record) = (game.id.clone(), game.record().to_string());
    let store = &mut s.areas.library;
    if !store.selected.remove(&record) {
        store.selected.insert(record);
    }
    store.anchor = Some(id);
}

/// Chooses everything between the last chosen game and this one, as shown.
pub fn extend(s: &mut State, index: usize) {
    let shown = memo::shown(s);
    let place = |id: Option<&String>| {
        let id = id?;
        shown.iter().position(|&i| &s.games[i].id == id)
    };
    let to = shown.iter().position(|&i| i == index);
    let (Some(from), Some(to)) = (place(s.areas.library.anchor.as_ref()), to) else {
        toggle(s, index);
        return;
    };
    let range = &shown[from.min(to)..=from.max(to)];
    let records: Vec<String> = range
        .iter()
        .map(|&i| s.games[i].record().to_string())
        .collect();
    s.areas.library.selected.extend(records);
}

pub fn everything(s: &mut State) {
    let shown = memo::shown(s);
    let records = shown.iter().map(|&i| s.games[i].record().to_string());
    s.areas.library.selected = records.collect();
}

pub fn clear(s: &mut State) {
    s.areas.library.selected.clear();
    s.areas.library.anchor = None;
}

pub fn chosen(s: &State) -> Vec<String> {
    s.areas.library.selected.iter().cloned().collect()
}

/// Whether every chosen game already has a mark, so that the button takes it away.
pub fn all(s: &State, has: impl Fn(&crate::logic::facts::Row) -> bool) -> bool {
    let index = memo::index(s);
    let store = &s.areas.library;
    let mut chosen = (0..s.games.len())
        .filter(|&i| store.selected.contains(s.games[i].record()))
        .filter_map(|i| memo::row(s, &index, i))
        .peekable();
    chosen.peek().is_some() && chosen.all(|row| has(&row))
}

pub fn favourite(s: &mut State) {
    let on = !all(s, |row| row.favourite);
    details::change(s, chosen(s), Change::Favourite(on), true);
}

pub fn pin(s: &mut State) {
    let on = !all(s, |row| row.pinned);
    let chosen = chosen(s);
    choose::pin(s, &chosen, on);
    let title = if on { "Pinned" } else { "Unpinned" };
    s.toast(title, games(chosen.len()));
}

pub fn hide(s: &mut State) {
    let on = !all(s, |row| row.facts.hidden);
    details::change(s, chosen(s), Change::Hidden(on), true);
}

pub fn tag(s: &mut State) {
    let Some(tag) = s.form.filled(TAG_FIELD) else {
        s.toast_bad("No tag to add", "Type its name first");
        return;
    };
    s.form.forget(TAG_FIELD);
    details::change(s, chosen(s), Change::Tag(tag), true);
}

/// Fetches the store's details again; what the player changed stays.
pub fn refresh(s: &mut State, records: Vec<String>) {
    let ids: Vec<Uuid> = records.iter().filter_map(|r| r.parse().ok()).collect();
    if ids.is_empty() {
        return;
    }
    s.toast("Refreshing details", games(ids.len()));
    s.ask(
        move |backend| async move {
            let (mut done, mut failed) = (Vec::new(), Vec::new());
            for id in ids {
                match backend.refresh_metadata(id, false).await {
                    Ok(_) => done.push(id),
                    Err(error) => failed.push(error.message),
                }
            }
            Ok((done, failed))
        },
        |s, answer| match answer {
            Ok((done, failed)) => {
                // New artwork may have come with the details.
                if !done.is_empty() {
                    s.reload_library();
                }
                let count = done.len();
                // New save rules may point at saves that were not known before.
                for id in done {
                    crate::areas::sync::import_existing_saves(s, id);
                }
                match failed.first() {
                    Some(why) => s.toast_bad(
                        format!("{} not refreshed", games(failed.len())),
                        why.clone(),
                    ),
                    None => s.toast("Details refreshed", games(count)),
                }
            }
            Err(why) => s.toast_bad("Details were not refreshed", why),
        },
    );
}

/// The chosen games a Lapis server can send, and how many of the chosen it cannot.
pub fn installable(s: &State) -> (Vec<String>, usize) {
    let index = memo::index(s);
    let (mut ready, mut other) = (Vec::new(), 0);
    let mut seen = std::collections::HashSet::new();
    for (game, facts) in s.games.iter().zip(&index.facts) {
        let record = game.record();
        if !s.areas.library.selected.contains(record) || !seen.insert(record) {
            continue;
        }
        if facts.on_server
            && !game.installed
            && !crate::views::primary::unready(s, game)
            && s.job(game).is_none()
        {
            ready.push(record.to_string());
        } else {
            other += 1;
        }
    }
    (ready, other)
}

/// Asks the engine for one game after another, so that each finds a folder of its own.
fn queue(s: &mut State, records: Vec<String>) {
    let ids: Vec<Uuid> = records.iter().filter_map(|r| r.parse().ok()).collect();
    s.ask(
        move |backend| async move {
            let mut failed = Vec::new();
            for id in ids {
                match source::install(&backend, id).await {
                    Ok(Some(_)) => {}
                    Ok(None) => failed.push(source::NO_SERVER.to_string()),
                    Err(error) => failed.push(error.message),
                }
            }
            Ok(failed)
        },
        |s, answer: Result<Vec<String>, String>| match answer {
            Ok(failed) if failed.is_empty() => {}
            Ok(failed) => {
                let title = format!("{} did not start to install", games(failed.len()));
                s.toast_bad(title, failed[0].clone());
            }
            Err(error) => s.toast_bad("Nothing was installed", error),
        },
    );
}

/// Installs from the player's own Lapis servers only, as the single install does.
pub fn install(s: &mut State) {
    let (ready, other) = installable(s);
    if ready.is_empty() {
        s.toast_bad(
            "Nothing to install",
            "None of the chosen games is on a Lapis server and not yet installed",
        );
        return;
    }
    let mut detail = "They download from your Lapis servers, beside your other games.".to_string();
    if other > 0 {
        let rest = games(other);
        detail += &format!(" {rest} already installed or on no server will be left out.");
    }
    let title = format!("Install {}?", games(ready.len()));
    s.confirm(title, detail, "Install", false, move |s| {
        clear(s);
        queue(s, ready);
    });
}

/// The chosen games whose files Lapis put there and may take away, by record and title; and
/// how many of the chosen installed games are the player's own folders.
fn removable(s: &State) -> (Vec<(Uuid, String)>, usize) {
    let (mut ours, mut own) = (Vec::new(), 0);
    for record in &s.areas.library.selected {
        let Some(game) = s.entities.get(record) else {
            continue;
        };
        if game.install_dir.is_none() || s.live.runs.contains_key(record) {
            continue;
        }
        if game.install_origin == InstallOrigin::Adopted {
            own += 1;
        } else {
            ours.push((game.id, game.title.clone()));
        }
    }
    (ours, own)
}

/// Deletes the files of the chosen games. Saves, snapshots and the library's records stay.
pub fn uninstall(s: &mut State) {
    let (ours, own) = removable(s);
    if ours.is_empty() {
        s.toast_bad(
            "Nothing to uninstall",
            if own > 0 {
                "Lapis did not install these folders. Uninstall such a game on its Edit tab"
            } else {
                "None of the chosen games is installed, or they are running"
            },
        );
        return;
    }
    let mut names: Vec<&str> = ours.iter().take(6).map(|(_, name)| name.as_str()).collect();
    let more = format!("and {} more", ours.len().saturating_sub(6));
    if ours.len() > 6 {
        names.push(&more);
    }
    let mut detail = format!(
        "This deletes the files of {}. Saves and the games' places in the library stay.",
        names.join(", ")
    );
    if own > 0 {
        detail += &format!(
            " {} in folders Lapis did not install will be left alone.",
            games(own)
        );
    }
    let title = format!("Uninstall {}?", games(ours.len()));
    s.confirm(title, detail, "Uninstall", true, move |s| remove(s, ours));
}

fn remove(s: &mut State, ours: Vec<(Uuid, String)>) {
    s.toast("Uninstalling", games(ours.len()));
    s.ask(
        move |backend| async move {
            let (mut done, mut failed) = (0, Vec::new());
            for (id, title) in ours {
                let choice = UninstallChoice {
                    files: true,
                    ..UninstallChoice::default()
                };
                match backend.uninstall_game(id, choice).await {
                    Ok(_) => done += 1,
                    Err(error) => failed.push(format!("{title}: {}", error.message)),
                }
            }
            Ok((done, failed))
        },
        |s, answer| match answer {
            Ok((done, failed)) if failed.is_empty() => {
                clear(s);
                s.toast("Uninstalled", games(done));
            }
            Ok((_, failed)) => s.toast_bad(
                format!("{} not uninstalled", games(failed.len())),
                failed.join("; "),
            ),
            Err(why) => s.toast_bad("Nothing was uninstalled", why),
        },
    );
}
