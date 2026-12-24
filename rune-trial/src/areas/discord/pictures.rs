//! The images a Discord application holds, and web images the player keeps at hand.

use rune::{El, Tx, col, el, row, spacer, text};
use serde_json::Value;

use super::options::word_button;
use crate::icons;
use crate::logic::discord_activity::Art;
use crate::logic::discord_art::{
    EXTERNAL_ART_HINT, platform_asset_key, validate_asset_key, validate_external_art,
};
use crate::logic::discord_config::load;
use crate::logic::discord_facts::PreviewFacts;
use crate::logic::discord_preview_parts::required_asset_keys;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const KEY: &str = "discord.asset";
const NAME: &str = "discord.art.name";
const URL: &str = "discord.art.url";

/// The images these settings call for: the logo, and the badges of the library's platforms.
fn needed(s: &State) -> Vec<(String, &'static str)> {
    let form = load(&Value::Object(s.areas.discord.all.shown.clone())).form;
    let any = PreviewFacts {
        device: Some(String::new()),
        ..PreviewFacts::default()
    };
    let mut needed = required_asset_keys(&form, &any);
    if form.small_image == "platform" {
        let platforms = s
            .entities
            .values()
            .filter_map(|g| g.metadata.platforms.first());
        let mut keys: Vec<String> = platforms.filter_map(|p| platform_asset_key(p)).collect();
        keys.sort();
        keys.dedup();
        needed.extend(keys.into_iter().map(|key| (key, "A platform badge")));
    }
    needed
}

fn mark(s: &mut State, key: &str) {
    let have = &mut s.ui.discord_uploaded_assets;
    match have.iter().position(|k| k == key) {
        Some(at) => {
            have.remove(at);
        }
        None => have.push(key.into()),
    }
    s.save_ui();
}

pub(super) fn add_key(s: &mut State) {
    let store = &mut s.areas.discord;
    match validate_asset_key(s.form.get(KEY)) {
        Ok(key) => {
            store.picture_wrong = None;
            if !s.ui.discord_uploaded_assets.contains(&key) {
                mark(s, &key);
            }
            s.form.set(KEY, "");
        }
        Err(wrong) => store.picture_wrong = Some(wrong),
    }
}

pub(super) fn add_art(s: &mut State) {
    match validate_external_art(s.form.get(NAME), s.form.get(URL)) {
        Ok(art) => {
            s.areas.discord.picture_wrong = None;
            let kept = &mut s.ui.discord_external_art;
            match kept
                .iter_mut()
                .find(|a| a.name.eq_ignore_ascii_case(&art.name))
            {
                Some(old) => *old = art,
                None => kept.push(art),
            }
            s.form.set(NAME, "");
            s.form.set(URL, "");
            s.save_ui();
        }
        Err(wrong) => s.areas.discord.picture_wrong = Some(wrong),
    }
}

fn keys(s: &State) -> El {
    let needed = needed(s);
    let have = &s.ui.discord_uploaded_assets;
    let mut list = col().w_full().gap(2.0);
    for (key, purpose) in &needed {
        let at = key.clone();
        list = list.child(toggle(
            format!("discord-has-{key}"),
            key,
            purpose,
            have.contains(key),
            move |s| mark(s, &at),
        ));
    }
    for key in have.iter().filter(|k| !needed.iter().any(|(n, _)| n == *k)) {
        let at = key.clone();
        list = list.child(setting(
            key,
            "Not used by the settings above",
            word_button(&format!("discord-forget-{key}"), "Forget", move |s| {
                mark(s, &at);
            }),
        ));
    }
    list
}

fn copy_button(key: String, label: &str, value: String) -> El {
    word_button(&key, label, |_| {}).on_press(move |s: &mut State, tx: &mut Tx| {
        tx.copy(value.clone());
        s.toast("Address copied", "");
    })
}

/// The addresses of the previewed game's own artwork.
fn game_art(s: &State) -> Option<El> {
    let preview = &s.areas.discord.preview;
    let game = s.games.get(preview.game?)?;
    let entity = s.entities.get(game.record())?;
    let facts = crate::logic::discord_facts::facts_from_game(entity, None);
    let sent = preview.out.large_image.art;
    let mut list = col().w_full().gap(6.0).child(
        text(format!("Artwork of {}", game.title))
            .font(STRONG)
            .color(ink()),
    );
    for (art, name, url) in [
        (Art::Cover, "Cover", facts.cover),
        (Art::Hero, "Banner", facts.hero),
        (Art::Icon, "Icon", facts.icon),
        (Art::Logo, "Logo", facts.logo),
    ] {
        let mut line = row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(text(name).font(BODY).color(muted()).w(60.0));
        line = match url {
            Some(url) => {
                let used = if sent == Some(art) { "On the card" } else { "" };
                line.child(
                    text(url.clone())
                        .font(LABEL)
                        .color(ink())
                        .truncate()
                        .shrink(),
                )
                .child(spacer())
                .child(text(used).font(LABEL).color(green()))
                .child(copy_button(format!("discord-copy-{name}"), "Copy", url))
            }
            None => line.child(note("Not on the web, so Discord cannot show it")),
        };
        list = list.child(line);
    }
    Some(list)
}

fn kept(s: &State) -> El {
    let mut list = col()
        .w_full()
        .gap(8.0)
        .child(text("Web images at hand").font(STRONG).color(ink()))
        .child(note(EXTERNAL_ART_HINT));
    for (at, art) in s.ui.discord_external_art.iter().enumerate() {
        list = list.child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(text(art.name.clone()).font(BODY).color(ink()))
                .child(
                    text(art.url.clone())
                        .font(LABEL)
                        .color(muted())
                        .truncate()
                        .shrink(),
                )
                .child(spacer())
                .child(copy_button(
                    format!("discord-art-copy-{at}"),
                    "Copy",
                    art.url.clone(),
                ))
                .child(word_button(
                    &format!("discord-art-drop-{at}"),
                    "Remove",
                    move |s| {
                        if at < s.ui.discord_external_art.len() {
                            s.ui.discord_external_art.remove(at);
                            s.save_ui();
                        }
                    },
                )),
        );
    }
    list.child(
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(el().w(170.0).child(field(s, NAME, "Name")))
            .child(el().grow(1.0).shrink().child(field_enter(
                s,
                URL,
                "https://…",
                |s, _: &mut Tx| add_art(s),
            )))
            .child(button("discord-art-add", &icons::ADD, "Add").on_press(add_art)),
    )
}

fn body(s: &State) -> El {
    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(note(
            "Only for an application of your own: upload these under Rich Presence, Art Assets in Discord's developer portal, with exactly these names, and tick them here as a reminder. Lapis cannot look there itself.",
        ))
        .child(keys(s))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(el().w(260.0).child(field_enter(
                    s,
                    KEY,
                    "Another image's name",
                    |s, _: &mut Tx| add_key(s),
                )))
                .child(button("discord-asset-add", &icons::ADD, "Add").on_press(add_key)),
        );
    if let Some(wrong) = &s.areas.discord.picture_wrong {
        body = body.child(text(wrong.clone()).font(LABEL).color(amber()).wrap());
    }
    if let Some(art) = game_art(s) {
        body = body.child(art);
    }
    body.child(kept(s))
}

pub fn card(s: &State) -> El {
    folding(
        s,
        "discord.pictures",
        "Images for your own application",
        || body(s),
    )
}
