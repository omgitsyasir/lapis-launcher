//! The Saves page: every game's saves, the room they take and what waits for a yes.

use std::collections::BTreeMap;

use chrono::Utc;
use lapis_domain::SaveLineageEntry;
use lapis_engine::{EngineError, PendingActionDto, StorageUsage};
use lapis_launcher_core::Backend;
use rune::{El, ScrollSpec, col, icon, row, spacer, text};
use uuid::Uuid;

use super::history::{Save, badges, detail, from_entry};
use super::{load as ask, pending, shared::*, tree};
use crate::areas::Section;
use crate::icons;
use crate::state::{Page as Shown, State, Tab};
use crate::theme::*;
use crate::views::controls::{button, note};
use crate::views::widgets::panel;

const PAD: f32 = 28.0;
/// How many saves are counted for one game, and how many of them are listed.
const COUNTED: u32 = 100;
const LISTED: usize = 4;

#[derive(Debug)]
pub struct Group {
    pub id: Uuid,
    pub title: String,
    pub count: usize,
    pub bytes: u64,
    pub conflict: bool,
    pub newest: Vec<Save>,
}

pub struct Overview {
    groups: Vec<Group>,
    storage: Option<StorageUsage>,
    pending: Vec<(Uuid, String, Vec<PendingActionDto>)>,
    remotes: bool,
}

#[derive(Default)]
pub struct Page {
    overview: Loaded<Overview>,
    /// The files of the games that are folded out.
    trees: BTreeMap<Uuid, Loaded<tree::Tree>>,
}

impl Page {
    /// The files may have changed as well, so they are looked for again when asked.
    pub fn take(&mut self, answer: Loaded<Overview>) {
        self.overview = answer;
        self.trees.clear();
    }
}

/// Games with a conflict first, then by name. The newest saves of each come first.
pub fn group(entries: Vec<SaveLineageEntry>, title: impl Fn(Uuid) -> String) -> Vec<Group> {
    let mut games: BTreeMap<Uuid, Vec<SaveLineageEntry>> = BTreeMap::new();
    for entry in entries {
        games.entry(entry.game_id).or_default().push(entry);
    }
    let mut groups: Vec<Group> = games
        .into_iter()
        .map(|(id, mut saves)| {
            saves.sort_by_key(|s| std::cmp::Reverse(s.saved_at));
            Group {
                id,
                title: title(id),
                count: saves.len(),
                bytes: saves.iter().filter_map(|s| s.size_bytes).sum(),
                conflict: saves.iter().any(|s| s.conflict),
                newest: saves.into_iter().take(LISTED).map(from_entry).collect(),
            }
        })
        .collect();
    groups.sort_by_cached_key(|g| (!g.conflict, g.title.to_lowercase()));
    groups
}

pub async fn load(backend: Backend) -> Result<Overview, EngineError> {
    let games = backend.list_games().await?;
    let saves = backend.list_saves(COUNTED).await?;
    let mut waiting = Vec::new();
    for game in &games {
        let items = backend.pending_actions(game.id).await?;
        if !items.is_empty() {
            waiting.push((game.id, game.title.clone(), items));
        }
    }
    let title = |id: Uuid| {
        let known = games.iter().find(|g| g.id == id);
        known.map_or_else(|| "A game no longer here".into(), |g| g.title.clone())
    };
    Ok(Overview {
        groups: group(saves, title),
        pending: waiting,
        // The page is useful without them, so a failure only leaves them out.
        storage: backend.storage_usage(false).await.ok(),
        remotes: backend.remotes().await.is_ok_and(|r| !r.is_empty()),
    })
}

fn sync(s: &mut State) {
    act(
        s,
        "saves-sync",
        "The sync did not finish",
        |b| async move { b.sync_now(None).await.map(|_| ()) },
        |s, ()| {
            s.toast("Synced", "Saves are the same on every linked device.");
            ask::enter_saves(s);
        },
    );
}

fn files_key(id: Uuid) -> String {
    format!("launch.files.{id}")
}

/// Looks for the files of one game only, and only once they are to be shown.
fn fold(s: &mut State, id: Uuid) {
    let key = files_key(id);
    s.form.fold(&key);
    if !s.form.unfolded.contains(&key) {
        return;
    }
    s.areas.launch.saves.trees.insert(id, Loaded::Waiting);
    s.ask(
        move |b| tree::load(b, id),
        move |s, answer| {
            s.areas.launch.saves.trees.insert(id, answer.into());
        },
    );
}

fn open_game(s: &mut State, id: Uuid) {
    let record = id.to_string();
    let index = s.games.iter().position(|g| g.record() == record);
    match index {
        Some(index) => {
            s.open(index, "none");
            s.show_tab(index, Tab::Saves);
        }
        None => s.toast_bad(
            "This game is not in your library",
            "Its saves are still kept. Add the game again to reach them.",
        ),
    }
}

fn group_card(s: &State, group: &Group) -> El {
    let id = group.id;
    let open = s.form.unfolded.contains(&files_key(id));
    let mut marks = Vec::new();
    if group.conflict {
        marks.push(badge("Conflict", red()));
    }
    let known = format!("{}  ·  {}", count(group.count, "save"), size(group.bytes));
    let head = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(4.0)
                .child(heading(&group.title, marks))
                .child(text(known).font(LABEL).color(muted())),
        )
        .child(
            button(
                &format!("files-{id}"),
                &icons::FOLDER,
                if open { "Hide files" } else { "Show files" },
            )
            .on_press(move |s: &mut State| fold(s, id)),
        )
        .child(
            button(&format!("history-{id}"), &icons::CLOCK, "History")
                .label(format!("Save history of {}", group.title))
                .on_press(move |s: &mut State| open_game(s, id)),
        );
    let mut card = panel().w_full().padding(18.0).gap(10.0).child(head);
    let now = Utc::now();
    for save in &group.newest {
        card = card.child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(icon(&icons::SAVE, 13.0).color(muted()))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .child(heading(&save.title, badges(save))),
                )
                .child(text(detail(save, now)).font(LABEL).color(muted())),
        );
    }
    let more = group.count.saturating_sub(group.newest.len());
    if more > 0 {
        card = card.child(note(format!("and {more} older")));
    }
    if open {
        let files = s.areas.launch.saves.trees.get(&id);
        card = card.child(files.map_or_else(col, |files| {
            files.view("Looking for save files…", |files| {
                col()
                    .w_full()
                    .gap(10.0)
                    .child(tree::view(files))
                    .child(tree::open_buttons(&id.to_string(), files))
            })
        }));
    }
    card
}

fn number(name: &str, value: String) -> El {
    panel()
        .grow(1.0)
        .padding(18.0)
        .gap(6.0)
        .child(text(value).font(HEADING).color(ink()))
        .child(text(name.to_string()).font(LABEL).color(muted()))
}

fn numbers(overview: &Overview) -> El {
    let saves = overview.groups.iter().map(|g| g.count).sum::<usize>();
    let mut row = row()
        .w_full()
        .gap(12.0)
        .child(number(
            "Games with saves",
            overview.groups.len().to_string(),
        ))
        .child(number("Saves kept", saves.to_string()));
    if let Some(storage) = &overview.storage {
        let room = storage.categories.snapshots;
        row = row.child(number("Room the history takes", size(room.bytes)));
    }
    row
}

fn body(s: &State, overview: &Overview) -> El {
    let mut body = col().w_full().gap(16.0).child(numbers(overview));
    if overview.groups.iter().any(|g| g.conflict) {
        body = body.child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(col().grow(1.0).shrink().child(warning(
                    amber(),
                    "Some saves were changed on two devices. Choose which one to go on with.",
                )))
                .child(
                    button("saves-conflicts", &icons::CLOUD_ALERT, "Choose")
                        .h(42.0)
                        .on_press(|s: &mut State| {
                            s.section = Section::Sync;
                            s.visit(Shown::Settings);
                        }),
                ),
        );
    }
    for (id, title, items) in &overview.pending {
        let title = format!("New ways to start {title}");
        body = body.child(
            card(&icons::DEVICE, &title, col())
                .child(note(
                    "Another device added these. They start programs on this PC, so they wait \
                     until you accept them.",
                ))
                .child(pending::list(s, *id, items)),
        );
    }
    if overview.groups.is_empty() {
        return body.child(
            panel().w_full().padding(28.0).gap(8.0).child(
                text("No saves yet")
                    .font(HEADING)
                    .color(ink()),
            )
            .child(note(
                "Lapis keeps a copy of a game's saves each time you finish playing. You can also \
                 press Save now in a game's Saves tab.",
            )),
        );
    }
    let groups = overview.groups.iter();
    groups.fold(body, |body, group| body.child(group_card(s, group)))
}

pub fn view(s: &State, _: f32) -> El {
    let page = &s.areas.launch.saves;
    let mut head = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(text("Saves").font(TITLE).color(ink()))
        .child(spacer());
    if page.overview.ready().is_some_and(|o| o.remotes) {
        let button = work_button(s, "saves-sync", &icons::CLOUD_SYNC, "Sync now", sync);
        head = head.child(button);
    }
    head = head.child(
        button("saves-refresh", &icons::REFRESH, "Refresh")
            .on_press(|s: &mut State| ask::enter_saves(s)),
    );
    let shown = match (&s.live.closed, &s.live.engine) {
        (Some(why), _) => warning(amber(), why),
        (None, None) => note("Saves show here once your library is open."),
        _ => page
            .overview
            .view("Reading the saves of every game…", |o| body(s, o)),
    };
    col().w_full().h_full().scroll(ScrollSpec::default()).child(
        col()
            .w_full()
            .padding(PAD)
            .gap(18.0)
            .child(head)
            .child(shown),
    )
}

/// The title of the first game listed, and whether it has a conflict.
#[cfg(test)]
pub fn first(s: &State) -> Option<(String, bool)> {
    let first = s.areas.launch.saves.overview.ready()?.groups.first()?;
    Some((first.title.clone(), first.conflict))
}
