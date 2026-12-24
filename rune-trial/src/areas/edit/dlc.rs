//! The DLC part: what the game has, and whether each is given to it when it starts.

use lapis_domain::{DlcEntry, GameEntity};
use rune::{El, SurfaceFit, col, row, spacer, text};

use super::{change, keep, pictures, size};
use crate::icons;
use crate::state::State;
use crate::store::Dlc;
use crate::system;
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::*;

pub fn enter(s: &mut State, game: usize) {
    let mut shown: Vec<String> = Vec::new();
    if let Some(entity) = s.entity(game) {
        let headers = entity.dlc.iter().filter_map(|d| d.header.as_ref());
        shown.extend(headers.filter_map(pictures::source));
        let listed = s.games[game].meta.details.dlc.iter();
        shown.extend(listed.filter_map(|d| d.header.clone()));
    }
    pictures::want(s, shown);
}

/// The store's number of a DLC.
fn app(entry: &DlcEntry) -> Option<String> {
    let id = entry.canonical_id.as_ref()?.to_string();
    id.strip_prefix("steam:").map(String::from)
}

/// What the store says about an entry beyond the library's own words.
fn listed<'a>(entry: &DlcEntry, list: &'a [Dlc]) -> Option<&'a Dlc> {
    let app = app(entry)?;
    list.iter().find(|d| d.id == app)
}

/// What the store lists and the library does not.
pub fn unlisted<'a>(entity: &GameEntity, list: &'a [Dlc]) -> Vec<&'a Dlc> {
    let held: Vec<String> = entity.dlc.iter().filter_map(app).collect();
    list.iter()
        .filter(|d| !held.contains(&d.id) && !entity.dlc.iter().any(|e| e.name == d.name))
        .collect()
}

/// `None` follows whether it is installed.
pub(super) fn set(s: &mut State, game: usize, id: String, name: String, active: Option<bool>) {
    change(
        s,
        game,
        "dlc",
        move |b, record| async move { b.set_dlc_active(record, id, active).await },
        move |s, _, answer| match answer {
            Ok(saved) => {
                keep(s, saved);
                s.toast(
                    name,
                    match active {
                        Some(true) => "Active from the next start",
                        Some(false) => "Inactive from the next start",
                        None => "Follows whether it is installed",
                    },
                );
            }
            Err(why) => s.toast_bad(format!("{name} was not changed"), why),
        },
    );
}

fn store_page(app: &str) -> El {
    let url = format!("https://store.steampowered.com/app/{app}/");
    button(&format!("dlc-store-{app}"), &icons::EXTERNAL, "Store page")
        .on_press(move |_: &mut State| system::open_url(&url))
}

/// Picture at the left, words beside it, then `buttons`.
fn tile(s: &State, key: String, header: Option<String>, words: El, buttons: El) -> El {
    row()
        .key(key)
        .w_full()
        .padding(12.0)
        .gap(16.0)
        .radius(12.0)
        .fill(veil(0.025))
        .child(pictures::show(
            s,
            header.as_deref(),
            154.0,
            72.0,
            SurfaceFit::Fill,
        ))
        .child(words.grow(1.0).shrink())
        .child(buttons)
}

fn words(name: &str, small: String, about: Option<&str>) -> El {
    let mut words = col()
        .gap(7.0)
        .child(text(name.to_string()).font(STRONG).color(ink()).wrap());
    if !small.is_empty() {
        words = words.child(text(small).font(LABEL).color(muted()).wrap());
    }
    match about.filter(|a| !a.trim().is_empty()) {
        Some(about) => words.child(
            text(about.trim().to_string())
                .font(BODY.lh(20.0))
                .color(muted())
                .max_lines(3),
        ),
        None => words,
    }
}

fn entry(s: &State, game: usize, entity: &GameEntity, at: usize, item: &DlcEntry) -> El {
    let more = listed(item, &s.games[game].meta.details.dlc);
    let app = app(item);
    let found = entity.probe.as_ref().is_some_and(|probe| {
        app.as_ref()
            .is_some_and(|app| probe.detected_dlc_ids.contains(app))
    });
    let mut small: Vec<String> = Vec::new();
    small.extend(more.map(|d| d.kind.clone()).filter(|k| !k.is_empty()));
    small.extend(
        item.released_on
            .map(|d| format!("Released {}", d.date_naive())),
    );
    small.extend(item.size_bytes.map(size));
    small.extend(app.as_ref().map(|app| format!("App {app}")));
    let about = item
        .description
        .as_deref()
        .or(more.and_then(|d| d.about.as_deref()));
    let mut pills = row().w_full().gap(8.0).flex_wrap();
    pills = pills.child(match item.active {
        true => pill(&icons::CHECK, "Active", green()),
        false => pill(&icons::CLOSE, "Inactive", muted()),
    });
    if item.installed {
        pills = pills.child(pill(&icons::DRIVE, "Installed", ink()));
    }
    if item.owned {
        pills = pills.child(pill(&icons::USER, "Owned", blue()));
    }
    if found {
        pills = pills.child(pill(&icons::SEARCH, "Found in the game's files", green()));
    }
    if item.active_override.is_some() {
        pills = pills.child(pill(&icons::EDIT, "Set by you", amber()));
    }
    let mut buttons = col().w(170.0).gap(8.0);
    if let Some(id) = item.canonical_id.as_ref().map(ToString::to_string) {
        let busy = s.areas.edit.is_busy("dlc", &s.areas.edit.game);
        let turn = !item.active;
        let (at_id, name) = (id.clone(), item.name.clone());
        let label = if turn { "Activate" } else { "Deactivate" };
        let glyph = if turn { &icons::CHECK } else { &icons::CLOSE };
        buttons = buttons.child(
            button(&format!("dlc-turn-{at}"), glyph, label)
                .label(format!("{label} {name}"))
                .w_full()
                .disabled(busy)
                .on_press(move |s: &mut State| {
                    set(s, game, at_id.clone(), name.clone(), Some(turn));
                }),
        );
        if item.active_override.is_some() {
            let name = item.name.clone();
            buttons = buttons.child(
                button(
                    &format!("dlc-follow-{at}"),
                    &icons::REFRESH,
                    "Follow install",
                )
                .help("Active whenever it is installed")
                .w_full()
                .disabled(busy)
                .on_press(move |s: &mut State| set(s, game, id.clone(), name.clone(), None)),
            );
        }
    } else {
        buttons = buttons.child(note("It has no store id, so it cannot be switched."));
    }
    if let Some(app) = &app {
        buttons = buttons.child(store_page(app).w_full());
    }
    let header = item.header.as_ref().and_then(pictures::source);
    let header = header.or_else(|| more.and_then(|d| d.header.clone()));
    let words = words(&item.name, small.join("  ·  "), about).child(pills);
    tile(s, format!("dlc-{at}"), header, words, buttons)
}

pub fn view(s: &State, game: usize, entity: &GameEntity, _: f32) -> El {
    let list = &entity.dlc;
    let count = |test: fn(&DlcEntry) -> bool| list.iter().filter(|d| test(d)).count();
    let mut card = section(&format!("DLC ({})", list.len())).gap(12.0);
    if list.is_empty() {
        card = card.child(note(
            "The library knows of no DLC for this game. Refreshing its details asks the store.",
        ));
    } else {
        card = card.child(
            row()
                .w_full()
                .gap(12.0)
                .child(note(format!(
                    "{} active, {} owned, {} installed. An active one is given to the game when \
                     it starts through an emulator.",
                    count(|d| d.active),
                    count(|d| d.owned),
                    count(|d| d.installed),
                )))
                .child(spacer()),
        );
    }
    for (i, item) in list.iter().enumerate() {
        card = card.child(entry(s, game, entity, i, item));
    }
    let page = col().w_full().gap(20.0).child(card);
    let others = unlisted(entity, &s.games[game].meta.details.dlc);
    if others.is_empty() {
        return page;
    }
    let mut more = section(&format!("Also in the store ({})", others.len()))
        .gap(12.0)
        .child(note(
            "The store lists these, but the library does not have them. Refresh the game's \
             details to bring them in.",
        ));
    for item in others {
        let mut small = vec![
            item.kind.clone(),
            item.released.clone(),
            format!("App {}", item.id),
        ];
        small.retain(|part| !part.is_empty());
        let words = words(&item.name, small.join("  ·  "), item.about.as_deref());
        let buttons = col().w(170.0).child(store_page(&item.id).w_full());
        let key = format!("dlc-listed-{}", item.id);
        more = more.child(tile(s, key, item.header.clone(), words, buttons));
    }
    page.child(more)
}
