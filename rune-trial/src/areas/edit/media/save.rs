//! Saving the edited lists.

use lapis_launcher_core::error::engine_error;
use rune::{El, row, spacer, text};

use super::super::artwork::refusal;
use super::super::{change, fresh, keep};
use super::{List, Store, enter, lists};
use crate::icons;
use crate::logic::user_details::{is_web_url, user_details_input};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;
use lapis_engine::MediaOverrideInput;

/// The new files in the lists: they are checked before anything is written.
fn files(store: &Store) -> Vec<String> {
    let mut inputs: Vec<&MediaOverrideInput> = Vec::new();
    if let List::Own(shots) = &store.shots {
        inputs.extend(shots.iter().map(|s| &s.input.full));
    }
    if let List::Own(clips) = &store.clips {
        inputs.extend(clips.iter().filter_map(|c| c.input.poster.as_ref()));
    }
    inputs
        .into_iter()
        .filter_map(|input| match input {
            MediaOverrideInput::File { source } => Some(source.display().to_string()),
            _ => None,
        })
        .filter(|source| !is_web_url(source))
        .collect()
}

/// Asks first when the save deletes copies of the player's own pictures.
fn ask(s: &mut State, game: usize) {
    let Some(entity) = s.entity(game) else { return };
    let store = &s.areas.edit.media;
    match lists::dropped(entity, &store.shots, &store.clips) {
        0 => save(s, game),
        count => {
            let files = if count == 1 { "copy" } else { "copies" };
            s.confirm(
                "Remove these pictures?",
                format!(
                    "Lapis deletes its own {files} of {count} of the pictures you added. This \
                     cannot be undone. The files you picked them from stay where they are."
                ),
                "Remove and save",
                true,
                move |s| save(s, game),
            );
        }
    }
}

pub fn save(s: &mut State, game: usize) {
    let store = &mut s.areas.edit.media;
    store.problem = None;
    let (shots, clips) = (store.shots.clone(), store.clips.clone());
    let files = files(store);
    change(
        s,
        game,
        "media",
        |b, id| async move {
            let check = move || files.iter().find_map(|file| refusal(file));
            if let Ok(Some(why)) = tokio::task::spawn_blocking(check).await {
                return Err(engine_error("media.unreadable", why));
            }
            let mut details = user_details_input(&fresh(&b, id).await?);
            lists::put(&mut details, &shots, &clips);
            b.set_user_details(id, details).await
        },
        |s, open, answer| match answer {
            Ok(saved) => {
                keep(s, saved);
                if let Some(game) = open {
                    s.areas.edit.media = Store::default();
                    enter(s, game);
                }
                s.toast("Screenshots and trailers saved", "");
                s.reload_library();
            }
            Err(why) => {
                s.toast_bad("The lists were not saved", why.clone());
                s.areas.edit.media.problem = open.map(|_| why);
            }
        },
    );
}

pub fn bar(s: &State, game: usize) -> El {
    let store = &s.areas.edit.media;
    let saving = s.areas.edit.is_busy("media", &s.areas.edit.game);
    let dirty = store.shots.touched() || store.clips.touched();
    let words = match (saving, dirty) {
        (true, _) => "Saving…",
        (_, true) => "You have changes that are not saved.",
        _ => "Everything is saved.",
    };
    let label = if saving { "Saving…" } else { "Save lists" };
    let mut save = primary("media-save", label);
    save = if saving || !dirty {
        save.disabled(true).opacity(0.45)
    } else {
        save.on_press(move |s: &mut State| ask(s, game))
    };
    let mut line = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text(words).font(BODY).color(muted()))
        .child(spacer());
    if dirty && !saving {
        line = line.child(
            button("media-discard", &icons::BACK, "Discard changes")
                .h(38.0)
                .on_press(|s: &mut State| s.areas.edit.media = Store::default()),
        );
    }
    line.child(save)
}
