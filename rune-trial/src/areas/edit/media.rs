//! The Screenshots & trailers part: add, remove and reorder, or follow the store.

mod save;
mod trailers;

use lapis_domain::GameEntity;
use rune::{El, Icon, SurfaceFit, Tx, col, row, spacer, text};

use super::lists::{self, Clip, List, Shot};
use super::{open_game, picker, pictures};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;
use crate::views::widgets::outline;

const URL: &str = "edit.shot";

#[derive(Default)]
pub struct Store {
    shots: List<Shot>,
    clips: List<Clip>,
    problem: Option<String>,
}

pub fn enter(s: &mut State, game: usize) {
    let Some(entity) = s.entity(game) else { return };
    let store = &s.areas.edit.media;
    let shots = store
        .shots
        .shown(entity)
        .into_iter()
        .filter_map(|s| s.shown);
    let clips = store
        .clips
        .shown(entity)
        .into_iter()
        .filter_map(|c| c.shown);
    let shown: Vec<String> = shots.chain(clips).collect();
    pictures::want(s, shown);
}

/// Asks for the previews of the open game's lists.
fn show_lists(s: &mut State) {
    if let Some(game) = open_game(s) {
        enter(s, game);
    }
}

/// The screenshots being edited, taken over from the game on the first change.
fn edit_shots(s: &mut State, change: impl FnOnce(&mut Vec<Shot>)) {
    let Some(entity) = open_game(s).and_then(|g| s.entity(g)) else {
        return;
    };
    let now = s.areas.edit.media.shots.shown(entity);
    s.areas.edit.media.shots.edit(now, change);
}

fn add_shots(s: &mut State, sources: Vec<String>) {
    let sources: Vec<String> = sources
        .into_iter()
        .filter(|p| !p.trim().is_empty())
        .collect();
    pictures::want(s, sources.clone());
    edit_shots(s, |list| {
        list.extend(sources.into_iter().map(|source| Shot {
            input: lapis_engine::ScreenshotInput {
                full: super::artwork::input(&source),
                thumb: None,
            },
            shown: Some(source),
        }));
    });
}

fn browse(tx: &mut Tx) {
    let options = picker::options("Choose screenshots");
    tx.open_files(options, |s: &mut State, picked, _| match picked {
        Ok(Some(files)) => add_shots(s, files.iter().map(|f| f.display().to_string()).collect()),
        Ok(None) => {}
        Err(error) => s.areas.edit.media.problem = Some(error.to_string()),
    });
}

fn add_typed(s: &mut State) {
    if let Some(source) = s.form.filled(URL) {
        add_shots(s, vec![source.trim_matches('"').to_string()]);
        s.form.set(URL, "");
    }
}

/// A small button without a word on it.
fn small(key: String, glyph: &'static Icon, label: &str) -> El {
    outline(&key, glyph, "", ink())
        .label(label.to_string())
        .h(30.0)
        .px(8.0)
}

fn shot(s: &State, at: usize, shot: &Shot, last: bool, width: f32) -> El {
    let place = at + 1;
    let mut buttons = row().w_full().gap(6.0).center_y();
    if at > 0 {
        buttons = buttons.child(
            small(format!("shot-earlier-{at}"), &icons::BACK, "Move earlier")
                .on_press(move |s: &mut State| edit_shots(s, |l| lists::shift(l, at, false))),
        );
    }
    if !last {
        buttons = buttons.child(
            small(format!("shot-later-{at}"), &icons::FORWARD, "Move later")
                .on_press(move |s: &mut State| edit_shots(s, |l| lists::shift(l, at, true))),
        );
    }
    buttons = buttons
        .child(spacer())
        .child(text(format!("{place}")).font(LABEL).color(muted()))
        .child(
            small(
                format!("shot-remove-{at}"),
                &icons::TRASH,
                "Remove this screenshot",
            )
            .on_press(move |s: &mut State| {
                edit_shots(s, |list| {
                    list.remove(at);
                });
            }),
        );
    col()
        .key(format!("shot-row-{at}"))
        .w(width)
        .gap(8.0)
        .child(pictures::show(
            s,
            shot.shown.as_deref(),
            width,
            width * 0.5625,
            SurfaceFit::Fill,
        ))
        .child(buttons)
}

/// Whose list it is, and the way back to the store's.
fn heading<T: Clone>(
    title: String,
    list: &List<T>,
    own_now: bool,
    reset: impl Fn(&mut State) + 'static,
) -> El {
    let own = matches!(list, List::Own(_)) || (own_now && !list.touched());
    let mut head = row()
        .w_full()
        .h(36.0)
        .gap(12.0)
        .center_y()
        .child(text(title.clone()).font(HEADING).color(ink()))
        .child(
            text(if own {
                "Your own list"
            } else {
                "From the store"
            })
            .font(LABEL)
            .color(if own { blue() } else { muted() }),
        );
    if own {
        head = head.child(spacer()).child(
            button(
                &format!("{title}-reset"),
                &icons::REFRESH,
                "Use the store's",
            )
            .on_press(move |s: &mut State| reset(s)),
        );
    }
    head
}

fn shots(s: &State, entity: &GameEntity, room: f32) -> El {
    let store = &s.areas.edit.media;
    let list = store.shots.shown(entity);
    let inner = room - 40.0;
    let columns = ((inner + 14.0) / 224.0).floor().max(2.0);
    let width = ((inner - 14.0 * (columns - 1.0)) / columns).floor();
    let mut grid = row().w_full().gap(14.0).flex_wrap();
    let count = list.len();
    for (i, item) in list.iter().enumerate() {
        grid = grid.child(shot(s, i, item, i + 1 == count, width));
    }
    let own = entity.user.screenshots.is_some();
    let mut card = crate::views::widgets::panel()
        .w_full()
        .padding(20.0)
        .gap(16.0)
        .on_drop_files(|s: &mut State, files, _| {
            add_shots(s, files.iter().map(|f| f.display().to_string()).collect());
        })
        .child(heading(
            format!("Screenshots ({count})"),
            &store.shots,
            own,
            |s| {
                s.areas.edit.media.shots = List::Store;
                show_lists(s);
            },
        ));
    card = match count {
        0 => card.child(note(
            "No screenshots yet. Add some below, or drop files here.",
        )),
        _ => card.child(grid),
    };
    card.child(
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(
                button("shots-browse", &icons::ADD, "Add files…")
                    .h(38.0)
                    .on_press(|_: &mut State, tx: &mut Tx| browse(tx)),
            )
            .child(
                field_enter(s, URL, "Or a web address: https://…", |s, _| add_typed(s))
                    .grow(1.0)
                    .shrink(),
            )
            .child(
                button("shots-add", &icons::LINK, "Add address")
                    .h(38.0)
                    .on_press(add_typed),
            ),
    )
}

pub fn view(s: &State, game: usize, entity: &GameEntity, room: f32) -> El {
    col()
        .w_full()
        .gap(20.0)
        .child(shots(s, entity, room))
        .child(trailers::view(s, entity, room))
        .child(save::bar(s, game))
}
