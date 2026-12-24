//! The trailers of the list being edited, and the form that adds one.

use lapis_domain::GameEntity;
use rune::{El, SurfaceFit, col, row, spacer, text};

use super::{Clip, List, heading, lists, open_game, pictures, show_lists, small};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const NAME: &str = "edit.clip.name";
const POSTER: &str = "edit.clip.poster";
const MP4: &str = "edit.clip.mp4";
const WEBM: &str = "edit.clip.webm";
const HLS: &str = "edit.clip.hls";

fn edit_clips(s: &mut State, change: impl FnOnce(&mut Vec<Clip>)) {
    let Some(entity) = open_game(s).and_then(|g| s.entity(g)) else {
        return;
    };
    let now = s.areas.edit.media.clips.shown(entity);
    s.areas.edit.media.clips.edit(now, change);
}

fn add(s: &mut State) {
    let text = |key| s.form.get(key);
    match lists::clip(text(NAME), text(POSTER), text(MP4), text(WEBM), text(HLS)) {
        Ok(clip) => {
            pictures::want(s, clip.shown.clone());
            edit_clips(s, |list| list.push(clip));
            s.form.forget("edit.clip.");
            s.areas.edit.media.problem = None;
        }
        Err(why) => s.areas.edit.media.problem = Some(why),
    }
}

fn line(s: &State, at: usize, clip: &Clip, last: bool) -> El {
    let input = &clip.input;
    let streams: Vec<&str> = [
        (input.hls.is_some(), "HLS"),
        (input.mp4.is_some(), "MP4"),
        (input.webm.is_some(), "WebM"),
    ]
    .into_iter()
    .filter_map(|(has, name)| has.then_some(name))
    .collect();
    let name = input.name.clone().unwrap_or(format!("Trailer {}", at + 1));
    let mut item = row()
        .key(format!("clip-{at}"))
        .w_full()
        .padding(10.0)
        .gap(14.0)
        .radius(11.0)
        .center_y()
        .fill(veil(0.025))
        .child(pictures::show(
            s,
            clip.shown.as_deref(),
            112.0,
            63.0,
            SurfaceFit::Fill,
        ))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(6.0)
                .child(text(name).font(STRONG).color(ink()).truncate())
                .child(text(streams.join("  ·  ")).font(LABEL).color(muted())),
        );
    if at > 0 {
        item = item.child(
            small(format!("clip-up-{at}"), &icons::UP, "Move up")
                .on_press(move |s: &mut State| edit_clips(s, |l| lists::shift(l, at, false))),
        );
    }
    if !last {
        item = item.child(
            small(format!("clip-down-{at}"), &icons::DOWN, "Move down")
                .on_press(move |s: &mut State| edit_clips(s, |l| lists::shift(l, at, true))),
        );
    }
    item.child(
        small(
            format!("clip-remove-{at}"),
            &icons::TRASH,
            "Remove this trailer",
        )
        .on_press(move |s: &mut State| {
            edit_clips(s, |list| {
                list.remove(at);
            });
        }),
    )
}

fn form(s: &State, room: f32) -> El {
    let half = ((room - 40.0 - 14.0) / 2.0).floor();
    let pair = |a: El, b: El| row().w_full().gap(14.0).child(a.w(half)).child(b.w(half));
    col()
        .w_full()
        .gap(14.0)
        .child(pair(
            labelled("Name", "", field(s, NAME, "Launch trailer")),
            labelled(
                "Poster",
                "",
                field(s, POSTER, "A file, or https://… (optional)"),
            ),
        ))
        .child(pair(
            labelled(
                "HLS address",
                "Plays here.",
                field(s, HLS, "https://….m3u8"),
            ),
            labelled("MP4 address", "Plays here.", field(s, MP4, "https://….mp4")),
        ))
        .child(pair(
            labelled(
                "WebM address",
                "Opens in your browser.",
                field(s, WEBM, "https://….webm"),
            ),
            col(),
        ))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(button("clip-add", &icons::ADD, "Add this trailer").on_press(add))
                .child(spacer()),
        )
}

pub fn view(s: &State, entity: &GameEntity, room: f32) -> El {
    let store = &s.areas.edit.media;
    let list = store.clips.shown(entity);
    let count = list.len();
    let own = entity.user.trailers.is_some();
    let mut card = crate::views::widgets::panel()
        .w_full()
        .padding(20.0)
        .gap(12.0)
        .child(heading(
            format!("Trailers ({count})"),
            &store.clips,
            own,
            |s| {
                s.areas.edit.media.clips = List::Store;
                show_lists(s);
            },
        ));
    if count == 0 {
        card = card.child(note("No trailers yet."));
    }
    for (i, clip) in list.iter().enumerate() {
        card = card.child(line(s, i, clip, i + 1 == count));
    }
    let open = s.form.unfolded.contains("edit.clip-form");
    let fold = button(
        "clip-form",
        if open { &icons::UP } else { &icons::ADD },
        if open {
            "Hide the form"
        } else {
            "Add a trailer…"
        },
    )
    .on_press(|s: &mut State| s.form.fold("edit.clip-form"));
    card = card.child(row().child(fold));
    if open {
        card = card.child(form(s, room));
    }
    if let Some(problem) = &store.problem {
        card = card.child(text(problem.clone()).font(BODY).color(red()).wrap());
    }
    card
}
