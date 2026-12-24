//! The Folder & store link part: where the files are, their size, and merged records.

use lapis_domain::GameEntity;
use lapis_engine::InstallOrigin;
use rune::{El, FileDialogOptions, Tx, col, row, text};

use super::{change, keep, moment, relink, size};
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;
use crate::views::controls::*;

const FOLDER: &str = "edit.folder";

pub fn enter(s: &mut State, game: usize) {
    let Some(entity) = s.entity(game) else { return };
    let folder = entity.install_dir.as_ref().map(|p| p.display().to_string());
    if s.form.field(FOLDER).is_none() {
        s.form.set(FOLDER, folder.unwrap_or_default());
    }
    relink::enter(s, game);
}

fn browse(tx: &mut Tx, now: Option<std::path::PathBuf>) {
    let mut options = FileDialogOptions::new();
    options.title = "Choose the folder the game is in".into();
    options.directory = now;
    tx.open_folder(options, |s: &mut State, picked, _| match picked {
        Ok(Some(folder)) => s.form.set(FOLDER, folder.display().to_string()),
        Ok(None) => {}
        Err(error) => s.toast_bad("The folder could not be chosen", error.to_string()),
    });
}

pub(super) fn set_folder(s: &mut State, game: usize, folder: Option<String>) {
    let cleared = folder.is_none();
    change(
        s,
        game,
        "folder",
        |b, id| async move { b.set_install_dir(id, folder.map(Into::into)).await },
        move |s, open, answer| match answer {
            Ok(saved) => {
                let folder = saved.install_dir.as_ref().map(|p| p.display().to_string());
                if open.is_some() {
                    s.form.set(FOLDER, folder.clone().unwrap_or_default());
                }
                keep(s, saved);
                if cleared {
                    s.toast(
                        "The folder is no longer linked",
                        "Its files were not touched.",
                    );
                } else {
                    s.toast("Folder saved", folder.unwrap_or_default());
                }
            }
            Err(why) => s.toast_bad("The folder was not changed", why),
        },
    );
}

fn recount(s: &mut State, game: usize) {
    change(
        s,
        game,
        "size",
        |b, id| async move { b.recalculate_install_size(id).await },
        |s, _, answer| match answer {
            Ok(bytes) => s.toast("Size counted again", size(bytes)),
            Err(why) => s.toast_bad("The size could not be counted", why),
        },
    );
}

fn open_media(s: &mut State, game: usize) {
    change(
        s,
        game,
        "media-folder",
        |b, id| async move { b.open_media_folder(id).await },
        |s, _, answer| {
            if let Err(why) = answer {
                s.toast_bad("The media folder could not be opened", why);
            }
        },
    );
}

fn folder(s: &State, game: usize, entity: &GameEntity) -> El {
    let busy = s.areas.edit.is_busy("folder", &s.areas.edit.game);
    let counting = s.areas.edit.is_busy("size", &s.areas.edit.game);
    let now = entity.install_dir.clone();
    let shown = now
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let typed = s.form.get(FOLDER).trim();
    let near = now.clone();
    let line = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(field(s, FOLDER, "The game's folder").grow(1.0).shrink())
        .child(
            button("folder-browse", &icons::FOLDER, "Browse…")
                .h(38.0)
                .on_press(move |_: &mut State, tx: &mut Tx| browse(tx, near.clone())),
        );
    let mut save = primary(
        "folder-save",
        if busy {
            "Checking the folder…"
        } else {
            "Save folder"
        },
    );
    save = if busy || typed.is_empty() || typed == shown {
        save.disabled(true).opacity(0.45)
    } else {
        save.on_press(move |s: &mut State| {
            let folder = s
                .form
                .filled(FOLDER)
                .map(|f| f.trim_matches('"').to_string());
            if folder.is_some() {
                set_folder(s, game, folder);
            }
        })
    };
    let mut buttons = row().w_full().gap(10.0).flex_wrap().child(save);
    if let Some(dir) = now {
        let words = format!(
            "Lapis forgets that the game is in {}, and shows it as not installed. The files stay \
             where they are.",
            dir.display()
        );
        buttons = buttons
            .child(
                button("folder-open", &icons::EXTERNAL, "Open folder")
                    .h(38.0)
                    .on_press(move |_: &mut State| system::open_folder(&dir)),
            )
            .child(
                button(
                    "folder-count",
                    &icons::DRIVE,
                    if counting {
                        "Counting…"
                    } else {
                        "Count its size again"
                    },
                )
                .h(38.0)
                .disabled(counting)
                .on_press(move |s: &mut State| recount(s, game)),
            )
            .child(
                button("folder-clear", &icons::CLOSE, "Unlink folder")
                    .h(38.0)
                    .on_press(move |s: &mut State| {
                        s.confirm(
                            "Unlink the folder?",
                            words.clone(),
                            "Unlink",
                            false,
                            move |s| {
                                set_folder(s, game, None);
                            },
                        );
                    }),
            );
    }
    buttons = buttons.child(
        button("media-folder", &icons::FILM, "Open media folder")
            .h(38.0)
            .on_press(move |s: &mut State| open_media(s, game)),
    );
    let origin = match (entity.install_dir.is_some(), entity.install_origin) {
        (false, _) => "Not on this computer",
        (true, InstallOrigin::Transfer) => "Installed by Lapis",
        (true, InstallOrigin::Adopted) => "Added by you",
    };
    let bytes = entity
        .install_size_bytes
        .map_or("Not counted yet".into(), size);
    section("Folder")
        .gap(14.0)
        .child(note(
            "Point Lapis at the folder the game is in. Changing it never moves or deletes a file.",
        ))
        .child(line)
        .child(buttons)
        .child(fact("Where it came from", origin))
        .child(fact("Size", bytes))
}

fn split(s: &mut State, game: usize, alias: uuid::Uuid) {
    change(
        s,
        game,
        "split",
        move |b, _| async move { b.split_alias(alias).await },
        |s, _, answer| match answer {
            Ok(apart) => {
                s.toast(format!("{} is on its own again", apart.title), "");
                s.reload_library();
            }
            Err(why) => s.toast_bad("The games were not split", why),
        },
    );
}

/// Records that syncing merged into this one.
fn merged(entity: &GameEntity, game: usize) -> El {
    let mut card = section("Merged records").gap(10.0).child(note(
        "Another device had this game under a record of its own, and syncing made them one. If \
         they are different games, split them.",
    ));
    for alias in entity.aliases.clone() {
        card = card.child(
            setting(
                &format!("Record {}", &alias.to_string()[..8]),
                "",
                button(&format!("split-{alias}"), &icons::COPY, "Split off…").on_press(
                    move |s: &mut State| {
                        s.confirm(
                            "Split these games?",
                            "The merged record becomes a game of its own again, on every device \
                             you sync. The two are never merged again.",
                            "Split",
                            true,
                            move |s| split(s, game, alias),
                        );
                    },
                ),
            )
            .key(format!("alias-{alias}")),
        );
    }
    card
}

pub fn view(s: &State, game: usize, entity: &GameEntity, room: f32) -> El {
    let mut page = col()
        .w_full()
        .gap(20.0)
        .child(folder(s, game, entity))
        .child(relink::view(s, game, entity, room))
        .child(super::refresh::card(s, game, entity));
    if !entity.aliases.is_empty() {
        page = page.child(merged(entity, game));
    }
    let fetched = entity.metadata.fetched_on.map(moment);
    page.child(
        text(format!(
            "Record {}  ·  details {}",
            entity.id,
            fetched.map_or("never fetched".into(), |at| format!("fetched {at}")),
        ))
        .font(LABEL)
        .color(muted()),
    )
}
