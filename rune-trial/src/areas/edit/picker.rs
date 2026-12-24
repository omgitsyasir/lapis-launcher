//! The dialog that chooses a picture: from the store's, a file, or a web address.

use lapis_domain::GameEntity;
use rune::{El, FileDialogOptions, ScrollSpec, SurfaceFit, Tx, col, el, row, spacer, text};

use super::artwork::{self, Slot};
use super::pictures;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const KEY: &str = "edit.picker";
const WIDTH: f32 = 720.0;
/// What the launcher can decode.
pub const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp"];

#[derive(Default)]
pub struct Store {
    slot: Slot,
    /// The store's pictures, those meant for the slot first.
    offered: Vec<String>,
    pub problem: Option<String>,
}

/// Each of the store's pictures once, the slot's own kind first.
fn offered(entity: &GameEntity, slot: Slot) -> Vec<String> {
    let mut images: Vec<_> = entity.artwork.images.iter().collect();
    images.sort_by_key(|i| (i.kind != slot.kind(), i.sort_order));
    let mut found = Vec::new();
    for source in images.into_iter().filter_map(pictures::source) {
        if !found.contains(&source) {
            found.push(source);
        }
    }
    found
}

pub fn open(s: &mut State, game: usize, slot: Slot) {
    let Some(entity) = s.entity(game) else { return };
    let offered = offered(entity, slot);
    s.areas.edit.picker = Store {
        slot,
        offered: offered.clone(),
        problem: None,
    };
    s.form.set(KEY, "");
    pictures::want(s, offered);
    s.show(view);
}

pub fn options(title: &str) -> FileDialogOptions {
    let mut options = FileDialogOptions::new().filter("Pictures", PICTURES);
    options.title = title.into();
    options
}

fn browse(tx: &mut Tx) {
    tx.open_file(
        options("Choose a picture"),
        |s: &mut State, picked, _| match picked {
            Ok(Some(path)) => s.form.set(KEY, path.display().to_string()),
            Ok(None) => {}
            Err(error) => s.areas.edit.picker.problem = Some(error.to_string()),
        },
    );
}

fn choose(s: &mut State, source: String) {
    s.form.set(KEY, source);
    s.areas.edit.picker.problem = None;
}

fn save(s: &mut State) {
    let store = &s.areas.edit.picker;
    let slot = store.slot;
    let Some(source) = s.form.filled(KEY) else {
        s.areas.edit.picker.problem = Some("Choose a picture first.".into());
        return;
    };
    let Some(game) = super::open_game(s) else {
        return;
    };
    s.areas.edit.picker.problem = None;
    artwork::set(s, game, slot, Some(source));
}

fn grid(s: &State) -> El {
    let now = s.form.get(KEY);
    let mut tiles = row().w_full().gap(12.0).flex_wrap();
    for (i, source) in s.areas.edit.picker.offered.iter().enumerate() {
        let on = now == source;
        let at = source.clone();
        tiles = tiles.child(
            pictures::show(s, Some(source), 154.0, 96.0, SurfaceFit::Fit)
                .key(format!("offer-{i}"))
                .role("button")
                .label(format!("Picture {} from the store", i + 1))
                .focusable(true)
                .border(if on { 2.0 } else { 1.0 }, if on { blue() } else { edge() })
                .hover(veil(0.05))
                .on_press(move |s: &mut State| choose(s, at.clone())),
        );
    }
    tiles
}

fn view(s: &State) -> El {
    let store = &s.areas.edit.picker;
    let busy = s.areas.edit.is_busy("artwork", &s.areas.edit.game);
    let mut body = col().w_full().gap(16.0);
    body = if store.offered.is_empty() {
        body.child(note("The store sent no pictures for this game."))
    } else {
        body.child(text("From the store").font(STRONG).color(ink()))
            .child(
                el().w_full()
                    .h(if store.offered.len() > 4 {
                        212.0
                    } else {
                        100.0
                    })
                    .scroll(ScrollSpec::default())
                    .child(grid(s)),
            )
    };
    let from = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            field_enter(s, KEY, "A file, or https://…", |s, _| save(s))
                .grow(1.0)
                .shrink(),
        )
        .child(
            button("picker-browse", &icons::FOLDER, "Browse…")
                .h(38.0)
                .on_press(|_: &mut State, tx: &mut Tx| browse(tx)),
        );
    body = body
        .child(labelled(
            "Your own picture",
            "PNG, JPEG or WebP. You can also drop a file on this window. A file is copied into \
             your library, so the original can move.",
            from,
        ))
        .on_drop_files(|s: &mut State, files, _| {
            if let Some(file) = files.first() {
                choose(s, file.display().to_string());
            }
        });
    if let Some(problem) = &store.problem {
        body = body.child(text(problem.clone()).font(BODY).color(red()).wrap());
    }
    let mut use_it = primary(
        "picker-save",
        if busy {
            "Saving…"
        } else {
            "Use this picture"
        },
    );
    use_it = if busy || s.form.get(KEY).trim().is_empty() {
        use_it.disabled(true).opacity(0.45)
    } else {
        use_it.on_press(|s: &mut State| save(s))
    };
    let buttons = row()
        .gap(10.0)
        .child(spacer())
        .child(
            button("picker-close", &icons::BACK, "Not now")
                .h(38.0)
                .on_press(|s: &mut State| s.close_dialog()),
        )
        .child(use_it);
    dialog_card(
        &format!("Choose the {}", store.slot.name().to_lowercase()),
        WIDTH,
        body,
        buttons,
    )
}
