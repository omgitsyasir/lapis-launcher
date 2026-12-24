//! The dialog that connects storage: which one, its settings, then signing in and a passphrase.

use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};

use super::light::glyph_of;
use super::overview::resting;
use super::schema::{Field, Kind, Place};
use super::setup::{self, NAME, Step, key};
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::controls::{
    button, choice, dialog_card, dropdown, field, labelled, note, primary, secret, toggle,
};

pub const WIDTH: f32 = 560.0;
/// The most the form takes; a longer one scrolls, so the buttons stay in a small window.
const TALLEST: f32 = 400.0;

pub fn dialog(s: &State) -> El {
    match &s.areas.sync.setup.step {
        Step::Pick => pick(s),
        Step::Form(place, editing) => form(s, place, editing.as_deref()),
        Step::Finish(id) => super::finish_view::view(s, id),
    }
}

pub fn close(label: &str) -> El {
    button("setup-close", &icons::CLOSE, label)
        .h(38.0)
        .on_press(|s: &mut State| s.close_dialog())
}

pub fn line(words: impl Into<String>, color: rune::Color) -> El {
    text(words.into()).font(BODY.lh(21.0)).color(color).wrap()
}

fn about(place: &Place) -> &'static str {
    match place.backend.as_deref() {
        Some("gdrive" | "onedrive" | "dropbox") if !place.built_in => {
            "Needs a client ID of your own"
        }
        Some("gdrive" | "onedrive" | "dropbox") => "Sign in in your browser",
        Some("webdav") => "Nextcloud, ownCloud, a NAS",
        Some("s3") => "Amazon, Cloudflare R2, MinIO",
        Some("fs") => "Another drive or your network",
        _ => "From an extension",
    }
}

fn pick(s: &State) -> El {
    let setup = &s.areas.sync.setup;
    let mut tiles = row().w_full().flex_wrap().gap(10.0);
    for (at, place) in setup.offers.places.iter().enumerate() {
        let full = setup::full(s, place);
        let words = if full {
            "No room for another"
        } else {
            about(place)
        };
        let chosen = place.clone();
        let tile = row()
            .key(format!("place-{at}"))
            .role("button")
            .label(format!("{}. {words}", place.name))
            .focusable(true)
            .w(251.0)
            .h(68.0)
            .px(14.0)
            .gap(13.0)
            .radius(12.0)
            .center_y()
            .fill(surface())
            .border(1.0, edge())
            .hover(veil(0.05))
            .press_scale(0.98)
            .child(icon(glyph_of(place.backend.as_deref().unwrap_or_default()), 21.0).color(blue()))
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(4.0)
                    .child(
                        text(place.name.clone())
                            .font(STRONG)
                            .color(ink())
                            .truncate(),
                    )
                    .child(text(words).font(LABEL).color(muted()).truncate()),
            );
        tiles = tiles.child(
            resting(tile, full).on_press(move |s: &mut State| setup::choose(s, chosen.clone())),
        );
    }
    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(line(
            "Where should your saves, playtime and library be kept?",
            muted(),
        ))
        .child(tiles);
    if !setup.loaded {
        body = body.child(note("Looking at what is installed…"));
    }
    for (id, name) in &setup.offers.off {
        let at = id.clone();
        body = body.child(
            row()
                .key(format!("off-{id}"))
                .w_full()
                .gap(14.0)
                .center_y()
                .child(
                    note(format!("{name} is installed but turned off."))
                        .grow(1.0)
                        .shrink(),
                )
                .child(
                    resting(primary(&format!("turn-on-{id}"), "Turn it on"), setup.busy)
                        .on_press(move |s: &mut State| setup::turn_on(s, at.clone())),
                ),
        );
    }
    if setup.loaded && setup.offers.places.is_empty() && setup.offers.off.is_empty() {
        body = body
            .child(note(
                "No extension that syncs is installed. Install “Lapis Remote Store” under Extensions, then come back.",
            ))
            .child(row().child(
                button("to-extensions", &icons::EXTENSIONS, "Open Extensions").on_press(
                    |s: &mut State| {
                        s.close_dialog();
                        s.visit(Page::Extensions);
                    },
                ),
            ));
    }
    if let Some(why) = &setup.trouble {
        body = body.child(line(why.clone(), red()));
    }
    dialog_card("Connect storage", WIDTH, body, close("Not now"))
}

/// Says so when signing in needs an id this build does not have.
fn no_client(place: &Place) -> El {
    let words = format!(
        "This build of Lapis has no {} client ID, so it cannot sign you in by itself. \
         Register an app of your own with the storage (for Google: Google Cloud console, an OAuth client of the type “Desktop app”) \
         and put its ID here, or use a folder, WebDAV or S3.",
        place.name
    );
    row()
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(11.0)
        .fill(amber().alpha(0.08))
        .border(1.0, amber().alpha(0.25))
        .child(icon(&icons::WARNING, 17.0).color(amber()))
        .child(note(words).grow(1.0).shrink().color(ink()))
}

fn control(s: &State, place: &Place, field_: &Field, held: bool) -> El {
    let at = key(&field_.name);
    let title = &field_.title;
    match &field_.kind {
        Kind::Flag => {
            let on = s.form.get(&at) == "true";
            let to = at.clone();
            return toggle(at, title, &field_.help, on, move |s| {
                s.form.set(&to, if on { "false" } else { "true" });
            });
        }
        Kind::Choice(all) => {
            let named: Vec<(String, String)> = all
                .iter()
                .map(|value| (value.clone(), spoken(&field_.name, value)))
                .collect();
            let to = at.clone();
            let pick = move |s: &mut State, value: &str| s.form.set(&to, value);
            let control = if named.len() < 4 {
                let few: Vec<(&str, &str)> = named
                    .iter()
                    .map(|(v, n)| (v.as_str(), n.as_str()))
                    .collect();
                choice(&at, &few, s.form.get(&at), pick)
            } else {
                dropdown(s, &at, &named, s.form.get(&at), pick)
            };
            return labelled(title, &field_.help, control);
        }
        Kind::Secret => {
            let hint = if held {
                "Kept as it is unless you type a new one"
            } else {
                title
            };
            return labelled(title, &field_.help, secret(s, &at, hint));
        }
        Kind::Text | Kind::Number => {}
    }
    let typed = field(s, &at, title);
    let folder = place.backend.as_deref() == Some("fs") && field_.name == "root";
    let control = if folder {
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(typed.grow(1.0).shrink())
            .child(
                button("browse", &icons::FOLDER, "Browse…")
                    .h(38.0)
                    .on_press(move |s: &mut State, tx: &mut Tx| setup::browse(s, at.clone(), tx)),
            )
    } else {
        typed
    };
    labelled(title, &field_.help, control)
}

fn spoken(field: &str, value: &str) -> String {
    match (field, value) {
        ("encryption", "none") => "Not encrypted".into(),
        ("encryption", _) => "With a passphrase".into(),
        _ => value.into(),
    }
}

/// Roughly how tall a field is, to know when the form has to scroll.
fn tall(field: &Field) -> f32 {
    let lines = (field.help.len() as f32 / 82.0).ceil();
    68.0 + lines * 20.0
}

fn form(s: &State, place: &Place, editing: Option<&str>) -> El {
    let setup = &s.areas.sync.setup;
    let remote = editing.and_then(|id| s.areas.sync.remote(id));
    let mut body = col().w_full().gap(16.0);
    let mut height = 84.0;
    if place.signs_in && !place.built_in {
        body = body.child(no_client(place));
        height += 100.0;
    }
    body = body.child(labelled(
        "Name",
        "What Lapis calls it.",
        field(s, NAME, "Name"),
    ));
    let held = |name: &str| {
        remote.is_some_and(|r| {
            r.secrets_set
                .iter()
                .any(|p| p.trim_start_matches('/') == name)
        })
    };
    // How a storage is encrypted is settled when it is first used.
    let shown = |f: &&Field| editing.is_none() || f.name != "encryption";
    let more = s.form.unfolded.contains("sync-more");
    let mut any_rare = false;
    for one in place.fields.iter().filter(shown) {
        any_rare |= one.rare;
        if !one.rare || more {
            body = body.child(control(s, place, one, held(&one.name)));
            height += tall(one);
        }
    }
    if any_rare {
        let label = if more {
            "Fewer options"
        } else {
            "More options"
        };
        body = body.child(
            row().child(
                button("sync-more", &icons::SETTINGS, label)
                    .on_press(|s: &mut State| s.form.fold("sync-more")),
            ),
        );
        height += 52.0;
    }
    if height > TALLEST {
        body = el()
            .key("setup-scroll")
            .w_full()
            .h(TALLEST)
            .scroll(ScrollSpec::default())
            .child(body.pr(14.0));
    }
    let mut whole = col().w_full().gap(12.0).child(body);
    if let Some(why) = &setup.trouble {
        whole = whole.child(line(why.clone(), red()));
    }
    let (title, go) = match (editing, place.signs_in) {
        (Some(_), _) => (format!("Change {}", place.name), "Save"),
        (None, true) => (format!("Connect {}", place.name), "Sign in in the browser"),
        (None, false) => (format!("Connect {}", place.name), "Connect"),
    };
    let first = if editing.is_some() {
        close("Cancel")
    } else {
        button("setup-back", &icons::BACK, "Back")
            .h(38.0)
            .on_press(|s: &mut State| setup::back(s))
    };
    let go = if setup.busy { "One moment…" } else { go };
    let buttons = row().gap(10.0).child(first).child(
        resting(primary("setup-go", go), setup.busy).on_press(|s: &mut State| setup::submit(s)),
    );
    dialog_card(&title, WIDTH, whole, buttons)
}
