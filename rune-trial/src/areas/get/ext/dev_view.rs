//! The Developer part of the Extensions page.

use rune::{El, col, el, row, spacer, text};

use super::{Item, actions, card, dev};
use crate::areas::get::details::console;
use crate::areas::get::{act, trouble};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

fn manifest(item: &Item) -> El {
    let mut card = section(&item.name)
        .child(fact("Id", item.id.clone()))
        .child(fact("Version", item.version.clone()))
        .child(fact("Kind", item.kind.clone()))
        .child(fact("On", if item.enabled { "Yes" } else { "No" }));
    let none = |list: &[String]| {
        if list.is_empty() {
            "None".to_string()
        } else {
            list.join(", ")
        }
    };
    card = card.child(fact("Permissions", none(&item.permissions)));
    if let Some(full) = &item.full {
        let program = if full.is_executable { "Yes" } else { "No" };
        card = card
            .child(fact("Provides", none(&full.provides)))
            .child(fact("Runs a program", program))
            .child(fact("Source", card::source(full.source)))
            .child(fact(
                "Installed",
                full.installed_at
                    .with_timezone(&chrono::Local)
                    .format("%-d %b %Y, %H:%M")
                    .to_string(),
            ))
            .child(fact("Folder", full.folder.clone()));
    }
    if let Some(problem) = &item.problem {
        card = card.child(trouble(problem.clone()));
    }
    card
}

fn json(title: &'static str, key: &'static str, words: &str) -> El {
    let copied = words.to_string();
    section(title)
        .child(console(std::iter::once(words.to_string())))
        .child(
            row().child(spacer()).child(
                button(key, &icons::COPY, "Copy")
                    .h(30.0)
                    .on_press(move |_: &mut State, tx: &mut rune::Tx| tx.copy(copied.clone())),
            ),
        )
}

fn chosen(s: &State, room: f32) -> El {
    let store = &s.areas.get.ext;
    let dev = &store.dev;
    let Some(id) = &dev.id else {
        return note("Choose an extension above to see what it declares.");
    };
    let Some(item) = store.item(id) else {
        return note(format!("{id} is not installed any more."));
    };
    let mut body = col().w_full().gap(14.0).child(manifest(item));
    if let Some(error) = &dev.error {
        body = body.child(trouble(format!("Its settings could not be read. {error}")));
    }
    let Some((schema, value)) = &dev.texts else {
        return body;
    };
    if let Some(config) = &dev.config {
        let count = config.secrets_set.len();
        body = body.child(note(match count {
            _ if !config.secret_store_available => {
                "The keychain cannot be reached, so its keys are unknown.".to_string()
            }
            0 => "It has no keys in the keychain.".into(),
            1 => "One key is in the keychain; its value is never shown.".into(),
            n => format!("{n} keys are in the keychain; their values are never shown."),
        }));
    }
    let schema = json("Schema of its settings", "copy-schema", schema);
    let value = json("Settings as it gets them", "copy-config", value);
    // Side by side when both are readable that way.
    body.child(if room > 1000.0 {
        let half = (room - 14.0) / 2.0;
        row()
            .w_full()
            .gap(14.0)
            .child(schema.w(half))
            .child(value.w(half))
    } else {
        col().w_full().gap(14.0).child(schema).child(value)
    })
}

pub fn view(s: &State, room: f32) -> El {
    let store = &s.areas.get.ext;
    let mut chips = row().w_full().flex_wrap().gap(7.0);
    for item in &store.items {
        let on = store.dev.id.as_ref() == Some(&item.id);
        let id = item.id.clone();
        chips = chips.child(
            chip(&format!("dev-{id}"), &item.name, on)
                .on_press(move |s: &mut State| dev::inspect(s, &id)),
        );
    }
    let reload = act(
        button("dev-reload", &icons::REFRESH, "Reload now"),
        !store.reloading,
        |s| {
            actions::reload(s);
            dev::read_config(s);
        },
    );
    let watch = toggle(
        "dev-watch",
        "Reload when its files change",
        "Looks at the chosen extension's folder every 3 seconds.",
        store.dev.watching,
        dev::watch,
    );
    let mut log = section("What happened");
    log = if store.dev.log.is_empty() {
        log.child(note("Nothing yet since Lapis was opened."))
    } else {
        log.child(console(store.dev.log.iter().rev().take(40).cloned()))
    };
    col()
        .w_full()
        .gap(14.0)
        .child(
            row()
                .w_full()
                .gap(20.0)
                .center_y()
                .child(el().grow(1.0).shrink().child(watch))
                .child(reload),
        )
        .child(text("Extension").font(LABEL).color(muted()))
        .child(chips)
        .child(chosen(s, room))
        .child(log)
}
