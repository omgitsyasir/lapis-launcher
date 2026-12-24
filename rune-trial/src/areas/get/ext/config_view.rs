//! How an extension's settings form looks.

use rune::{El, ScrollSpec, col, el, row, spacer};

use super::config::{self, Config, field_key};
use super::schema::{Field, Kind};
use crate::areas::Section;
use crate::areas::get::{act, trouble};
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::*;

const WIDTH: f32 = 580.0;

fn secret_field(s: &State, config: &Config, field: &Field, stored: bool) -> El {
    let key = field_key(&field.key);
    let removed = config.removed.contains(&field.key);
    let hint = match (stored, removed) {
        (true, false) => "Type a new one to replace it",
        _ => "Not set",
    };
    let mut control = col().w_full().gap(8.0).child(secret(s, &key, hint));
    if stored {
        let state = if removed {
            pill(&icons::TRASH, "Removed when you save", amber())
        } else {
            pill(&icons::KEY, "Saved in the keychain", green())
        };
        let at = field.key.clone();
        let word = if removed { "Keep it" } else { "Remove it" };
        control = control.child(
            row()
                .w_full()
                .center_y()
                .child(state)
                .child(spacer())
                .child(
                    button(&format!("secret-{}", field.key), &icons::KEY, word)
                        .h(28.0)
                        .on_press(move |s: &mut State| config::remove_secret(s, &at)),
                ),
        );
    }
    labelled(&field.title, &field.help, control)
}

fn control(s: &State, config: &Config, field: &Field) -> El {
    let key = field_key(&field.key);
    let now = s.form.get(&key).to_string();
    match &field.kind {
        Kind::Secret { stored } => secret_field(s, config, field, *stored),
        Kind::Text => labelled(&field.title, &field.help, self::field(s, &key, "Not set")),
        Kind::Number { least, most, .. } => {
            let hint = match (least, most) {
                (Some(least), Some(most)) => format!("{least} to {most}"),
                (Some(least), None) => format!("At least {least}"),
                (None, Some(most)) => format!("At most {most}"),
                (None, None) => "Not set".into(),
            };
            labelled(&field.title, &field.help, self::field(s, &key, &hint))
        }
        Kind::Switch => {
            let on = now == "true";
            toggle(key.clone(), &field.title, &field.help, on, move |s| {
                s.form.set(&key, if on { "false" } else { "true" });
            })
        }
        Kind::Decide => {
            let at = key.clone();
            let options = [("", "Extension's choice"), ("true", "On"), ("false", "Off")];
            let pick = move |s: &mut State, value: &str| s.form.set(&at, value);
            labelled(
                &field.title,
                &field.help,
                choice(&key, &options, &now, pick),
            )
        }
        Kind::Choice(names) => {
            let at = key.clone();
            let pick = move |s: &mut State, value: &str| s.form.set(&at, value);
            let control = if names.len() > 5 {
                let options: Vec<_> = names.iter().map(|n| (n.clone(), n.clone())).collect();
                dropdown(s, &key, &options, &now, pick)
            } else {
                let options: Vec<_> = names.iter().map(|n| (n.as_str(), n.as_str())).collect();
                choice(&key, &options, &now, pick)
            };
            labelled(&field.title, &field.help, control)
        }
        Kind::Lines => labelled(
            &field.title,
            &field.help,
            area(s, &key, "One per line", 96.0),
        ),
    }
}

pub fn dialog(s: &State) -> El {
    let Some(config) = &s.areas.get.ext.config else {
        return el();
    };
    let mut body = col().w_full().gap(18.0);
    if config.loading {
        body = body.child(note("Reading its settings…"));
    } else if config.fields.is_empty() && config.others.is_empty() && config.error.is_none() {
        body = body.child(note("This extension has no settings of its own."));
    }
    if !config.keychain {
        body = body.child(trouble(
            "The keychain cannot be reached, so keys cannot be saved or removed now. \
             Everything else can.",
        ));
    }
    for field in &config.fields {
        body = body.child(control(s, config, field));
    }
    if !config.others.is_empty() {
        body = body.child(note(format!(
            "Not shown here, and left as they are: {}.",
            config.others.join(", ")
        )));
    }
    let mut buttons = row().gap(10.0);
    if config.id == "lapis-discord" {
        buttons = buttons.child(
            button("config-discord", &icons::DISCORD, "Discord settings")
                .h(38.0)
                .on_press(|s: &mut State| {
                    config::close(s);
                    s.section = Section::Discord;
                    s.visit(Page::Settings);
                }),
        );
    }
    buttons = buttons.child(
        button("config-close", &icons::CLOSE, "Close")
            .h(38.0)
            .on_press(|s: &mut State| config::close(s)),
    );
    if !config.fields.is_empty() {
        let label = if config.saving { "Saving…" } else { "Save" };
        buttons = buttons.child(act(
            primary("config-save", label),
            !config.saving,
            config::save,
        ));
    }
    let scrolled = el()
        .w_full()
        .max_h(440.0)
        .scroll(ScrollSpec::default())
        .child(body);
    let mut whole = col().w_full().gap(14.0).child(scrolled);
    if let Some(error) = &config.error {
        whole = whole.child(trouble(error.clone()));
    }
    dialog_card(&config.name, WIDTH, whole, buttons)
}
