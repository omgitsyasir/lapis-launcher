//! Form controls: fields, switches, choices, foldable sections and dialogs.

use rune::{
    Color, El, Icon, Key, KeyEvent, ScrollSpec, Spring, Transition, Tx, col, el, icon, row, spacer,
    text, text_input,
};

use super::settings::switch;
use super::widgets::*;
use crate::form::{Dialog, Question};
use crate::icons;
use crate::state::State;
use crate::theme::*;

type Enter = Box<dyn Fn(&mut State, &mut Tx)>;

/// A one-line text field bound to `s.form` under `key`.
pub fn field(s: &State, key: &str, hint: &str) -> El {
    input(s, key, hint, false, None)
}

/// A field that runs `then` on Enter.
pub fn field_enter(
    s: &State,
    key: &str,
    hint: &str,
    then: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    input(s, key, hint, false, Some(Box::new(then)))
}

/// A one-line field that hides what is typed: tokens, passphrases, API keys.
pub fn secret(s: &State, key: &str, hint: &str) -> El {
    input(s, key, hint, true, None)
}

fn input(s: &State, key: &str, hint: &str, hidden: bool, enter: Option<Enter>) -> El {
    let empty = rune::TextEdit::default();
    let at = key.to_string();
    let mut inner = text_input(s.form.field(key).unwrap_or(&empty), BODY.lh(20.0))
        .key(key.to_string())
        .label(hint.to_string())
        .single_line()
        .w_full()
        .color(ink())
        .placeholder(hint.to_string(), muted())
        .on_edit(move |s: &mut State| s.form.edit(&at));
    if hidden {
        inner = inner.secure();
    }
    if let Some(enter) = enter {
        inner = inner.on_input_key(move |s: &mut State, event: &KeyEvent, tx: &mut Tx| {
            let pressed = event.key == Key::Enter;
            if pressed {
                enter(s, tx);
            }
            pressed
        });
    }
    boxed(inner).h(38.0).center_y()
}

/// A text field of several lines; longer text scrolls inside it.
pub fn area(s: &State, key: &str, hint: &str, height: f32) -> El {
    const PAD: f32 = 9.0;
    let empty = rune::TextEdit::default();
    let at = key.to_string();
    let input = text_input(s.form.field(key).unwrap_or(&empty), BODY.lh(20.0))
        .key(key.to_string())
        .label(hint.to_string())
        .w_full()
        .min_h(height - PAD * 2.0)
        .wrap()
        .color(ink())
        .placeholder(hint.to_string(), muted())
        .on_edit(move |s: &mut State| s.form.edit(&at));
    let page = col()
        .key(format!("{key}-scroll"))
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(input);
    boxed(page).h(height).py(PAD)
}

fn boxed(inner: El) -> El {
    row()
        .w_full()
        .px(12.0)
        .radius(round(9.0))
        .fill(surface())
        .border(1.0, edge())
        .child(inner)
}

/// A labelled control: the name above, help below.
pub fn labelled(name: &str, help: &str, control: El) -> El {
    let mut item = col()
        .w_full()
        .gap(7.0)
        .child(text(name.to_string()).font(STRONG).color(ink()))
        .child(control);
    if !help.is_empty() {
        item = item.child(text(help.to_string()).font(LABEL).color(muted()).wrap());
    }
    item
}

/// A setting with a switch at its end.
pub fn toggle(
    key: impl Into<String>,
    title: &str,
    note: &str,
    on: bool,
    flip: impl Fn(&mut State) + 'static,
) -> El {
    setting(title, note, switch(on))
        .key(key.into())
        .role("switch")
        .label(title.to_string())
        .focusable(true)
        .on_press(move |s: &mut State| flip(s))
}

/// A setting with any control at its end.
pub fn setting(title: &str, note: &str, control: El) -> El {
    let mut words = col()
        .grow(1.0)
        .shrink()
        .gap(6.0)
        .child(text(title.to_string()).font(STRONG).color(ink()).wrap());
    if !note.is_empty() {
        words = words.child(text(note.to_string()).font(LABEL).color(muted()).wrap());
    }
    row()
        .w_full()
        .py(12.0)
        .gap(20.0)
        .center_y()
        .child(words)
        .child(control)
}

/// A few choices side by side; wraps when there is no room. `options` are (value, name).
pub fn choice(
    key: &str,
    options: &[(&str, &str)],
    now: &str,
    pick: impl Fn(&mut State, &str) + Clone + 'static,
) -> El {
    let mut line = row().flex_wrap().gap(6.0);
    for (value, name) in options {
        let on = *value == now;
        let (value, pick) = (value.to_string(), pick.clone());
        line = line.child(
            chip(&format!("{key}-{value}"), name, on)
                .on_press(move |s: &mut State| pick(s, &value)),
        );
    }
    line
}

/// A small pill, lit when on.
pub fn chip(key: &str, name: &str, on: bool) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(name.to_string())
        .focusable(true)
        .h(32.0)
        .px(13.0)
        .radius(round(9.0))
        .center()
        .fill(if on { blue().alpha(0.14) } else { surface() })
        .border(1.0, if on { blue().alpha(0.55) } else { edge() })
        .hover(veil(0.05))
        .press_scale(0.96)
        .child(
            text(name.to_string())
                .font(STRONG)
                .color(if on { blue() } else { ink() }),
        )
}

/// Many choices: a button that folds a list out under itself.
pub fn dropdown(
    s: &State,
    key: &str,
    options: &[(String, String)],
    now: &str,
    pick: impl Fn(&mut State, &str) + Clone + 'static,
) -> El {
    let open = s.form.open.as_deref() == Some(key);
    let shown = options.iter().find(|(value, _)| value == now);
    let name = shown.map_or("Choose…", |(_, name)| name.as_str());
    let at = key.to_string();
    let head = boxed(text(name.to_string()).font(BODY).color(ink()).truncate())
        .key(key.to_string())
        .role("button")
        .label(name.to_string())
        .focusable(true)
        .h(38.0)
        .gap(10.0)
        .center_y()
        .hover(veil(0.04))
        .on_press(move |s: &mut State| {
            let open = s.form.open.as_deref() == Some(&at);
            s.form.open = (!open).then(|| at.clone());
        })
        .child(spacer())
        .child(icon(&icons::SORT, 13.0).color(muted()));
    let mut whole = col().w_full().gap(6.0).child(head);
    if open {
        let mut list = col()
            .key(format!("{key}-list"))
            .w_full()
            .padding(5.0)
            .radius(round(11.0))
            .fill(elevated())
            .border(1.0, edge());
        for (value, name) in options {
            let on = value == now;
            let (value, pick) = (value.clone(), pick.clone());
            list = list.child(
                row()
                    .key(format!("{key}-{value}"))
                    .role("option")
                    .label(name.clone())
                    .focusable(true)
                    .w_full()
                    .h(34.0)
                    .px(10.0)
                    .radius(round(7.0))
                    .center_y()
                    .hover(veil(0.06))
                    .on_press(move |s: &mut State| {
                        s.form.open = None;
                        pick(s, &value);
                    })
                    .child(
                        text(name.clone())
                            .font(BODY)
                            .color(if on { blue() } else { ink() })
                            .truncate(),
                    ),
            );
        }
        // A long list scrolls inside itself.
        let tall = (options.len() as f32 * 34.0 + 12.0).min(280.0);
        whole = whole.child(
            el().w_full()
                .h(tall)
                .scroll(rune::ScrollSpec::default())
                .child(list),
        );
    }
    whole
}

/// A titled card of settings.
pub fn section(title: &str) -> El {
    panel()
        .w_full()
        .padding(20.0)
        .gap(8.0)
        .child(text(title.to_string()).font(HEADING).color(ink()))
}

/// A section that folds; its body is only built while open.
pub fn folding(s: &State, key: &str, title: &str, body: impl FnOnce() -> El) -> El {
    let open = s.form.unfolded.contains(key);
    let at = key.to_string();
    let head = row()
        .key(key.to_string())
        .role("button")
        .label(title.to_string())
        .focusable(true)
        .w_full()
        .gap(10.0)
        .center_y()
        .on_press(move |s: &mut State| s.form.fold(&at))
        .child(text(title.to_string()).font(HEADING).color(ink()))
        .child(spacer())
        .child(
            text(if open { "Hide" } else { "Show" })
                .font(LABEL)
                .color(muted()),
        );
    let card = panel().w_full().padding(20.0).gap(8.0).child(head);
    if open { card.child(body()) } else { card }
}

/// A plain button with a word on it.
pub fn button(key: &str, glyph: &'static Icon, label: &str) -> El {
    outline(key, glyph, label, muted())
}

/// The button that does what the form is for.
pub fn primary(key: &str, label: &str) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(38.0)
        .px(18.0)
        .radius(round(9.0))
        .center()
        .fill(blue())
        .hover(Color::WHITE.alpha(0.12))
        .press_scale(0.96)
        .child(text(label.to_string()).font(STRONG).color(Color::WHITE))
}

/// A button for what cannot be taken back.
pub fn danger(key: &str, label: &str) -> El {
    primary(key, label).fill(red())
}

/// One name and value on a line.
pub fn fact(name: &str, value: impl Into<String>) -> El {
    row()
        .w_full()
        .py(5.0)
        .gap(20.0)
        .child(text(name.to_string()).font(BODY).color(muted()))
        .child(spacer())
        .child(text(value.into()).font(BODY).color(ink()).truncate())
}

pub fn note(words: impl Into<String>) -> El {
    text(words.into())
        .font(LABEL.lh(18.0))
        .color(muted())
        .wrap()
}

/// What a dialog area draws itself in: `body`, then a row of buttons at the end.
pub fn dialog_card(title: &str, width: f32, body: El, buttons: El) -> El {
    panel()
        .key("dialog")
        .role("dialog")
        .label(title.to_string())
        .modal(true, |s: &mut State| s.close_dialog())
        .w(width)
        .padding(24.0)
        .gap(18.0)
        .radius(round(20.0))
        .fill(elevated().alpha(0.94))
        .backdrop_blur(40.0)
        .shadow(30.0, 80.0, Color::BLACK.alpha(0.6))
        .transition(Transition::scale(0.95).combined(Transition::opacity()))
        .transition_motion(Spring::new(0.35, 0.2), Spring::new(0.18, 0.0))
        .child(text(title.to_string()).font(HEADING).color(ink()).wrap())
        .child(body)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(spacer())
                .child(buttons),
        )
}

fn question(q: &Question) -> El {
    let yes = if q.grave {
        danger("dialog-yes", &q.yes)
    } else {
        primary("dialog-yes", &q.yes)
    };
    let buttons = row()
        .gap(10.0)
        .child(
            button("dialog-no", &icons::BACK, "Not now")
                .h(38.0)
                .on_press(|s: &mut State| s.close_dialog()),
        )
        .child(yes.on_press(|s: &mut State| s.answer_yes()));
    let body = text(q.detail.clone())
        .font(BODY.lh(22.0))
        .color(muted())
        .wrap();
    dialog_card(&q.title, 460.0, body, buttons)
}

/// The open dialog over a dimmed page.
pub fn dialog(s: &State) -> Option<El> {
    let card = match s.dialog.as_ref()? {
        Dialog::View(view) => view(s),
        Dialog::Question(q) => question(q),
    };
    Some(
        fill(el())
            .key("dialog-scrim")
            .fill(Color::BLACK.alpha(0.55))
            .transition(Transition::opacity())
            .child(col().w_full().h_full().center().child(card)),
    )
}
