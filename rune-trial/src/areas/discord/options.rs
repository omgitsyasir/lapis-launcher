//! The options as controls, for every game or for one.

use rune::{El, Tx, col, row, spacer, text};
use serde_json::{Value, json};

use super::{EXTENSION, Scope, keep, preview, typed};
use crate::icons;
use crate::logic::discord_options::{Kind, LINES, OPTIONS, Opt, Part, TOKENS};
use crate::logic::discord_values::{KEYS, chosen, default_of, field_shows, text_of};
use crate::logic::discord_write::line_value;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

pub fn who(s: &State, scope: Scope) -> El {
    part(s, scope, "What friends see", Part::Who)
}

pub fn words(s: &State, scope: Scope) -> El {
    part(s, scope, "Words on the card", Part::Words)
}

pub fn pictures(s: &State, scope: Scope) -> El {
    part(s, scope, "Pictures on the card", Part::Pictures)
}

pub fn reported(s: &State, scope: Scope) -> El {
    let key = scope.field("reported");
    folding(s, &key, "What games report", || {
        body(s, scope, Part::Reported)
    })
}

fn part(s: &State, scope: Scope, title: &str, part: Part) -> El {
    section(title).child(body(s, scope, part))
}

fn body(s: &State, scope: Scope, part: Part) -> El {
    let mut body = col().w_full().gap(4.0);
    let shown = &scope.layer(s).shown;
    for opt in OPTIONS.iter().filter(|o| o.part == part && scope.has(o)) {
        // A field without use takes its whole option away; a line keeps its choices.
        if matches!(opt.kind, Kind::Line) || field_shows(opt, shown) {
            body = body.child(control(s, scope, opt));
        }
    }
    body
}

fn control(s: &State, scope: Scope, opt: &'static Opt) -> El {
    let shown = &scope.layer(s).shown;
    let id = scope.field(opt.key);
    let main = match opt.kind {
        Kind::Switch => {
            let on = shown.get(opt.key).and_then(Value::as_bool) == Some(true);
            toggle(id, opt.title, opt.note, on, move |s| {
                keep::set(s, scope, opt.key, json!(!on));
            })
        }
        Kind::Pick(choices) => spaced(labelled(
            opt.title,
            opt.note,
            choice(&id, choices, chosen(opt, shown), move |s, value| {
                keep::set(s, scope, opt.key, json!(value));
            }),
        )),
        Kind::Line => spaced(labelled(opt.title, "", line(s, scope, opt))),
        Kind::Count {
            unit, off, picks, ..
        } => spaced(labelled(
            opt.title,
            opt.note,
            count(s, scope, opt, (unit, off, picks)),
        )),
        Kind::Text | Kind::Names | Kind::AppId => {
            spaced(labelled(opt.title, opt.note, typing(s, scope, opt, "")))
        }
    };
    match own_mark(s, scope, opt.key) {
        Some(mark) => col().w_full().child(main).child(mark),
        None => main,
    }
}

fn spaced(control: El) -> El {
    col().w_full().py(12.0).child(control)
}

/// Says that a game has its own value, and gives the way back.
pub fn own_mark(s: &State, scope: Scope, key: &'static str) -> Option<El> {
    if scope == Scope::All || !scope.layer(s).now.contains_key(key) {
        return None;
    }
    let mark = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(text("Only for this game").font(LABEL).color(blue()))
        .child(word_button(
            &format!("discord-follow-{key}"),
            "Use the general setting",
            move |s| keep::follow(s, key),
        ));
    Some(mark)
}

/// A quiet button that is only words.
pub fn word_button(key: &str, label: &str, press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(26.0)
        .px(9.0)
        .radius(7.0)
        .center()
        .border(1.0, edge())
        .hover(veil(0.06))
        .on_press(move |s: &mut State| press(s))
        .child(text(label.to_string()).font(LABEL).color(ink()))
}

/// An option's text field with what is wrong with it and the way to save it.
fn typing(s: &State, scope: Scope, opt: &'static Opt, hint: &str) -> El {
    let hint = if hint.is_empty() { opt.title } else { hint };
    let input = field_enter(s, &scope.field(opt.key), hint, move |s, _: &mut Tx| {
        typed::save(s, scope, opt.key);
    })
    .on_input_change(move |s: &mut State, _| preview::refresh(s, scope));
    let mut whole = col().w_full().gap(8.0).child(input);
    if let Some(wrong) = scope.layer(s).wrong.get(opt.key) {
        whole = whole.child(text(wrong.clone()).font(LABEL).color(amber()).wrap());
    }
    match save_bar(s, scope, opt.key) {
        Some(bar) => whole.child(bar),
        None => whole,
    }
}

/// Save and undo, while a typed text differs from what is saved.
pub fn save_bar(s: &State, scope: Scope, key: &'static str) -> Option<El> {
    let layer = scope.layer(s);
    let wrong = layer.wrong.contains_key(key);
    if !wrong && !layer.typed.iter().any(|k| k == key) {
        return None;
    }
    let mut bar = row().w_full().gap(8.0).center_y().child(
        text(if wrong { "" } else { "Not saved yet" })
            .font(LABEL)
            .color(muted()),
    );
    bar = bar.child(spacer()).child(word_button(
        &format!("discord-undo-{key}"),
        "Undo",
        move |s| typed::undo(s, scope, &[key]),
    ));
    if !wrong {
        bar = bar.child(
            word_button(&format!("discord-save-{key}"), "Save", move |s| {
                typed::save(s, scope, key);
            })
            .fill(blue().alpha(0.2))
            .border(1.0, blue().alpha(0.55)),
        );
    }
    Some(bar)
}

fn line(s: &State, scope: Scope, opt: &'static Opt) -> El {
    let shown = &scope.layer(s).shown;
    let presets = choice(
        &scope.field(opt.key),
        LINES,
        chosen(opt, shown),
        move |s, preset| {
            let shown = &scope.layer(s).shown;
            let template = text_of(opt, shown).unwrap_or_default();
            let value = line_value(shown, opt.key, preset, &template);
            keep::set(s, scope, opt.key, value);
        },
    );
    let mut whole = col().w_full().gap(10.0).child(presets);
    if field_shows(opt, shown) {
        whole = whole
            .child(typing(s, scope, opt, "Your text, like {title} · {status}"))
            .child(tokens(scope, opt));
    }
    whole
}

/// Presses put a token at the end of the text.
fn tokens(scope: Scope, opt: &'static Opt) -> El {
    let mut words = row().w_full().flex_wrap().gap(6.0);
    for (token, meaning) in TOKENS {
        words = words.child(
            word_button(
                &format!("{}-{token}", scope.field(opt.key)),
                token,
                move |s| {
                    let field = scope.field(opt.key);
                    let now = s.form.get(&field).trim_end().to_string();
                    let gap = if now.is_empty() { "" } else { " " };
                    s.form.set(&field, format!("{now}{gap}{token}"));
                    preview::refresh(s, scope);
                },
            )
            .label(format!("Add {token}: {meaning}")),
        );
    }
    let help = TOKENS
        .iter()
        .map(|(token, meaning)| format!("{token} is {meaning}"))
        .collect::<Vec<_>>()
        .join("; ");
    col()
        .w_full()
        .gap(8.0)
        .child(words)
        .child(note(format!("{help}.")))
}

fn count(
    s: &State,
    scope: Scope,
    opt: &'static Opt,
    (unit, off, picks): (&'static str, &'static str, &'static [u32]),
) -> El {
    let shown = &scope.layer(s).shown;
    let now = text_of(opt, shown).unwrap_or_default();
    let names: Vec<(String, String)> = std::iter::once((String::new(), off.to_string()))
        .chain(picks.iter().map(|n| (n.to_string(), format!("{n} {unit}"))))
        .collect();
    let choices: Vec<(&str, &str)> = names.iter().map(|(v, n)| (&**v, &**n)).collect();
    let chips = choice(&scope.field(opt.key), &choices, &now, move |s, value| {
        typed::undo(s, scope, &[opt.key]);
        let value = value.parse::<u32>().map_or(Value::Null, Value::from);
        keep::set(s, scope, opt.key, value);
    });
    let own = typing(s, scope, opt, &format!("Another number ({unit})"));
    col()
        .w_full()
        .gap(10.0)
        .child(chips)
        .child(col().w(240.0).child(own))
}

pub fn reset_all() -> El {
    section("Start over")
        .child(note(
            "Puts every option on this page back to how Lapis comes. Profiles, the application ID and what single games set for themselves stay.",
        ))
        .child(
            row().child(
                button("discord-reset", &icons::REFRESH, "Reset the Discord settings").on_press(
                    |s: &mut State| {
                        s.confirm(
                            "Reset the Discord settings?",
                            "Your texts, links and privacy rules on this page are removed. Save them as a profile first if you may want them back; rules are kept in it too.",
                            "Reset",
                            true,
                            reset,
                        );
                    },
                ),
            ),
        )
}

pub(super) fn reset(s: &mut State) {
    keep::change(s, Scope::All, |map| {
        for key in KEYS.iter().filter(|key| **key != "applicationId") {
            map.insert(key.to_string(), default_of(key));
        }
        // Lapis comes with this on, unlike the extension alone.
        map.insert("browsing".into(), json!(true));
    });
    typed::undo(s, Scope::All, KEYS);
}

/// Switches the extension on; the library then says so itself.
pub fn turn_on(s: &mut State) {
    crate::areas::get::ext::turn_on(s, EXTENSION);
}
