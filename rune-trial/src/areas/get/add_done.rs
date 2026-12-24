//! What was found once a game joined the library.

use rune::{El, col, el, icon, row, spacer, text};

use super::add::{self, Adding};
use super::saves::Report;
use super::{act, bytes, open_record, trouble};
use crate::icons;
use crate::state::{State, Tab};
use crate::theme::*;
use crate::views::controls::*;

fn check(name: &str, there: bool, detail: impl Into<String>) -> El {
    let (glyph, tint) = if there {
        (&icons::CHECK, green())
    } else {
        (&icons::INFO, muted())
    };
    row()
        .w_full()
        .py(5.0)
        .gap(10.0)
        .center_y()
        .child(icon(glyph, 15.0).color(tint))
        .child(text(name.to_string()).font(BODY).color(ink()))
        .child(spacer())
        .child(text(detail.into()).font(LABEL).color(muted()).truncate())
}

fn artwork(report: &Report) -> El {
    let mut card = section("Artwork and details");
    let Some(found) = &report.details else {
        return card.child(note(
            "The catalogue has nothing for this game. You can choose artwork and write \
             details in its Edit tab.",
        ));
    };
    let word = |there: bool| if there { "Found" } else { "Missing" };
    for (name, there) in [
        ("Cover", found.art.cover.is_some()),
        ("Banner", found.art.hero.is_some()),
        ("Description", found.short_description.is_some()),
        ("Screenshots and trailers", !found.screenshots.is_empty()),
    ] {
        card = card.child(check(name, there, word(there)));
    }
    let count = found.achievements.len();
    card = card.child(check("Achievements", count > 0, count.to_string()));
    card.child(check("DLC", report.dlc > 0, report.dlc.to_string()))
}

fn computer(report: &Report) -> Option<El> {
    let host = report.host.as_ref()?;
    let mut card = section("On this computer");
    for save in &host.discovered_saves {
        let detail = format!("{} files, {}", save.file_count, bytes(save.total_bytes));
        card = card.child(check(&save.resolved_path, true, detail));
    }
    if host.discovered_saves.is_empty() {
        card = card.child(check("Saves", false, "None yet"));
    }
    if report.recovered > 0 {
        let detail = format!("{} files Steam had kept", report.recovered);
        card = card.child(check("Saves brought back", true, detail));
    }
    for part in &host.redistributables {
        let word = if part.present { "Installed" } else { "Missing" };
        card = card.child(check(&part.name, part.present, word));
    }
    Some(card)
}

pub fn done(s: &State, now: &Adding, report: &Report) -> El {
    let game = report.game.clone();
    let at = s.find(&report.game);
    let mut body = col().w_full().gap(14.0).child(
        section(&format!("{} is in your library", report.title))
            .child(note(if now.settling {
                "Fetching its details and looking for saves…"
            } else if report.synced {
                "Its saves were backed up and synced."
            } else if report.snapshot {
                "Its saves were backed up."
            } else {
                "No saves were found yet. They are backed up once there are some."
            }))
            .child(el().h(6.0))
            .child(
                row()
                    .gap(10.0)
                    .child(
                        primary("done-open", "Open")
                            .on_press(move |s: &mut State| open_record(s, &game)),
                    )
                    .child(act(
                        button(
                            "done-launch",
                            &icons::CONTROLLER,
                            "Launch and emulator options",
                        )
                        .h(38.0),
                        at.is_some(),
                        move |s| {
                            if let Some(at) = at {
                                s.open(at, "none");
                                s.show_tab(at, Tab::Launch);
                            }
                        },
                    ))
                    .child(
                        button("done-again", &icons::ADD, "Add another")
                            .h(38.0)
                            .on_press(|s: &mut State| add::again(s)),
                    ),
            ),
    );
    for problem in &report.problems {
        body = body.child(trouble(problem.clone()));
    }
    if !now.settling {
        body = body.child(artwork(report));
        if let Some(card) = computer(report) {
            body = body.child(card);
        }
    }
    body
}
