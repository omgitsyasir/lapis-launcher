//! The Add page: the catalogue, or a folder on this computer.

use lapis_engine::LibraryCandidate;
use rune::{El, col, el, icon, row, spacer, text};

use super::add::{self, Adding, MATCH, Mode, TITLE as NAME};
use super::{act, add_done, add_probe, bytes, page, search_view, trouble};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;
use crate::views::widgets::{panel, tab_chip};

/// Wide forms are hard to read.
const FORM: f32 = 860.0;
const PROGRAMS: usize = 6;

pub fn view(s: &State, width: f32) -> El {
    let now = &s.areas.get.add;
    let room = width - super::PAD * 2.0;
    let tabs = row()
        .gap(8.0)
        .child(
            tab_chip(
                "add-catalogue",
                &icons::SEARCH,
                "Catalogue",
                now.mode == Mode::Catalogue,
            )
            .on_press(|s: &mut State| s.areas.get.add.mode = Mode::Catalogue),
        )
        .child(
            tab_chip(
                "add-folder",
                &icons::FOLDER,
                "On this computer",
                now.mode == Mode::Folder,
            )
            .on_press(|s: &mut State| add::by_folder(s)),
        );
    let body = match now.mode {
        Mode::Catalogue => search_view::view(s, room),
        Mode::Folder => col().w(room.min(FORM)).gap(14.0).child(folder(s, now)),
    };
    page("add", "Add a Game", tabs, body)
}

fn choosers() -> El {
    row()
        .gap(8.0)
        .child(
            button("add-browse", &icons::FOLDER, "Choose folder…")
                .on_press(|s: &mut State, tx: &mut rune::Tx| add::browse_folder(s, tx)),
        )
        .child(
            button("add-program", &icons::PLAY, "Choose program…")
                .on_press(|s: &mut State, tx: &mut rune::Tx| add::browse_program(s, tx)),
        )
}

fn folder(s: &State, now: &Adding) -> El {
    if let Some(report) = &now.report {
        return add_done::done(s, now, report);
    }
    let mut body = col().w_full().gap(14.0);
    let Some(folder) = &now.folder else {
        body = body.child(
            panel()
                .w_full()
                .padding(34.0)
                .gap(14.0)
                .center_y()
                .child(icon(&icons::FOLDER, 34.0).color(blue()))
                .child(
                    text("Add a game you already have")
                        .font(HEADING)
                        .color(ink()),
                )
                .child(
                    text(
                        "Choose its folder or the program that starts it, or drop either \
                         onto the window. The game stays where it is.",
                    )
                    .font(BODY.lh(21.0))
                    .color(muted())
                    .wrap()
                    .max_w(480.0),
                )
                .child(choosers()),
        );
        if now.looking {
            body = body.child(note("Looking at it…"));
        }
        if let Some(error) = &now.error {
            body = body.child(trouble(error.clone()));
        }
        return body;
    };
    body = body.child(
        section("Folder")
            .child(
                text(folder.display().to_string())
                    .font(BODY)
                    .color(ink())
                    .truncate_middle(),
            )
            .child(el().h(4.0))
            .child(choosers()),
    );
    if let Some(error) = &now.error {
        body = body.child(trouble(error.clone()));
    }
    if now.looking {
        return body.child(note("Reading the folder…"));
    }
    body = body
        .child(program(now))
        .child(catalogue(s, now))
        .child(section("Title").child(field(s, NAME, "What the game is called")));
    let blocked = add::blocked(s);
    if let Some(why) = &blocked {
        body = body.child(trouble(why.clone()));
    } else if let Some(game) = add::known(s) {
        body = body.child(note(format!(
            "{} is in your library without its files. It gets this folder; no second game \
             is added.",
            game.title
        )));
    } else if now.program.is_none() {
        body = body.child(note(
            "Without a program the game is added, but it cannot be played until one is set \
             in its Launch tab.",
        ));
    }
    let ready = blocked.is_none() && !now.saving && s.form.filled(NAME).is_some();
    let label = if now.saving {
        "Adding…"
    } else {
        "Add to library"
    };
    body.child(
        row()
            .w_full()
            .gap(10.0)
            .child(spacer())
            .child(
                button("add-reset", &icons::CLOSE, "Start over")
                    .h(38.0)
                    .on_press(|s: &mut State| add::again(s)),
            )
            .child(act(primary("add-save", label), ready, add::save)),
    )
}

/// One line of a list to choose from.
fn option(key: String, name: &str, detail: &str, on: bool) -> El {
    row()
        .key(key)
        .role("radio")
        .label(name.to_string())
        .focusable(true)
        .w_full()
        .h(44.0)
        .px(12.0)
        .gap(12.0)
        .radius(9.0)
        .center_y()
        .fill(if on { blue().alpha(0.1) } else { veil(0.0) })
        .border(1.0, if on { blue().alpha(0.5) } else { edge() })
        .hover(veil(0.05))
        .child(text(name.to_string()).font(STRONG).color(ink()).truncate())
        .child(spacer())
        .child(
            text(detail.to_string())
                .font(LABEL)
                .color(muted())
                .truncate(),
        )
}

fn program(now: &Adding) -> El {
    let mut card = section("Program");
    let probe = now.probe.as_ref();
    let candidates = probe.map(|p| p.exe_candidates.as_slice()).unwrap_or(&[]);
    for (index, found) in candidates.iter().take(PROGRAMS).enumerate() {
        let on = now.program.as_deref() == Some(&found.path);
        let mut detail = Vec::new();
        detail.extend(found.product_name.clone());
        if found.size_bytes > 0 {
            detail.push(bytes(found.size_bytes));
        }
        if index == 0 {
            detail.push("Best guess".into());
        }
        let path = found.path.clone();
        card = card.child(
            option(
                format!("program-{index}"),
                &found.path,
                &detail.join("  ·  "),
                on,
            )
            .on_press(move |s: &mut State| s.areas.get.add.program = Some(path.clone())),
        );
    }
    let listed = |p: &String| candidates.iter().take(PROGRAMS).any(|c| c.path == *p);
    if let Some(own) = now.program.as_ref().filter(|p| !listed(p)) {
        card = card.child(option("program-own".into(), own, "Your choice", true));
    } else if candidates.is_empty() {
        card = card.child(note(
            "No program was found here. If the game is in a folder inside this one, choose \
             that, or choose the program itself.",
        ));
    }
    let facts = probe.map(add_probe::facts).unwrap_or_default();
    if !facts.is_empty() {
        card = card.child(el().h(6.0));
    }
    for (name, value) in facts {
        card = card.child(fact(name, value));
    }
    card
}

fn found(index: usize, found: &LibraryCandidate, on: bool) -> El {
    let game = &found.candidate;
    let mut detail = game.canonical_id.to_string();
    if let Some(year) = game.release_year {
        detail = format!("{year}  ·  {detail}");
    }
    if found.in_library.is_some() {
        detail += "  ·  In library";
    }
    let pick = found.clone();
    option(format!("match-{index}"), &game.title, &detail, on)
        .on_press(move |s: &mut State| add::pick(s, &pick))
}

fn catalogue(s: &State, now: &Adding) -> El {
    let mut card = section("Match with the catalogue").child(note(
        "A match brings artwork, achievements and save locations.",
    ));
    card = card.child(
        row()
            .w_full()
            .gap(8.0)
            .center_y()
            .child(el().grow(1.0).shrink().child(field_enter(
                s,
                MATCH,
                "Search by title",
                |s, _| add::search(s),
            )))
            .child(
                button("match-go", &icons::SEARCH, "Search")
                    .h(38.0)
                    .on_press(|s: &mut State| add::search(s)),
            ),
    );
    let id = now.matched.as_ref().map(|m| m.id.as_str());
    let mut listed = false;
    for (index, candidate) in now.found.iter().enumerate() {
        let on = id == Some(candidate.candidate.canonical_id.to_string().as_str());
        listed |= on;
        card = card.child(found(index, candidate, on));
    }
    if now.matching {
        card = card.child(note("Searching…"));
    } else if now.found.is_empty() {
        card = card.child(note(
            "Nothing found. Try other words, or add the game without a match.",
        ));
    }
    if let Some(matched) = now.matched.as_ref().filter(|_| !listed) {
        let name = matched.title.as_deref().unwrap_or("Found in the folder");
        card = card.child(option("match-own".into(), name, &matched.id, true));
    }
    if now.matched.is_some() {
        card = card.child(
            row().child(
                button("match-none", &icons::CLOSE, "Add without a match")
                    .on_press(|s: &mut State| add::unmatch(s)),
            ),
        );
    }
    card
}
