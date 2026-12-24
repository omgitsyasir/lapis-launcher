//! The Extensions page.

use rune::{El, col, row, text};

use super::{Item, Part, actions, card, dev_view, enter, install, registry_view};
use crate::areas::get::{act, empty, page, trouble};
use crate::extensions::data_dir;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;
use crate::views::widgets::{arrive, tab_chip};

const GAP: f32 = 14.0;
const CARD_W: f32 = 400.0;

fn parts(now: Part) -> El {
    let mut line = row().gap(8.0);
    for (part, key, glyph, name) in [
        (
            Part::Installed,
            "part-installed",
            &icons::EXTENSIONS,
            "Installed",
        ),
        (
            Part::Capabilities,
            "part-registry",
            &icons::GRID,
            "What they provide",
        ),
        (
            Part::Developer,
            "part-developer",
            &icons::TERMINAL,
            "Developer",
        ),
    ] {
        line = line.child(
            tab_chip(key, glyph, name, part == now)
                .on_press(move |s: &mut State| s.areas.get.ext.part = part),
        );
    }
    line
}

fn tools(s: &State) -> El {
    let store = &s.areas.get.ext;
    let newer = store.outdated().len();
    let mut line = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .child(
            button("install-zip", &icons::PACKAGE, "Install a .zip…")
                .on_press(|s: &mut State, tx: &mut rune::Tx| install::browse_zip(s, tx)),
        )
        .child(
            button("install-folder", &icons::FOLDER, "Install a folder…")
                .on_press(|s: &mut State, tx: &mut rune::Tx| install::browse_folder(s, tx)),
        )
        .child(
            button("install-repo", &icons::DOWNLOAD, "Install from GitHub…")
                .on_press(|s: &mut State| install::ask_repo(s)),
        )
        .child(act(
            button(
                "check-updates",
                &icons::REFRESH,
                if store.checking {
                    "Checking…"
                } else {
                    "Check for updates"
                },
            ),
            !store.checking,
            actions::check,
        ));
    if newer > 0 {
        line = line.child(
            button("update-all", &icons::UP, &format!("Update all ({newer})"))
                .on_press(|s: &mut State| actions::update_all(s)),
        );
    }
    line.child(act(
        button(
            "reload-extensions",
            &icons::REFRESH,
            if store.reloading {
                "Reloading…"
            } else {
                "Reload"
            },
        ),
        !store.reloading,
        actions::reload,
    ))
}

fn grid(s: &State, items: &[&Item], room: f32, live: bool) -> El {
    let columns = (((room + GAP) / (CARD_W + GAP)) as usize).max(1);
    let each = (room - GAP * (columns - 1) as f32) / columns as f32;
    let mut grid = col().w_full().gap(GAP);
    // Rows of their own, so that the cards of one are equally tall.
    for (at, some) in items.chunks(columns).enumerate() {
        let mut line = row().w_full().gap(GAP);
        for (place, item) in some.iter().enumerate() {
            let card = card::view(s, item, each, live);
            line = line.child(arrive(card, at * columns + place));
        }
        grid = grid.child(line);
    }
    grid
}

fn installed(s: &State, room: f32, live: bool) -> El {
    let store = &s.areas.get.ext;
    let mut body = col().w_full().gap(16.0);
    if live {
        body = body.child(tools(s));
    }
    for (folder, why) in &store.broken {
        body = body.child(trouble(format!("{why} ({folder})")));
    }
    let (ours, added): (Vec<&Item>, Vec<&Item>) = store.items.iter().partition(|i| i.bundled());
    if store.items.is_empty() && store.loaded {
        body = body.child(empty(
            "No extensions",
            "Extensions bring artwork, cloud sync and more. Install one from a .zip, a folder \
             or GitHub, or drop it onto this page.",
        ));
    }
    let both = !ours.is_empty() && !added.is_empty();
    for (name, items) in [("Come with Lapis", ours), ("Added by you", added)] {
        if items.is_empty() {
            continue;
        }
        if both {
            body = body.child(text(name).font(STRONG).color(muted()));
        }
        body = body.child(grid(s, &items, room, live));
    }
    body
}

pub fn view(s: &State, width: f32) -> El {
    let store = &s.areas.get.ext;
    let room = width - crate::areas::get::PAD * 2.0;
    let live = s.live.engine.is_some() && s.live.closed.is_none() && store.error.is_none();
    let folder = button("extensions-folder", &icons::FOLDER, "Open folder")
        .label("Open the extensions folder")
        .on_press(|_: &mut State| {
            if let Some(dir) = data_dir() {
                crate::system::open_folder(&dir.join("extensions"));
            }
        });
    let mut body = col().w_full().gap(16.0);
    if let Some(why) = store.error.as_ref().or(s.live.closed.as_ref()) {
        body = body
            .child(trouble(format!(
                "Extensions can be seen but not changed. {why}"
            )))
            .child(
                row().child(
                    button("extensions-again", &icons::REFRESH, "Try again")
                        .on_press(|s: &mut State| enter(s)),
                ),
            );
    }
    body = body.child(parts(store.part));
    body = body.child(match store.part {
        Part::Installed => installed(s, room, live),
        Part::Capabilities => registry_view::view(s),
        Part::Developer => dev_view::view(s, room),
    });
    page("extensions", "Extensions", folder, body)
}
