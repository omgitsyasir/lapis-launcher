//! Every remote on a card: how it is, the one thing it needs, and the rest folded away.

use lapis_domain::{Dataset, RemoteAction, RemoteEncryption, RemoteState};
use lapis_engine::RemoteDto;
use rune::{Color, El, col, row, spacer, text};

use super::light::{backend, glyph_of};
use super::overview::{badge, resting};
use super::words::{size, when};
use super::{Store, remotes, setup};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, danger, note, primary, section, toggle};

const DATASETS: [(Dataset, &str, &str); 6] = [
    (
        Dataset::Library,
        "Library",
        "Your games with their details, artwork choices and settings.",
    ),
    (Dataset::Saves, "Saves", "Save files and their history."),
    (
        Dataset::Playtime,
        "Playtime",
        "How long you played, added up over your devices.",
    ),
    (Dataset::History, "Play sessions", "When you played."),
    (Dataset::Achievements, "Achievements", "What you unlocked."),
    (
        Dataset::ConfigProfiles,
        "Setups",
        "Saved configuration profiles.",
    ),
];

fn state_of(store: &Store, remote: &RemoteDto) -> (&'static str, Color) {
    let id = &remote.remote_id;
    match remote.status.state {
        _ if store.passing.contains(id) || store.asked => ("Syncing", blue()),
        RemoteState::Ok if store.failures.contains_key(id) => ("Problem", red()),
        RemoteState::Ok => ("Connected", green()),
        RemoteState::Degraded => ("Partly working", amber()),
        RemoteState::Offline => ("Cannot be reached", muted()),
        RemoteState::AuthRequired => ("Needs signing in", amber()),
        RemoteState::Locked if remote.status.action == Some(RemoteAction::Create) => {
            ("Needs a passphrase", amber())
        }
        RemoteState::Locked => ("Locked", amber()),
        RemoteState::Error => ("Problem", red()),
    }
}

fn facts(remote: &RemoteDto) -> String {
    let mut parts = Vec::new();
    parts.push(match remote.last_sync_at {
        Some(at) => format!("Synced {}", when(at)),
        None => "Not synced yet".into(),
    });
    let encrypted = remote.status.encryption.unwrap_or(remote.encryption);
    if encrypted == RemoteEncryption::EndToEnd || chosen_encryption(remote) == Some(true) {
        parts.push("encrypted".into());
    } else if chosen_encryption(remote) == Some(false) {
        parts.push("not encrypted".into());
    }
    match (remote.status.used_bytes, remote.status.quota_bytes) {
        (Some(used), Some(all)) => parts.push(format!("{} of {} used", size(used), size(all))),
        (Some(used), None) if used > 0 => parts.push(format!("{} used", size(used))),
        _ => {}
    }
    parts.join("  ·  ")
}

/// Whether the store encrypts here; `None` when the remote does not say.
fn chosen_encryption(remote: &RemoteDto) -> Option<bool> {
    let store = remote.extension_id == super::schema::STORE;
    match remote.config.get("encryption").and_then(|e| e.as_str()) {
        Some("none") => Some(false),
        Some(_) => Some(true),
        // The store encrypts unless it is told not to.
        None => (store && remote.config.get("backend").is_some()).then_some(true),
    }
}

/// The one thing the remote waits for, as a button.
fn needed(remote: &RemoteDto) -> Option<El> {
    let id = remote.remote_id.clone();
    let act = |label: &str| {
        let id = id.clone();
        primary(&format!("fix-{id}"), label).on_press(move |s: &mut State| setup::carry_on(s, &id))
    };
    let state = remote.status.state;
    let disabled = remote.status.code.as_deref() == Some("extension.disabled");
    Some(match remote.status.action {
        _ if disabled => {
            let extension = remote.extension_id.clone();
            primary(&format!("on-{id}"), "Turn its extension on")
                .on_press(move |s: &mut State| setup::turn_on(s, extension.clone()))
        }
        Some(RemoteAction::Create) => act("Set a passphrase"),
        Some(RemoteAction::Unlock) => act("Unlock"),
        Some(RemoteAction::Authorize) => act("Sign in"),
        Some(RemoteAction::EditConfig) => primary(&format!("fix-{id}"), "Fix its settings")
            .on_press(move |s: &mut State| setup::edit(s, &id)),
        None if state == RemoteState::Locked => act("Unlock"),
        None if state == RemoteState::AuthRequired => act("Sign in"),
        None => return None,
    })
}

fn line(words: impl Into<String>, color: Color) -> El {
    text(words.into()).font(LABEL.lh(18.0)).color(color).wrap()
}

fn card(s: &State, remote: &RemoteDto) -> El {
    let store = &s.areas.sync;
    let id = remote.remote_id.clone();
    let busy = store.busy.contains(&id);
    let (state, color) = state_of(store, remote);
    let fold = format!("remote-{id}");
    let open = s.form.unfolded.contains(&fold);
    let words = col()
        .grow(1.0)
        .shrink()
        .gap(5.0)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(
                    text(remote.name.clone())
                        .font(STRONG)
                        .color(ink())
                        .truncate(),
                )
                .child(text(state).font(LABEL).color(color)),
        )
        .child(line(facts(remote), muted()));
    let mut head = row()
        .w_full()
        .gap(14.0)
        .center_y()
        .child(badge(glyph_of(backend(remote)), color, 40.0))
        .child(words);
    if let Some(fix) = needed(remote) {
        head = head.child(resting(fix, busy));
    }
    let head = head.child(
        button(
            &fold,
            &icons::SETTINGS,
            if open { "Close" } else { "Manage" },
        )
        .label(format!("Manage {}", remote.name))
        .on_press({
            let fold = fold.clone();
            move |s: &mut State| s.form.fold(&fold)
        }),
    );
    let mut card = col()
        .key(format!("card-{id}"))
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(surface())
        .border(1.0, edge())
        .child(head);
    if store.signing_in.contains(&id) {
        card = card.child(line("Waiting for you to sign in in the browser.", blue()));
    } else if let Some(message) = remote.status.message.as_ref().filter(|m| !m.is_empty()) {
        card = card.child(line(message.clone(), amber()));
    }
    if let Some(why) = store.failures.get(&id) {
        card = card.child(line(format!("The last sync stopped: {why}"), red()));
    }
    if let Some((good, words)) = store.said.get(&id) {
        card = card.child(line(words.clone(), if *good { green() } else { red() }));
    }
    if !remote.secret_store_available {
        card = card.child(line(
            "Windows did not open its keychain, so the stored sign-in cannot be read.",
            red(),
        ));
    }
    if open {
        card = card.child(manage(s, remote, busy));
    }
    card
}

fn manage(s: &State, remote: &RemoteDto, busy: bool) -> El {
    let id = &remote.remote_id;
    let press = |key: &str, glyph, label: &str, act: fn(&mut State, &RemoteDto)| {
        let remote = remote.clone();
        resting(button(&format!("{key}-{id}"), glyph, label), busy)
            .on_press(move |s: &mut State| act(s, &remote))
    };
    let mut acts = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .child(press("pass", &icons::REFRESH, "Sync now", |s, r| {
            remotes::sync_now(s, Some(r.remote_id.clone()));
        }))
        .child(press("test", &icons::CHECK, "Test", remotes::test))
        .child(press("edit", &icons::EDIT, "Name & settings", |s, r| {
            setup::edit(s, &r.remote_id);
        }));
    let signs_in = ["gdrive", "onedrive", "dropbox"].contains(&backend(remote));
    if signs_in && remote.status.state != RemoteState::AuthRequired {
        acts = acts.child(press("auth", &icons::EXTERNAL, "Sign in again", |s, r| {
            remotes::authorize(s, r);
        }));
    }
    if chosen_encryption(remote) == Some(true) && remote.status.state == RemoteState::Ok {
        acts = acts.child(press("lock", &icons::LOCK, "Lock", remotes::lock));
    }
    let mut list = col()
        .w_full()
        .child(text("What it carries").font(STRONG).color(ink()));
    for (dataset, name, about) in DATASETS {
        if !setup::carries(s, &remote.extension_id, dataset) {
            continue;
        }
        let on = remote.datasets.contains(&dataset);
        let at = remote.clone();
        list = list.child(resting(
            toggle(format!("{name}-{id}"), name, about, on, move |s| {
                carry(s, &at, dataset, !on);
            }),
            busy,
        ));
    }
    let gone = remote.clone();
    col()
        .w_full()
        .gap(16.0)
        .child(acts)
        .child(list)
        .child(note("Turning something off keeps what is already stored."))
        .child(
            row().w_full().child(spacer()).child(
                resting(danger(&format!("remove-{id}"), "Remove this remote"), busy)
                    .on_press(move |s: &mut State| remotes::remove(s, &gone)),
            ),
        )
}

/// Turns a kind of data on or off for a remote.
pub fn carry(s: &mut State, remote: &RemoteDto, dataset: Dataset, on: bool) {
    let mut chosen = remote.datasets.clone();
    chosen.retain(|d| *d != dataset);
    if on {
        chosen.push(dataset);
    }
    if chosen.is_empty() {
        s.toast_bad(
            "A remote carries at least one thing",
            "Remove the remote to stop syncing with it",
        );
        return;
    }
    let id = remote.remote_id.clone();
    if !s.areas.sync.busy.insert(id.clone()) {
        return;
    }
    let at = id.clone();
    s.ask(
        |backend| async move { backend.set_remote_datasets(id, chosen).await },
        move |s, answer| {
            s.areas.sync.busy.remove(&at);
            if let Err(why) = answer {
                s.toast_bad("That did not change", why);
            }
            super::refresh(s);
        },
    );
}

pub fn view(s: &State) -> El {
    let store = &s.areas.sync;
    let mut whole = section("Remotes").gap(12.0);
    for remote in store.remotes() {
        whole = whole.child(card(s, remote));
    }
    if store.remotes().is_empty() {
        whole = whole.child(note(
            "Connect Google Drive, a folder on another drive or your network, WebDAV or S3 storage. \
             Your saves and playtime then follow you to every computer you connect to the same place.",
        ));
    }
    whole.child(row().child(
        button("sync-add", &icons::ADD, "Connect storage").on_press(|s: &mut State| setup::add(s)),
    ))
}
