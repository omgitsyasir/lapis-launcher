//! The saved states of a game, from this PC and from the other devices.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use lapis_domain::{SaveLineageEntry, SnapshotCategory};
use lapis_engine::SaveNodeDto;
use rune::{El, Tx, col};

use super::{restore, shared::*};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, fact, note};

/// One saved state, whoever made it.
#[derive(Debug, Clone, PartialEq)]
pub struct Save {
    pub id: String,
    pub title: String,
    pub at: DateTime<Utc>,
    pub bytes: Option<u64>,
    pub device: Option<String>,
    pub provider: Option<String>,
    pub conflict: bool,
    /// The newest state of some device.
    pub head: bool,
    /// Its files are only on another device or a server.
    pub remote: bool,
    /// Names and values for the unfolded line.
    pub facts: Vec<(&'static str, String)>,
}

fn title(label: Option<&str>, reason: Option<&str>) -> String {
    let given = [label, reason].into_iter().flatten().map(str::trim);
    let mut given = given.filter(|t| !t.is_empty());
    given.next().unwrap_or("Saved state").into()
}

fn category(kind: &SnapshotCategory) -> &'static str {
    match kind {
        SnapshotCategory::Save => "saves",
        SnapshotCategory::Config => "settings",
        SnapshotCategory::Emulator => "emulator saves",
    }
}

pub fn from_entry(entry: SaveLineageEntry) -> Save {
    let mut facts = vec![("Taken", moment(entry.saved_at))];
    if !entry.categories.is_empty() {
        let kinds: Vec<_> = entry.categories.iter().map(category).collect();
        facts.push(("Holds", kinds.join(", ")));
    }
    facts.extend(entry.note.clone().map(|n| ("Note", n)));
    facts.extend(entry.reason.clone().map(|r| ("Why", r)));
    facts.extend(entry.parent_save_id.clone().map(|p| ("Follows", p)));
    facts.extend(entry.device_id.clone().map(|d| ("Device", d)));
    Save {
        title: title(entry.label.as_deref(), entry.reason.as_deref()),
        at: entry.saved_at,
        bytes: entry.size_bytes,
        device: None,
        provider: Some(entry.provider),
        conflict: entry.conflict,
        head: false,
        remote: false,
        facts,
        id: entry.save_id,
    }
}

fn from_node(node: SaveNodeDto) -> Save {
    Save {
        title: title(node.label.as_deref(), node.reason.as_deref()),
        at: node.saved_at,
        bytes: Some(node.size_bytes),
        device: None,
        provider: None,
        conflict: false,
        head: false,
        remote: false,
        facts: vec![("Taken", moment(node.saved_at))],
        id: node.save_id,
    }
}

/// Puts what the devices tell each other onto what this PC recorded, newest first.
pub fn merge(lineage: Vec<SaveLineageEntry>, nodes: Vec<SaveNodeDto>) -> Vec<Save> {
    let mut saves: Vec<Save> = lineage.into_iter().map(from_entry).collect();
    let mut place: HashMap<String, usize> = HashMap::new();
    for (at, save) in saves.iter().enumerate() {
        place.entry(save.id.clone()).or_insert(at);
    }
    for node in nodes {
        let (head, remote, conflict) = (node.is_head, !node.blobs_local, node.conflict);
        let device = node.device_name.clone().unwrap_or(node.device_id.clone());
        let played = node.playtime_seconds;
        let parents = node.parents.join(", ");
        let at = match place.get(&node.save_id) {
            Some(at) => *at,
            None => {
                saves.push(from_node(node));
                saves.len() - 1
            }
        };
        let save = &mut saves[at];
        (save.head, save.remote) = (head, remote);
        save.conflict |= conflict;
        save.facts.retain(|(name, _)| *name != "Device");
        save.facts.push(("Device", device.clone()));
        save.device = Some(device);
        if let Some(seconds) = played {
            let time = format!("{} h {:02} min", seconds / 3600, seconds % 3600 / 60);
            save.facts.push(("Played until then", time));
        }
        if !parents.is_empty() && !save.facts.iter().any(|(name, _)| *name == "Follows") {
            save.facts.push(("Follows", parents));
        }
    }
    saves.sort_by_key(|s| std::cmp::Reverse(s.at));
    saves
}

pub fn detail(save: &Save, now: DateTime<Utc>) -> String {
    let mut parts = vec![ago(save.at, now)];
    parts.extend(save.bytes.map(size));
    parts.extend(save.device.clone());
    parts.extend(save.provider.clone());
    parts.join("  ·  ")
}

pub fn badges(save: &Save) -> Vec<El> {
    let marks = [
        (save.conflict, "Conflict", red()),
        (save.head, "Newest of its device", blue()),
        (save.remote, "Not on this PC", amber()),
    ];
    let on = marks.into_iter().filter(|(on, ..)| *on);
    on.map(|(_, name, tint)| badge(name, tint)).collect()
}

fn line(s: &State, save: &Save, now: DateTime<Utc>) -> El {
    let key = format!("launch.save.{}", save.id);
    let open = s.form.unfolded.contains(&key);
    let at = key.clone();
    let more = button(
        &format!("{key}.more"),
        if open { &icons::UP } else { &icons::DOWN },
        "",
    )
    .label(if open { "Hide details" } else { "Show details" })
    .on_press(move |s: &mut State| s.form.fold(&at));
    let line = entry(
        key,
        heading(&save.title, badges(save)),
        detail(save, now),
        more,
    );
    if !open {
        return line;
    }
    let mut facts = col().w_full().px(12.0).gap(2.0);
    for (name, value) in &save.facts {
        facts = facts.child(fact(name, value.clone()));
    }
    col().w_full().gap(8.0).child(line).child(
        facts
            .child(fact("ID", save.id.clone()))
            .child(tools(s, save)),
    )
}

fn tools(s: &State, save: &Save) -> El {
    let id = save.id.clone();
    let mut list = vec![
        button(&format!("copy-{id}"), &icons::COPY, "Copy ID")
            .on_press(move |_: &mut State, tx: &mut Tx| tx.copy(id.clone())),
    ];
    if save.remote {
        let id = save.id.clone();
        list.push(match s.areas.launch.fetching.get(&save.id) {
            Some((done, all)) if busy(s, &format!("fetch-{id}")) => {
                note(format!("Fetched {} of {}", size(*done), size(*all)))
            }
            _ => work_button(
                s,
                &format!("fetch-{id}"),
                &icons::DOWNLOAD,
                "Bring to this PC",
                move |s| restore::fetch(s, id.clone()),
            ),
        });
    }
    let wanted = save.clone();
    list.push(work_button(
        s,
        &format!("restore-{}", save.id),
        &icons::REFRESH,
        "Restore…",
        move |s| restore::ask(s, wanted.clone()),
    ));
    buttons(list)
}

pub fn card(s: &State, index: usize) -> El {
    let shown = &s.areas.launch.game.history;
    let end = work_button(s, "save-now", &icons::SAVE, "Save now", move |s| {
        restore::snapshot(s);
    });
    let mut card = card_of(s, end);
    if s.games.get(index).is_some_and(|g| s.run(g).is_some()) {
        card = card.child(note(
            "The game is running. Its saves are kept again when it closes, and nothing can be \
             restored until then.",
        ));
    }
    card.child(shown.view("Reading the save history…", |saves| {
        if saves.is_empty() {
            return note(
                "Nothing saved yet. Lapis keeps a copy each time you finish playing, or when \
                 you press Save now.",
            );
        }
        let now = Utc::now();
        let list = col().w_full().gap(8.0);
        saves
            .iter()
            .fold(list, |list, save| list.child(line(s, save, now)))
    }))
}

fn card_of(s: &State, end: El) -> El {
    let count = s.areas.launch.game.history.ready().map_or(0, Vec::len);
    let title = match count {
        0 => "Save history".to_string(),
        n => format!("Save history ({n})"),
    };
    super::shared::card(&icons::CLOCK, &title, end)
}
